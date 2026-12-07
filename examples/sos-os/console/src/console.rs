//! The console's state, and the one function that carries out a command on it.
//! `protocol.md`, "One period": the entries of a period run one at a time, in the
//! simulator's schedule, on the simulator's machine.
//!
//! The state is the machine and three things of the console's own, which are no part of
//! the system: where it is in the period, as the place in the simulator's schedule of the
//! entry that runs next; which harts the person has stopped; and the period's record phase
//! as kept so far, the round numbers just before its first record entry and what each
//! hart's record set, so that a period finished part way through that phase is judged as
//! the page judges it. The clock is moved on by one, with `Machine::tick`, just before the
//! first entry of each period runs.
//!
//! [`Console::apply`] takes a command and gives back the text to show. It runs entries on
//! the machine and writes to memory only through `Machine::put_by_hand`, for a person's
//! hand. Every word of what it shows is made in `report` and `show` from what the machine
//! gave back and what memory holds.

use crate::byte::Byte;
use crate::command::{self, Command, Input, Refused};
use crate::text::Text;
use crate::{forms, report, show};
use sos_parts::map::Name;
use sos_parts::program::{System, ALONE, WITH_A_COUNTER};
use sos_sim::program::{with_a_program, Call, ProgramEntry, ProgramOutcome, Scoped, StepEnds};
use sos_sim::{schedule, Did, Entry, Fault, Limit, Machine, Outcome, Phase, Recorded};
use sos_types::{Hart, Round, Tick, HARTS, ROUND_LEN};

/// The console: the machine, where it is in the period, the harts stopped, and the
/// period's record phase as it has been kept so far.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Console {
    machine: Machine,
    next: usize,
    stopped: [bool; HARTS],
    record: RecordPhase,
}

/// The period's record phase, as the console keeps it beside its place in the period, so
/// that whether a round was recorded is judged from the whole phase however its entries
/// were run: one by one, a phase at a time, or a period at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordPhase {
    /// The four round numbers just before the period's first record entry ran, or was not
    /// run, or `None` if one could not be read.
    pub before: Option<[Round; HARTS]>,
    /// The round each hart's record set this period, in hart order: `None` where it set
    /// none or was not run.
    pub set: [Option<Round>; HARTS],
    /// The four round numbers just after the period's last record entry, or `None` before
    /// that entry or if one could not be read.
    pub after: Option<[Round; HARTS]>,
}

impl RecordPhase {
    /// Nothing kept yet.
    const NONE: RecordPhase = RecordPhase {
        before: None,
        set: [None; HARTS],
        after: None,
    };
}

/// What one line gives back: text to show, or the end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// Text to show.
    Show(String),
    /// The console ends.
    End,
}

/// One entry as the console ran it, or did not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    /// The period it was in.
    pub period: Tick,
    /// The entry.
    pub entry: Entry,
    /// What the machine gave back, or that it was not run.
    pub run: Run,
    /// The period's record phase as kept, on the period's last record entry only.
    pub record: Option<RecordPhase>,
    /// The program's entries that follow this one in a period with a program, each run
    /// whole right after it unless its hart is stopped: none for a system alone.
    pub program: Vec<ProgramOutcome>,
}

/// Whether an entry was run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Run {
    /// Its hart is stopped, so it was not run.
    NotRun,
    /// It was run, and this is what the machine gave back. Boxed, so a run of entries
    /// that were not run takes no room for what they did not give back.
    Ran(Box<Outcome>),
}

/// Why a run of entries ran nothing more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Halt {
    /// The machine refused: its clock is at its end.
    Machine(Fault),
    /// The place in the period is past the schedule. Only this module moves it, and only
    /// to a place inside the schedule, so this is never met.
    NoEntry(usize),
}

/// The entries a command ran, and why it stopped short, if it did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stretch {
    /// Every entry run, or not run, in order.
    pub ran: Vec<Ran>,
    /// Why it stopped before its end.
    pub halt: Option<Halt>,
}

impl Console {
    /// The console on a machine just booted, at the start of period 1, with no hart
    /// stopped.
    pub fn boot() -> Result<Console, Fault> {
        Console::boot_system(ALONE)
    }

    /// The console on `system` just booted, at the start of period 1, with no hart stopped:
    /// the kernel's scope alone, or with a program beside it, whose entries each run right
    /// after the kernel's entry they follow in `period`'s period with a program.
    pub fn boot_system(system: System) -> Result<Console, Fault> {
        Ok(Console {
            machine: Machine::boot_system(system)?,
            next: 0,
            stopped: [false; HARTS],
            record: RecordPhase::NONE,
        })
    }

    /// The machine.
    pub const fn machine(&self) -> &Machine {
        &self.machine
    }

    /// Whether `hart` is stopped.
    pub const fn is_stopped(&self, hart: Hart) -> bool {
        *hart.pick(&self.stopped)
    }

    /// The entry that runs next, and the period it runs in, or `None` if the place is past
    /// the schedule. At the start of a period the clock has not moved on yet, so the
    /// period is the one after the clock's.
    pub fn next_entry(&self) -> Option<(Tick, Entry)> {
        let entry = schedule().get(self.next).copied()?;
        let now = self.machine.now();
        let period = if self.next == 0 {
            Tick::new(now.get().checked_add(1)?)
        } else {
            now
        };
        Some((period, entry))
    }

    /// What the console opens with: what this is, and that `help` lists the commands.
    pub fn opening() -> String {
        let mut text = Text::new();
        text.line("SOS OS console: one scope on the simulator, run entry by entry.");
        text.line("help lists the commands. An empty line runs the next entry.");
        text.done()
    }

    /// The prompt: the period and the entry that is next.
    pub fn prompt(&self) -> String {
        self.next_entry().map_or_else(
            || "past the schedule> ".to_string(),
            |(period, entry)| format!("period {}, {}> ", period.get(), forms::entry(entry)),
        )
    }

    /// Reads `line` and carries it out. A line that is not a command changes nothing: it
    /// is refused before the state is touched.
    pub fn enter(&mut self, line: &str) -> Reply {
        match command::parse(line) {
            Ok(Input::Quit) => Reply::End,
            Ok(Input::Command(command)) => Reply::Show(self.apply(command)),
            Err(Refused(why)) => Reply::Show(why),
        }
    }

    /// Carries out `command`, and gives back the text to show.
    pub fn apply(&mut self, command: Command) -> String {
        let text = match command {
            Command::Help => command::help(),
            Command::Show => show::state(self),
            Command::Next(limit) => match self.step(limit) {
                Ok(ran) => report::entry(&ran),
                Err(halt) => report::halt(halt),
            },
            Command::Phase => report::phase(&self.run_phase()),
            Command::Period => report::period(&self.run_period()),
            Command::Run(periods) => {
                let mut text = Text::new();
                for _ in 0..periods.get() {
                    let stretch = self.run_period();
                    text.line(report::period_line(&stretch));
                    if stretch.halt.is_some() {
                        break;
                    }
                }
                text
            }
            Command::Names(part) => show::names(&part),
            Command::Peek(name) => show::peek(&self.machine, name),
            Command::Poke(byte, value) => self.poke(byte, value),
            Command::Stop(hart) => {
                *hart.pick_mut(&mut self.stopped) = true;
                show::stopped(hart)
            }
            Command::Reset => {
                let system = if self.machine.has_a_program() {
                    WITH_A_COUNTER
                } else {
                    ALONE
                };
                self.boot_again(system)
            }
            Command::Program => self.boot_again(WITH_A_COUNTER),
        };
        text.done()
    }

    /// Boots again, `system`, with nothing stopped, and says so. With a program, a space
    /// is typed for period 1, as the counter's fault runs type one: from the menu shown
    /// at boot it chooses the counter, which is shown from round 1 and steps from period
    /// 2 (`records/briefs/138`, decided 8).
    fn boot_again(&mut self, system: System) -> Text {
        match Console::boot_system(system) {
            Ok(console) => {
                *self = console;
                if self.machine.has_a_program() {
                    self.machine.type_in(b" ");
                }
                let mut text = show::booted(&self.machine);
                if self.machine.has_a_program() {
                    text.line(
                        "with the counter beside the kernel's scope: a program, its ring bare",
                    );
                    text.line(
                        "a space typed for period 1 chooses it from the menu: shown from round 1",
                    );
                }
                text
            }
            Err(fault) => show::refused(fault),
        }
    }

    /// Sets `byte` to `value` by hand, through `Machine::put_by_hand`, the one way the
    /// console writes: the name's bytes are read, the one byte changed, and the bytes put
    /// back whole.
    fn poke(&mut self, byte: Byte, value: u8) -> Text {
        let name = byte.name();
        let Some(mut bytes) = self.machine.read(name).map(<[u8]>::to_vec) else {
            return show::unread(name);
        };
        let Some(at) = bytes.get_mut(byte.index()) else {
            return show::unread(name);
        };
        let before = *at;
        *at = value;
        match self.machine.put_by_hand(name, &bytes) {
            Ok(()) => show::poked(&self.machine, byte, before),
            Err(fault) => show::refused(fault),
        }
    }

    /// Runs the entry at the place in the period, unless its hart is stopped, and moves
    /// the place on. Before the first entry of a period the clock is moved on by one.
    fn step(&mut self, limit: Limit) -> Result<Ran, Halt> {
        let entry = schedule()
            .get(self.next)
            .copied()
            .ok_or(Halt::NoEntry(self.next))?;
        if self.next == 0 {
            self.machine.tick().map_err(Halt::Machine)?;
        }
        let records = record_entries();
        if records.first() == Some(&self.next) {
            self.record = RecordPhase {
                before: rounds(&self.machine),
                ..RecordPhase::NONE
            };
        }
        let run = if self.is_stopped(entry.hart()) {
            Run::NotRun
        } else {
            Run::Ran(Box::new(self.machine.run(entry, limit)))
        };
        if let Entry::Record(hart) = entry {
            *hart.pick_mut(&mut self.record.set) = set_by(&run);
        }
        let mut program = Vec::new();
        if self.machine.has_a_program() {
            for after in following(entry) {
                if !self.is_stopped(after.hart()) {
                    let ends = StepEnds::Calls(Call::InFirstHalf);
                    program.push(self.machine.run_program(after, ends));
                }
            }
        }
        let record = (records.last() == Some(&self.next)).then(|| {
            self.record.after = rounds(&self.machine);
            self.record
        });
        let following = self.next.saturating_add(1);
        self.next = if following < schedule().len() {
            following
        } else {
            0
        };
        Ok(Ran {
            period: self.machine.now(),
            entry,
            run,
            record,
            program,
        })
    }

    /// Runs whole entries to the end of the phase the next entry is in.
    fn run_phase(&mut self) -> Stretch {
        let phase = schedule().get(self.next).map(|entry| entry.phase());
        self.run_while(|entry| Some(entry.phase()) == phase)
    }

    /// Runs whole entries to the end of the period.
    fn run_period(&mut self) -> Stretch {
        self.run_while(|_| true)
    }

    /// Runs whole entries, at least one, while the next is in this period and `keep`
    /// holds for it.
    fn run_while(&mut self, keep: impl Fn(Entry) -> bool) -> Stretch {
        let mut ran = Vec::new();
        loop {
            match self.step(Limit::Whole) {
                Ok(one) => ran.push(one),
                Err(halt) => {
                    return Stretch {
                        ran,
                        halt: Some(halt),
                    }
                }
            }
            let more = self.next != 0 && schedule().get(self.next).copied().is_some_and(&keep);
            if !more {
                return Stretch { ran, halt: None };
            }
        }
    }
}

/// The program's entries that come right after the kernel's `entry`, before the kernel's
/// next, in `period`'s period with a program.
fn following(entry: Entry) -> Vec<ProgramEntry> {
    let mut after = Vec::new();
    let mut met = false;
    for scoped in with_a_program() {
        match scoped {
            Scoped::Kernel(_) if met => break,
            Scoped::Kernel(kernel) => met = kernel == entry,
            Scoped::Program(program) if met => after.push(program),
            Scoped::Program(_) => {}
        }
    }
    after
}

/// The places in the schedule of the record entries, in order.
fn record_entries() -> Vec<usize> {
    schedule()
        .into_iter()
        .enumerate()
        .filter(|(_, entry)| entry.phase() == Phase::Record)
        .map(|(at, _)| at)
        .collect()
}

/// The round a record entry set, as the machine gave it back: `None` where it set none,
/// or was not run.
fn set_by(run: &Run) -> Option<Round> {
    match run {
        Run::Ran(outcome) => match outcome.did {
            Did::Record(Recorded { set, .. }) => set,
            Did::Drain(_)
            | Did::Look(_)
            | Did::LookAsTold(_)
            | Did::Doing(_)
            | Did::Vote(_)
            | Did::Repair(_)
            | Did::Send(_) => None,
        },
        Run::NotRun => None,
    }
}

/// The four round numbers, decoded from memory, or `None` if one cannot be read.
fn rounds(machine: &Machine) -> Option<[Round; HARTS]> {
    let mut rounds = [Round::ZERO; HARTS];
    for hart in Hart::ALL {
        let bytes = machine.read(Name::Round(hart))?;
        *hart.pick_mut(&mut rounds) = Round::decode(&<[u8; ROUND_LEN]>::try_from(bytes).ok()?);
    }
    Some(rounds)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    fn cleanly(periods: u64) -> Machine {
        let mut machine = Machine::boot().unwrap();
        for _ in 0..periods {
            machine.clean_period().unwrap();
        }
        machine
    }

    #[test]
    fn next_through_a_whole_period_is_the_machine_s_period() {
        let mut console = Console::boot().unwrap();
        for periods in 1..=3 {
            for _ in schedule() {
                console.apply(Command::Next(Limit::Whole));
            }
            assert_eq!(console.machine(), &cleanly(periods), "{periods}");
            assert_eq!(
                console,
                Console {
                    machine: cleanly(periods),
                    record: console.record,
                    ..Console::boot().unwrap()
                }
            );
        }
    }

    #[test]
    fn phase_six_times_is_the_machine_s_period() {
        let mut console = Console::boot().unwrap();
        for periods in 1..=3 {
            for _ in Phase::ALL {
                console.apply(Command::Phase);
            }
            assert_eq!(console.machine(), &cleanly(periods), "{periods}");
            assert_eq!(console.next_entry().unwrap().0, Tick::new(periods + 1));
        }
    }

    #[test]
    fn period_once_is_the_machine_s_period() {
        let mut console = Console::boot().unwrap();
        for periods in 1..=3 {
            console.apply(Command::Period);
            assert_eq!(console.machine(), &cleanly(periods), "{periods}");
        }
    }

    #[test]
    fn the_first_entry_of_a_period_moves_the_clock_on_by_one_before_it_runs() {
        let mut console = Console::boot().unwrap();
        let first = schedule()[0];
        assert_eq!(console.next_entry(), Some((Tick::new(1), first)));
        assert_eq!(console.machine().now(), Tick::BOOT);
        console.apply(Command::Next(Limit::Whole));
        assert_eq!(console.machine().now(), Tick::new(1));
        assert_eq!(console.next_entry(), Some((Tick::new(1), schedule()[1])));
    }

    /// Every byte of memory, in the order of the map.
    fn image(machine: &Machine) -> Vec<u8> {
        Name::all()
            .flat_map(|name| machine.read(name).unwrap().to_vec())
            .collect()
    }

    #[test]
    fn a_poke_is_one_byte_by_hand_by_either_form_and_the_two_agree() {
        let mut base = Console::boot().unwrap();
        base.apply(Command::Period);
        base.apply(Command::Next(Limit::Whole));
        let before = image(base.machine());
        for name in Name::all() {
            let length = name.place().length();
            for index in [0, length / 2, length - 1] {
                let byte = Byte::of(name, index).unwrap();
                let value = !before[byte.offset()];
                let form = crate::forms::name(name);
                let mut by_name = base.clone();
                let mut by_offset = base.clone();
                by_name.enter(&format!("poke {form} {index} {value:02x}"));
                by_offset.enter(&format!("poke {} {value:02x}", byte.offset()));
                assert_eq!(by_name, by_offset, "{form} {index}");
                let after = image(by_name.machine());
                for (at, (was, is)) in before.iter().zip(&after).enumerate() {
                    if at == byte.offset() {
                        assert_eq!(*is, value, "{form} {index}");
                    } else {
                        assert_eq!(is, was, "{form} {index}: byte {at}");
                    }
                }
                assert_eq!(by_name.machine().now(), base.machine().now());
                assert_eq!((by_name.next, by_name.stopped), (base.next, base.stopped));
            }
        }
    }

    #[test]
    fn a_stopped_hart_s_entries_are_not_run_and_no_round_numbers_move() {
        let mut console = Console::boot().unwrap();
        console.apply(Command::Period);
        console.apply(Command::Stop(Hart::H2));
        assert!(console.is_stopped(Hart::H2));
        let held = Round::new(1);
        for _ in 0..4 {
            let stretch = console.run_period();
            assert_eq!(stretch.ran.len(), schedule().len());
            for ran in &stretch.ran {
                let not_run = ran.run == Run::NotRun;
                assert_eq!(not_run, ran.entry.hart() == Hart::H2, "{:?}", ran.entry);
            }
            assert_eq!(rounds(console.machine()), Some([held; HARTS]));
        }
        console.apply(Command::Reset);
        assert!(!console.is_stopped(Hart::H2));
        assert_eq!(console, Console::boot().unwrap());
    }

    #[test]
    fn a_line_that_is_not_a_command_gets_one_line_and_changes_nothing() {
        let mut console = Console::boot().unwrap();
        console.apply(Command::Period);
        console.apply(Command::Phase);
        console.apply(Command::Stop(Hart::H3));
        for line in crate::command::tests::odd_lines() {
            let before = console.clone();
            match console.enter(&line) {
                Reply::Show(text) => assert_eq!(text.lines().count(), 1, "{line:?}"),
                Reply::End => unreachable!("{line:?}"),
            }
            assert_eq!(console, before, "{line:?}");
        }
    }

    #[test]
    fn it_opens_with_at_most_three_lines_and_the_prompt_names_the_period_and_the_next_entry() {
        let opening = Console::opening();
        let lines: Vec<&str> = opening.lines().collect();
        assert!((1..=3).contains(&lines.len()), "{opening}");
        assert!(opening.contains("help"), "{opening}");
        let mut console = Console::boot().unwrap();
        // The drain first in every period, in the first look's phase (`edge.md`).
        assert_eq!(console.prompt(), "period 1, drain h0> ");
        console.apply(Command::Phase);
        assert_eq!(console.prompt(), "period 1, doing counter.A> ");
        console.apply(Command::Period);
        assert_eq!(console.prompt(), "period 2, drain h0> ");
    }

    #[test]
    fn help_lists_every_command_one_line_each() {
        let mut console = Console::boot().unwrap();
        let text = console.apply(Command::Help);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), crate::command::COMMANDS.len() + 1, "{text}");
        assert_eq!(lines[0], "commands (an empty line is next):");
        assert_eq!(
            lines[1],
            "  help, h              the commands, one line each"
        );
        for (line, row) in lines[1..].iter().zip(&crate::command::COMMANDS) {
            assert!(line.contains(row.words[0]), "{line}");
            assert!(line.ends_with(row.does), "{line}");
        }
    }
}
