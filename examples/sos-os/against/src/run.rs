//! One run of the kernel against the simulator: the machine let go on from its start, its
//! first period found by the status's first row, the first row it sends, then period by
//! period the machine stopped quiet in its in slice, its input taken, and in the second half
//! of the period's last slice, H3's repair, every byte it sent in that period cut into rows and held to the rows the
//! simulator sent, in order, each whole at its place, and every name read and held to the
//! simulator's state at that period's end; and with a fault, the machine stopped at the
//! fault's place, held there, and the fault put into its memory. `records/briefs/79`,
//! decided 1 to 4; `records/briefs/94`, decided 8; `records/briefs/100`, decided 8: the
//! tool reads rows, cut at the code that begins one. `records/briefs/106`, item 1: what
//! comes before the first row's code is boot's only to the end of boot's clear code, and
//! every byte the machine sends after that is a row or a difference, to the emulator's end.
//!
//! The program types (`records/briefs/115`, decided 5). With the machine held stopped at
//! a period's end it types into the emulator's input what `typing` says, by `keys`' one
//! function that types and keeps: the end key after the period two before the last asked
//! for, and after the one three before it where the kernel's value, read from the machine
//! at that period's end, says a program is shown, so the last period's send asks the end
//! (`records/briefs/138`, decided 6), unless a script's keys chose `exit` before; and with a
//! seed, drawn bytes in the periods before, or with a script, its bytes. The simulator is given, for each period, what two copies of
//! that period held on the machine: the input is what the drain wrote. It is held to what
//! was typed before it is given (`records/briefs/123`, decided 1 and 4): bytes that are not
//! the next typed are a difference of their period.
//!
//! Every period's input is taken where its drain has written the copies, in its in slice,
//! or at the fault's place where it was taken there, so the simulator can run the period
//! before the machine reaches its send (`records/briefs/144`, "What to build", 4). Where the
//! simulator's send asks the end, in whichever period, the machine is let go on and heard to
//! the emulator's end: the rows of that send, then the leaving, the one thing heard that is
//! no row, and then the emulator's end by itself, with success; anything else is a
//! difference. So a script that chooses `exit` itself ends the run there. Where the last
//! period's send asks no end, as where H0 has no permit, the run does not end by itself: the
//! last period is read and held as every other, and the program ends the emulator, which
//! the run says. With nothing put in, that is a difference; and in every run
//! an end by the key with bytes typed and never held is one (`records/briefs/123`, decided 2
//! and 3). A run ends earlier at the first reading that differs, with every difference of
//! that reading, or where the machine sends bytes that are no row. It never goes on past a
//! difference. The run does not end the emulator: whoever started it does, and where the
//! machine ended itself, finds it ended.

use crate::difference::{At, Difference};
use crate::emulator::{Emulator, Heard};
use crate::failure::Failure;
use crate::heard::{self, bytes_of, cut, pieces, shown, Piece};
use crate::hold::{hold, references, Beside};
use crate::keys::{Keys, Taken};
use crate::memory::Memory;
use crate::quiet::quiet;
use crate::simulated::{Sent, Simulated};
use crate::stopped;
use crate::typing::{Typing, FEWEST};
use sos_clock::{Clock, Reading, Slice, SLICES};
use sos_parts::input::CopyId;
use sos_parts::kernel_part::{KernelPart, KernelShown, KERNEL_PART_LEN};
use sos_parts::map::Name;
use sos_parts::menu::Shown;
use sos_parts::program::value::state_of;
use sos_parts::program::{Name as ProgramName, STATE_LEN, VALUE_LEN};
use sos_parts::screen::row::Row;
use sos_parts::screen::{shown as screen, ROW_LEN};
use sos_parts::tables::{Row as PartRow, KERNEL_PART};
use sos_period::SliceFor;
use sos_sim::note::Run;
use sos_sim::Machine;
use sos_types::program::{Label as ProgramLabel, Round as ProgramRound};
use sos_types::{Hart, Instance, Label, Part, Round, Side, HARTS, LABEL_LEN, ROUND_LEN};
use std::time::Duration;

/// How long the host waits for boot's lines and the first period's first row: boot is no
/// period.
pub const BOOT_LIMIT: Duration = Duration::from_secs(60);

/// How long the host waits, with the machine stopped, for the bytes it sent before it
/// stopped to come through the console's pipe, before it holds a period's rows.
pub const SETTLE: Duration = Duration::from_millis(200);

/// How long the host waits for the machine's next byte, or its end, once it is let go on to
/// end by the end key: a minute, as for boot. A kernel built with periods longer than that,
/// which no preset is, fails here and is not held.
pub const END_LIMIT: Duration = Duration::from_secs(60);

/// What the run is: with nothing wrong, or with the one fault of a simulated run.
#[derive(Clone, Debug)]
pub enum Plan {
    /// Nothing wrong: the simulator runs clean from the machine's first period.
    Clean,
    /// One fault, as the simulator runs it.
    Fault(Box<Simulated>),
}

/// One period read and held.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    /// The period.
    pub period: u64,
    /// Every row the machine sent in it, in order, each whole at its place: the status's
    /// rows, and the value's rows the scan gives after them.
    pub sent: Vec<Row>,
    /// What two of its copies of the period held on the machine, held to what was typed and
    /// given to the simulator.
    pub input: Vec<u8>,
    /// What was held of it.
    pub held: Held,
    /// Each scope's round numbers on the machine at the period's end, where its memory was
    /// read (`records/briefs/135`, decided 9).
    pub rounds: Option<Rounds>,
}

/// Each scope's round numbers on the machine at a period's end, in the order of the harts,
/// the program's state where three or more harts hold one round for it and the slot of that
/// round is labelled for it, and what the kernel's value says is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rounds {
    /// The kernel's scope's.
    pub kernel: [u64; HARTS],
    /// The program's.
    pub program: [u64; HARTS],
    /// The program's state in the slot of the program's round: the first bytes of its
    /// value (`records/briefs/141`, decided 2).
    pub state: Option<[u8; STATE_LEN]>,
    /// What is shown, by the kernel's value for the kernel's round three or more harts hold:
    /// its field of what is shown where both sides' slots of that round are labelled for it
    /// and are values that say the same; none where not (`records/briefs/138`, decided 4).
    pub shown: Option<KernelShown>,
}

impl Rounds {
    /// What `memory`, the machine's as read, holds of each scope's rounds.
    pub fn of(memory: &Memory) -> Rounds {
        let kernel_rounds = Hart::ALL.map(|hart| {
            let bytes = memory.get(Name::Round(hart));
            <[u8; ROUND_LEN]>::try_from(bytes)
                .ok()
                .map(|word| Round::decode(&word))
        });
        let kernel = kernel_rounds.map(|round| round.map_or(u64::MAX, Round::get));
        let shown = kernel_rounds
            .iter()
            .flatten()
            .copied()
            .find(|round| {
                kernel_rounds
                    .iter()
                    .filter(|one| **one == Some(*round))
                    .count()
                    >= 3
            })
            .and_then(|round| shown_of(memory, round));
        let program_rounds = Hart::ALL.map(|hart| {
            let bytes = memory.get_program(ProgramName::Round(hart));
            <[u8; ROUND_LEN]>::try_from(bytes)
                .ok()
                .map(|word| ProgramRound::decode(&word))
        });
        let program = program_rounds.map(|round| round.map_or(u64::MAX, ProgramRound::get));
        let held = program_rounds.iter().flatten().copied().find(|round| {
            program_rounds
                .iter()
                .filter(|one| **one == Some(*round))
                .count()
                >= 3
        });
        let state = held.and_then(|round| {
            let label = memory.get_program(ProgramName::Label(round.slot()));
            let labelled = <[u8; LABEL_LEN]>::try_from(label)
                .ok()
                .and_then(|label| ProgramLabel::decode(&label))
                .is_some_and(|label| label.names(round));
            let bytes = memory.get_program(ProgramName::Bytes(round.slot()));
            let value = <[u8; VALUE_LEN]>::try_from(bytes).ok()?;
            labelled.then(|| state_of(&value))
        });
        Rounds {
            kernel,
            program,
            state,
            shown,
        }
    }

    /// Whether the kernel's value says a program is shown.
    pub fn program_shown(&self) -> bool {
        matches!(self.shown, Some(Shown::Program(_)))
    }
}

/// What the kernel's value for `round` says is shown, as `memory` holds it: each side's slot
/// of the round, labelled for it and a value, read by the part's own decoding; none where
/// a side's is not so, or the two say different things.
fn shown_of(memory: &Memory, round: Round) -> Option<KernelShown> {
    let row = PartRow::of(KERNEL_PART)?;
    let [a, b] = Side::ALL.map(|side| {
        let instance = Instance::Side(side);
        let slot = round.slot();
        let label = <[u8; LABEL_LEN]>::try_from(memory.get(Name::Label {
            row,
            instance,
            slot,
        }))
        .ok()?;
        let bytes = <[u8; KERNEL_PART_LEN]>::try_from(memory.get(Name::Bytes {
            row,
            instance,
            slot,
        }))
        .ok()?;
        Label::decode(&label)
            .is_some_and(|label| label.names(round))
            .then(|| <KernelPart as Part<KERNEL_PART_LEN>>::decode(&bytes))
            .flatten()
            .map(|value| value.shown())
    });
    a.filter(|_| a == b)
}

/// What was held of a period read (`records/briefs/123`, decided 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// Every stored name, to the simulator's state at the period's end, with the machine
    /// stopped quiet in the period's last slice, besides its copies and its rows.
    Names {
        /// The counter when the machine was read.
        counter: u64,
        /// How many whole slices the counter had passed, by the build's clock, before the
        /// slice the machine was read in.
        slices_before: u64,
    },
    /// The period whose send the simulator says asks the end, the run's last, whichever
    /// period that is, heard to the emulator's end: its copies, read where its drain has
    /// written them and held to what was typed, its rows and its end. No stored name: its
    /// memory is not read after, since the machine is gone.
    ToTheEnd,
}

/// The fault as it was put into the machine's memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Put {
    /// When: the period and slice the machine was stopped in.
    pub at: At,
    /// The counter there.
    pub counter: u64,
    /// The first address written.
    pub address: usize,
    /// The bytes there before.
    pub before: Vec<u8>,
    /// The bytes written.
    pub after: Vec<u8>,
    /// The three input copies, in order, as the machine held them at the place before the
    /// fault was written: what a fault of a copy is said beside (`records/briefs/123`, item
    /// 4).
    pub copies: Vec<Vec<u8>>,
}

/// How a run that read every period asked for ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// By the end key, or a choosing key on `exit`: the simulator's send of this period
    /// asked the end, the machine sent that send's rows and the leaving, and the emulator
    /// ended by itself, with success. The period's memory was not read: the machine is gone.
    /// It may be before the last period asked for, where a script chose `exit` itself
    /// (`records/briefs/144`, "What to build", 4).
    ByTheKey {
        /// The period whose send asked the end: the run's last.
        period: u64,
    },
    /// Not by itself: the simulator's send of this period did not ask the end, as where H0
    /// has no permit, and the period was read and held; the program ends the emulator. With
    /// nothing put in, a difference too (`records/briefs/123`, decided 2).
    ByTheProgram {
        /// The last period.
        period: u64,
    },
}

/// What one run gives back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ran {
    /// What came before the first row's code, boot's: every byte, as it came.
    pub boot: Vec<u8>,
    /// Every period read and held, in order.
    pub read: Vec<Read>,
    /// What was typed, after which period, in order, and how many of the bytes the copies
    /// held.
    pub keys: Keys,
    /// Every difference of the reading that had them; none if every reading held.
    pub differences: Vec<Difference>,
    /// The fault, if one was put in.
    pub put: Option<Put>,
    /// How the run ended, where it read every period asked for.
    pub end: Option<Ending>,
    /// With a fault, the simulator's own run of it, typed as the machine was.
    pub trial: Option<Run>,
    /// How long the machine was stopped in all.
    pub stopped: Duration,
}

/// Runs `plan` on `emulator`, just started with its machine stopped, holding `periods`
/// periods from the machine's first, where the kernel runs by `clock`, its build's, and
/// typing as `typing` says. Fewer than [`FEWEST`] periods cannot be ended by the end key,
/// and are refused.
pub fn run(
    emulator: &mut impl Emulator,
    plan: Plan,
    periods: u64,
    clock: &Clock,
    typing: Typing,
) -> Result<Ran, Failure> {
    if periods < FEWEST {
        return Err(Failure::Periods(periods));
    }
    let mut run = Running {
        clock: *clock,
        typing,
        ran: Ran::default(),
        first: None,
        simulated: match plan {
            Plan::Clean => None,
            Plan::Fault(simulated) => Some(*simulated),
        },
        put: false,
        at_place: None,
        heard: Vec::new(),
        boot_taken: false,
    };
    run.periods(emulator, periods)?;
    let fault = run
        .simulated
        .as_ref()
        .is_some_and(|simulated| simulated.landing().is_some());
    if let Some(simulated) = run.simulated.as_mut() {
        if run.ran.differences.is_empty() {
            simulated.held_to_own()?;
            run.ran.trial = simulated.trial().cloned();
        }
    }
    if let Some(end) = run.ran.end {
        let at_the_end = run.ran.keys.at_the_end(end, fault);
        run.ran.differences.extend(at_the_end);
    }
    run.ran.stopped = emulator.stopped_for();
    Ok(run.ran)
}

/// A run under way.
struct Running {
    /// The clock the kernel runs by: its build's.
    clock: Clock,
    /// What the program types.
    typing: Typing,
    /// What it gives back, so far.
    ran: Ran,
    /// The run's first reading of the machine and the simulator's state at that moment:
    /// what a real thing's change is counted from.
    first: Option<(Memory, Machine)>,
    /// The simulator's side: from the start with a fault, and from the machine's first
    /// row with nothing wrong.
    simulated: Option<Simulated>,
    /// Whether the fault has been put in.
    put: bool,
    /// The input of the fault's period, taken at the fault's place where its drain runs
    /// before the place, until the period is read: taken once, and not again at its end.
    at_place: Option<Taken>,
    /// Bytes heard and not yet held, in order: from the run's first row's code on, or
    /// with a fault, from the start, boot's first.
    heard: Vec<u8>,
    /// Whether what came before the run's first row's code has been taken as boot's.
    boot_taken: bool,
}

/// The last slice of `period`, H3's repair, counted from the counter's reset: where the
/// machine is stopped to read the period.
fn last_slice(period: u64) -> u64 {
    period
        .saturating_mul(SLICES)
        .saturating_add(SLICES.saturating_sub(1))
}

/// The in slice of `period`, H0's drain's, counted from the counter's reset: where the
/// machine is stopped, in its second half, to read the last period's input.
fn in_slice(period: u64) -> u64 {
    let slice = Slice::every()
        .find(|slice| slice.is() == SliceFor::In)
        .map_or(0, Slice::get);
    period.saturating_mul(SLICES).saturating_add(slice)
}

impl Running {
    /// Reads and holds every period from the machine's first, until one differs or the
    /// last asked for, typing after each as `typing` says.
    fn periods(&mut self, emulator: &mut impl Emulator, periods: u64) -> Result<(), Failure> {
        let first = match self.simulated.as_ref().map(Simulated::first) {
            Some(first) => first,
            None => {
                let Some(first) = self.first_period(emulator)? else {
                    return Ok(());
                };
                self.simulated = Some(Simulated::clean(first)?);
                first
            }
        };
        let last = first.saturating_add(periods).saturating_sub(1);
        for period in first..=last {
            if !self.land_before(emulator, period, last)? {
                return Ok(());
            }
            let Some(memory) = self.one_period(emulator, period)? else {
                return Ok(());
            };
            if period == last {
                self.ran.end = Some(Ending::ByTheProgram { period });
                return Ok(());
            }
            let held = period.saturating_sub(first).saturating_add(1);
            let shown = Rounds::of(&memory).program_shown();
            let typed = self.typing.after(held, periods, shown);
            self.ran.keys.type_after(emulator, period, &typed)?;
        }
        Ok(())
    }

    /// One period, `period`, the same for every period (`records/briefs/144`, "What to
    /// build", 4): its input taken where its drain has written the copies, at the fault's
    /// place where it was taken there, or else with the machine stopped quiet in its in
    /// slice; the simulator's period run on it; then, where the simulator's send asks the
    /// end, the machine heard to the emulator's end, whatever period it is; and where not,
    /// the machine stopped quiet in its last slice and the period read and held there. The
    /// memory read there, where the run goes on; none where it ended or a difference ends it.
    fn one_period(
        &mut self,
        emulator: &mut impl Emulator,
        period: u64,
    ) -> Result<Option<Memory>, Failure> {
        let taken = match self.at_place.take() {
            Some(taken) if taken.period() == period => Some(taken),
            kept => {
                self.at_place = kept;
                self.to_the_copies(emulator, period)?;
                let memory = Memory::read(emulator)?;
                self.taken(&memory, period)
            }
        };
        let Some(taken) = taken else {
            return Ok(None);
        };
        let sent = self.simulator()?.period(period, &taken)?;
        let input = taken.bytes().to_vec();
        if sent.asks_the_end {
            self.hear_to_the_end(emulator, period, input, &sent)?;
            return Ok(None);
        }
        let counter = quiet(emulator, &self.clock, last_slice(period))?;
        self.hear(emulator)?;
        let memory = Memory::read(emulator)?;
        let held = self.read(emulator, period, counter, &memory, input, &sent)?;
        Ok(held.then_some(memory))
    }

    /// Brings the stopped machine to where `period`'s drain has written the copies: quiet in
    /// its in slice, where it is not yet past it; or where it stands, where it is past that
    /// slice and not past the period, as the machine of a run with nothing put in is in its
    /// first period, stopped where its first row came, after the drain. Past the period, the
    /// in slice was missed.
    fn to_the_copies(&self, emulator: &mut impl Emulator, period: u64) -> Result<(), Failure> {
        let wanted = in_slice(period);
        let counter = emulator.counter()?;
        let here = self
            .clock
            .at(Reading::from_counter(counter))
            .slices_before();
        if here <= wanted {
            quiet(emulator, &self.clock, wanted)?;
            return Ok(());
        }
        if here > last_slice(period) {
            return Err(Failure::Missed { wanted, counter });
        }
        Ok(())
    }

    /// The input of `period`, held to what was typed (`records/briefs/123`, decided 1 and
    /// 4): taken at the fault's place, where the fault's period's drain ran before it, or
    /// taken now from `memory`, the machine's as read. None where it is not the bytes typed
    /// next, with that difference kept: the run ends there.
    fn taken(&mut self, memory: &Memory, period: u64) -> Option<Taken> {
        if let Some(taken) = self.at_place.take() {
            if taken.period() == period {
                return Some(taken);
            }
            self.at_place = Some(taken);
        }
        match self.ran.keys.take(memory, period) {
            Ok(taken) => Some(taken),
            Err(difference) => {
                self.ran.differences.push(*difference);
                None
            }
        }
    }

    /// The simulator's side, which every period after the first row has.
    fn simulator(&mut self) -> Result<&mut Simulated, Failure> {
        self.simulated
            .as_mut()
            .ok_or_else(|| Failure::Simulator("no simulator".to_string()))
    }

    /// The machine let go on until the first row's code and a row's bytes after it have
    /// come, every byte before that code kept as boot's, and stopped: the period that row
    /// says, read as the status's first row; or none, with the difference, where it is no
    /// such row or the machine ended first.
    fn first_period(&mut self, emulator: &mut impl Emulator) -> Result<Option<u64>, Failure> {
        emulator.go_on()?;
        let mut bytes = Vec::new();
        loop {
            match emulator.heard(BOOT_LIMIT)? {
                Heard::Bytes(more) => bytes.extend_from_slice(&more),
                Heard::Nothing => {
                    // A machine that sends no row in the time boot has: every hart that has
                    // stopped is said, as boot's own hart is where its stop ends, at the
                    // stop of its first code page; with none, there is no row.
                    emulator.stop()?;
                    let stopped = stopped::differences(emulator, At::Period(0))?;
                    if stopped.is_empty() {
                        return Err(Failure::NoRow);
                    }
                    self.ran.differences.push(Difference::Row {
                        due: 0,
                        said: format!("{}, and nothing more", shown(&bytes)),
                    });
                    self.ran.differences.extend(stopped);
                    return Ok(None);
                }
                Heard::Ended => {
                    self.ran.differences.push(Difference::Row {
                        due: 0,
                        said: format!("{}, and the emulator ended", shown(&bytes)),
                    });
                    return Ok(None);
                }
            }
            let (boot, pieces) = cut(&bytes);
            let Some(first) = pieces.first().and_then(|piece| piece.get(..ROW_LEN)) else {
                continue;
            };
            emulator.stop()?;
            let period = Row::read(first).as_ref().and_then(screen::period);
            self.heard = bytes.get(boot.len()..).unwrap_or_default().to_vec();
            if !self.take_boot(boot) {
                return Ok(None);
            }
            let Some(period) = period else {
                self.ran.differences.push(Difference::Row {
                    due: 0,
                    said: shown(first),
                });
                return Ok(None);
            };
            return Ok(Some(period.get()));
        }
    }

    /// Takes `before`, every byte that came before the run's first row's code, as boot's, to
    /// the end of boot's clear code; whether that is all of it. What follows the clear code,
    /// or a boot that sent none, is a difference: no boot and no kernel sends it.
    fn take_boot(&mut self, before: &[u8]) -> bool {
        self.boot_taken = true;
        match heard::boot(before) {
            Some((boot, [])) => {
                self.ran.boot = boot.to_vec();
                true
            }
            Some((boot, after)) => {
                self.ran.boot = boot.to_vec();
                self.ran
                    .differences
                    .push(Difference::AfterBoot { said: shown(after) });
                false
            }
            None => {
                self.ran.boot = before.to_vec();
                self.ran.differences.push(Difference::AfterBoot {
                    said: format!("no clear code, after {}", shown(before)),
                });
                false
            }
        }
    }

    /// Lets the machine go on in the last period, `period`, whose send the simulator says
    /// asks the end, `sent`, and hears it to the emulator's end: the send's rows, the
    /// simulator's, then the leaving, then nothing, and the emulator ended by itself, with
    /// success (`records/briefs/115`, decided 5). What else came, or a leaving that did not,
    /// or an end that was not well, is a difference. A machine that sends nothing and does
    /// not end in [`END_LIMIT`] is a failure.
    fn hear_to_the_end(
        &mut self,
        emulator: &mut impl Emulator,
        period: u64,
        input: Vec<u8>,
        sent: &Sent,
    ) -> Result<(), Failure> {
        let mut heard = core::mem::take(&mut self.heard);
        emulator.go_on()?;
        loop {
            match emulator.heard(END_LIMIT)? {
                Heard::Bytes(more) => heard.extend_from_slice(&more),
                Heard::Ended => break,
                Heard::Nothing => return Err(Failure::NoEnd),
            }
        }
        let (before, read) = pieces(&heard);
        let leaving = heard::leaving();
        let mut rows = Vec::new();
        let mut stray = before;
        let mut left = false;
        let mut after = Vec::new();
        for piece in read {
            match (left, piece) {
                (true, piece) => after.extend_from_slice(&bytes_of(&piece)),
                (false, Piece::Leaving) => left = true,
                (false, Piece::Row(row)) if stray.is_empty() => rows.push(row),
                // The leaving with bytes after it that begin no row: the leaving, and then
                // what came after it.
                (false, Piece::Not(bytes)) if stray.is_empty() && bytes.starts_with(&leaving) => {
                    left = true;
                    after.extend_from_slice(bytes.get(leaving.len()..).unwrap_or_default());
                }
                (false, piece) => stray.extend_from_slice(&bytes_of(&piece)),
            }
        }
        let ended_well = emulator.ended_well()?;
        let mut differences = Vec::new();
        if !stray.is_empty() {
            differences.push(Difference::Row {
                due: period,
                said: shown(&stray),
            });
        }
        if rows != sent.rows {
            differences.push(Difference::Sent {
                period,
                machine: rows.clone(),
                simulator: sent.rows.clone(),
            });
        }
        if !left {
            differences.push(Difference::End {
                period,
                said: "the machine sent no leaving after the send that asks the end".to_string(),
            });
        }
        if !after.is_empty() {
            differences.push(Difference::AfterLast {
                period,
                said: shown(&after),
            });
        }
        if !ended_well {
            differences.push(Difference::End {
                period,
                said: "the emulator did not end by itself with success".to_string(),
            });
        }
        self.ran.read.push(Read {
            period,
            sent: rows,
            input,
            held: Held::ToTheEnd,
            rounds: None,
        });
        if differences.is_empty() {
            self.ran.end = Some(Ending::ByTheKey { period });
        }
        self.ran.differences.extend(differences);
        Ok(())
    }

    /// Every byte the stopped machine has sent and the program has not had: those already
    /// on their way given a short time to come through, then none waited for.
    fn hear(&mut self, emulator: &mut impl Emulator) -> Result<(), Failure> {
        let mut wait = SETTLE;
        loop {
            match emulator.heard(wait)? {
                Heard::Bytes(bytes) => self.heard.extend_from_slice(&bytes),
                Heard::Nothing | Heard::Ended => return Ok(()),
            }
            wait = Duration::ZERO;
        }
    }

    /// Reads `period` where the machine is stopped quiet in its last slice, at `counter`,
    /// its memory read as `memory` and its input `input`: the bytes heard cut into rows,
    /// each a row and nothing before the first, no leaving among them, held to the rows the
    /// simulator sent in it, `sent`, in order, nothing trimmed; then every name to the
    /// simulator's end of it. Whether every one was held.
    fn read(
        &mut self,
        emulator: &mut impl Emulator,
        period: u64,
        counter: u64,
        memory: &Memory,
        input: Vec<u8>,
        sent: &Sent,
    ) -> Result<bool, Failure> {
        let heard = core::mem::take(&mut self.heard);
        // Bytes before the period's first row's code, a piece that is no row, or the
        // leaving, which only the last period's send may send: the first of them is the
        // difference. Before the run's first row's code they are boot's, to the end of its
        // clear code, where no first period was looked for: a run with a fault begins at
        // period 1.
        let (before, read) = pieces(&heard);
        let mut stray = None;
        if self.boot_taken {
            stray = (!before.is_empty()).then_some(before);
        } else if !self.take_boot(&before) {
            return Ok(false);
        }
        let mut rows = Vec::new();
        for piece in read {
            match piece {
                Piece::Row(row) => rows.push(row),
                Piece::Leaving | Piece::Not(_) => {
                    stray.get_or_insert(bytes_of(&piece));
                }
            }
        }
        if let Some(bytes) = stray {
            self.ran.differences.push(Difference::Row {
                due: period,
                said: shown(&bytes),
            });
            return Ok(false);
        }
        let simulator = self
            .simulated
            .as_ref()
            .and_then(|simulated| simulated.end_of(period))
            .cloned()
            .ok_or_else(|| Failure::Simulator(format!("no state for period {period}")))?;
        if rows != sent.rows {
            self.ran.differences.push(Difference::Sent {
                period,
                machine: rows.clone(),
                simulator: sent.rows.clone(),
            });
        }
        self.ran.read.push(Read {
            period,
            sent: rows,
            input,
            held: Held::Names {
                counter,
                slices_before: self
                    .clock
                    .at(Reading::from_counter(counter))
                    .slices_before(),
            },
            rounds: Some(Rounds::of(memory)),
        });
        self.held(emulator, At::Period(period), memory, &simulator)
    }

    /// Holds `memory` to `simulator` at `at`, keeping every difference; whether every name
    /// was held and nothing else differed. The first reading of a run is also held to
    /// itself, each reference to its thing on the machine, and kept. Every hart of
    /// `emulator` that has stopped is a difference too, by `stopped`: the simulator stops
    /// none, with nothing wrong or with a fault of a stored thing.
    fn held(
        &mut self,
        emulator: &mut impl Emulator,
        at: At,
        memory: &Memory,
        simulator: &Machine,
    ) -> Result<bool, Failure> {
        self.ran
            .differences
            .extend(stopped::differences(emulator, at)?);
        if self.first.is_none() {
            self.ran.differences.extend(references(at, memory));
            self.first = Some((memory.clone(), simulator.clone()));
        }
        if let Some((machine_first, simulator_first)) = &self.first {
            self.ran.differences.extend(hold(
                at,
                Beside {
                    machine: memory,
                    machine_first,
                    simulator,
                    simulator_first,
                },
            ));
        }
        Ok(self.ran.differences.is_empty())
    }

    /// Puts the fault in, if it lands before the last slice of `due`: the machine stopped
    /// quiet at its place, read and held there to the simulator's state before it lands,
    /// given the machine's input of the period where its drain runs before the place, taken
    /// there, held to what was typed and kept so that it is not taken again at the period's
    /// end, and its change written. A fault that lands in the last period, `last`, is not put in: the
    /// last period is read where its drain has run. Whether the run goes on.
    fn land_before(
        &mut self,
        emulator: &mut impl Emulator,
        due: u64,
        last: u64,
    ) -> Result<bool, Failure> {
        let Some(landing) = self.simulated.as_ref().and_then(Simulated::landing) else {
            return Ok(true);
        };
        if self.put || landing.stop >= last_slice(due) {
            return Ok(true);
        }
        if due == last {
            return Err(Failure::Simulator(format!(
                "the fault lands in period {due}, the last asked for, which is read where its \
                 drain has run: ask for more periods"
            )));
        }
        self.put = true;
        let counter = quiet(emulator, &self.clock, landing.stop)?;
        let memory = Memory::read(emulator)?;
        let at = At::Place {
            period: landing.stop.checked_div(SLICES).unwrap_or(0),
            slice: landing.stop.checked_rem(SLICES).unwrap_or(0),
        };
        let taken = if self.simulator()?.drained_at_place() {
            let Some(taken) = self.taken(&memory, due) else {
                return Ok(false);
            };
            Some(taken)
        } else {
            None
        };
        let before = self.simulator()?.at_place(taken.as_ref())?;
        self.at_place = taken;
        if !self.held(emulator, at, &memory, &before)? {
            return Ok(false);
        }
        let held = landing.change.held(&memory);
        let changed = landing.change.applied(held);
        let differ: Vec<usize> = (0..held.len().max(changed.len()))
            .filter(|at| held.get(*at) != changed.get(*at))
            .collect();
        let (Some(from), Some(to)) = (differ.first(), differ.last()) else {
            return Err(Failure::Simulator(
                "a change that changes nothing".to_string(),
            ));
        };
        let to = to.saturating_add(1);
        let before = held.get(*from..to).unwrap_or_default().to_vec();
        let after = changed.get(*from..to).unwrap_or_default().to_vec();
        let address = landing.change.address().saturating_add(*from);
        emulator.write(address, &after)?;
        let mut back = vec![0; after.len()];
        emulator.read(address, &mut back)?;
        if back != after {
            return Err(Failure::Stub(format!(
                "the fault written at {address:#x} reads back as {back:02x?}"
            )));
        }
        let copies = CopyId::ALL
            .into_iter()
            .map(|id| memory.get(Name::Input(id)).to_vec())
            .collect();
        self.ran.put = Some(Put {
            at,
            counter,
            address,
            before,
            after,
            copies,
        });
        Ok(true)
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod held_to_the_typing;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::double::{boot_bytes, Double, Hand};
    use crate::found::found;
    use core::num::NonZeroU8;
    use sos_clock::{past_start, SLICES, THIS_BUILD};
    use sos_parts::fixed::Fixed;
    use sos_parts::map::Name;
    use sos_sim::change::{ByteChange, Change};
    use sos_sim::one::{Clean, OneFault, What};
    use sos_sim::place::{Between, Place};
    use sos_sim::scoped::one::ScopedFault;
    use sos_types::{Hart, Third};

    /// A row's cells as text, without the spaces at their end.
    fn text(row: &Row) -> String {
        let cells: String = row
            .cells()
            .iter()
            .map(|cell| char::from(cell.get()))
            .collect();
        cells.trim_end().to_string()
    }

    /// A clean run asked for six periods on `double`, which must end in a difference of period 3
    /// that is bytes that are no row; the difference's words.
    fn no_row_in_period_3(mut double: Double) -> String {
        let ran = run(&mut double, Plan::Clean, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
        assert_eq!(ran.read.len(), 2, "{:?}", ran.differences);
        match &ran.differences[..] {
            [difference @ Difference::Row { due: 3, .. }] => difference.to_string(),
            other => unreachable!("{other:?}"),
        }
    }

    #[test]
    fn with_nothing_wrong_every_period_is_read_quiet_in_its_last_slice_its_rows_held() {
        let mut double = Double::new(1, None);
        let ran = run(&mut double, Plan::Clean, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
        assert_eq!(ran.differences, []);
        assert_eq!(ran.boot, boot_bytes());
        let periods: Vec<u64> = ran.read.iter().map(|read| read.period).collect();
        assert_eq!(periods, [1, 2, 3, 4, 5, 6]);
        let mut sim = Machine::boot().unwrap();
        for read in &ran.read {
            if read.period == 5 {
                sim.type_in(&[sos_parts::input::END_KEY]);
            }
            let rows: Vec<Row> = sim
                .clean_period()
                .unwrap()
                .iter()
                .flat_map(|outcome| outcome.sent.clone())
                .collect();
            assert_eq!(read.sent, rows, "{read:?}");
            let Held::Names {
                counter,
                slices_before,
            } = read.held
            else {
                // Heard to the emulator's end, not read in a slice.
                assert_eq!((read.period, read.held), (6, Held::ToTheEnd));
                continue;
            };
            let last_slice = read.period * SLICES + SLICES - 1;
            let reading = Reading::from_counter(counter);
            let at = sos_clock::at(reading);
            assert_eq!(at.slices_before(), last_slice, "{read:?}");
            assert_eq!(slices_before, last_slice, "{read:?}");
            let long = THIS_BUILD.end(at.slice) - THIS_BUILD.start(at.slice);
            assert!(past_start(reading) >= long / 2, "{read:?}");
            // The status's four, the value's two, the menu's four and the period's group of
            // the lower rows, none of periods 1 to 5 a multiple of six (`records/briefs/141`;
            // `records/briefs/150`, decided 6). Period 1's group, the lower rows 3 to 5,
            // begins with the menu's last, sent once.
            let lower = if read.period == 1 { 4 + 2 } else { 4 + 3 };
            assert_eq!(read.sent.len(), 4 + 2 + lower, "{read:?}");
            assert_eq!(
                screen::period(&read.sent[0]).map(|period| period.get()),
                Some(read.period)
            );
            // The scan begins at the value's first row in an even period, at its second in
            // an odd one.
            let counter = if read.period % 2 == 0 { 4 } else { 5 };
            assert_eq!(
                text(&read.sent[counter]),
                format!("value: counter {:020}", read.period - 1)
            );
            assert!(text(&read.sent[9 - counter]).starts_with("value: typed "));
        }
        assert_eq!(ran.put, None);
        // `records/briefs/115`, decided 5: the end key typed after period 4, two before the
        // last, drained in 5 and asked by 6's send; the leaving heard after its rows, and the
        // emulator ended by itself.
        assert_eq!(ran.keys.typings(), [(4, &[sos_parts::input::END_KEY][..])]);
        assert_eq!(ran.read[4].input, [sos_parts::input::END_KEY]);
        assert_eq!(ran.keys.held(), 1);
        assert_eq!(ran.end, Some(Ending::ByTheKey { period: 6 }));
    }

    #[test]
    fn a_row_the_machine_sent_with_one_byte_changed_is_a_difference_of_its_period_and_ends_the_run()
    {
        // A cell changed, the last a space among them, which nothing trims; and a digit of
        // a place's code, which makes it another place the screen has. Among them the lower
        // rows: the menu's title, the blank row after it, its last choice's, and a row of the
        // period's group (`records/briefs/141`, "What to build", 3; `records/briefs/150`,
        // decided 6). Period 3 sends thirteen rows: the kernel's six, the menu's four and
        // its group, the lower rows 9 to 11.
        for (row, at) in [
            (0, 40),
            (4, 30),
            (5, 30),
            (5, 60),
            (1, 87),
            (3, 87),
            (2, 3),
            (6, 30),
            (7, 30),
            (9, 87),
            (10, 30),
        ] {
            let mut double = Double::new(1, None).turning_row(3, row, at, 0x01);
            let ran = run(&mut double, Plan::Clean, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
            assert_eq!(ran.read.len(), 3, "{row} {at}");
            assert!(
                matches!(
                    &ran.differences[..],
                    [Difference::Sent { period: 3, machine, simulator }]
                        if machine.len() == 13 && machine != simulator
                ),
                "{row} {at}: {:?}",
                ran.differences
            );
        }
    }

    /// Where every kernel is linked, as a register holds it.
    const AT: u64 = 0x8020_0000;

    /// A hart seen at `pc` as linked, its registers zero but `t3` to `t6`, which hold
    /// `four`.
    fn seen(pc: u64, four: [u64; 4]) -> crate::stopped::Seen {
        let mut registers = [0; crate::stopped::GENERAL];
        registers[28..32].copy_from_slice(&four);
        crate::stopped::Seen { pc, registers }
    }

    /// A hart that stops is a difference of the first period read after it, said with how
    /// it stopped, and the run ends there: silent at the silent stop's wait, 0x85c, with its
    /// four registers read back; or on no stack, at the entry's stop's wait, 0x30c, or at the
    /// read's place's, 0x88c, in a kernel that is not the device's hart's.
    #[test]
    fn a_hart_that_stops_is_a_difference_of_its_period_said_with_how_and_ends_the_run() {
        use crate::stopped::Halted;
        use sos_kernel::first_page::{Part, Stop};
        use sos_kernel::silent::{self, Kept};
        use sos_kernel::stop::Why;
        let trap = silent::registers(&Why::Trap {
            cause: 13,
            at: 0x8020_5678,
            value: 0x4000_0000,
        })
        .four();
        let panic = [0x0B01, 0x10, 5, 77 << 32 | 9];
        for (hart, period, pc, four, how) in [
            (
                Hart::H2,
                3,
                AT + 0x85C,
                trap,
                Halted::Silent {
                    four: trap,
                    kept: Some(Kept::Trap {
                        cause: 13,
                        at: 0x8020_5678,
                        value: 0x4000_0000,
                    }),
                    file: None,
                },
            ),
            (
                Hart::H0,
                2,
                AT + 0x860,
                panic,
                Halted::Silent {
                    four: panic,
                    kept: Some(Kept::Panic {
                        file: 0x10,
                        length: 5,
                        line: 77,
                        column: 9,
                    }),
                    file: None,
                },
            ),
            (
                Hart::H1,
                4,
                AT + 0x30C,
                [0; 4],
                Halted::NoStack(Part::Stop(Stop::Entry)),
            ),
            (Hart::H3, 2, AT + 0x88C, [0; 4], Halted::NoStack(Part::Read)),
        ] {
            let mut double = Double::new(1, None).stopping(hart, period, seen(pc, four));
            let ran = run(&mut double, Plan::Clean, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
            assert_eq!(
                ran.differences,
                [Difference::Stopped {
                    at: At::Period(period),
                    hart,
                    how
                }],
                "{hart:?}"
            );
            assert_eq!(ran.read.len(), usize::try_from(period).unwrap());
            println!("{}", ran.differences[0]);
        }
    }

    /// A hart waiting at the stop of boot's first code page, as a kernel that went on with
    /// translation off comes to, and as boot's own stops end, is a difference of the first
    /// period read after it, said with that place, and the run ends there: it is not seen as
    /// running, which would leave the run to fail as a slice missed, naming no hart.
    #[test]
    fn a_hart_at_the_stop_of_boot_s_first_code_page_is_a_difference_said_with_the_place() {
        for (hart, period) in [(Hart::H2, 3), (Hart::H0, 2)] {
            let mut double = Double::new(1, None).stopping(hart, period, seen(AT + 0xFEE, [0; 4]));
            let ran = run(&mut double, Plan::Clean, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
            assert_eq!(ran.read.len(), usize::try_from(period).unwrap());
            assert!(
                matches!(
                    &ran.differences[..],
                    [Difference::Stopped { at: At::Period(p), hart: h, .. }] if *p == period && *h == hart
                ),
                "{:?}",
                ran.differences
            );
            let said = ran.differences[0].to_string();
            assert!(said.contains("boot's first code page"), "{said}");
            println!("{said}");
        }
    }

    /// The one difference of a clean run of `periods` on `double`, said, with how many
    /// periods were read.
    fn one_difference(mut double: Double, periods: u64) -> (String, usize) {
        let ran = run(
            &mut double,
            Plan::Clean,
            periods,
            &THIS_BUILD,
            Typing::END_ALONE,
        )
        .unwrap();
        assert_eq!(ran.differences.len(), 1, "{:?}", ran.differences);
        (ran.differences[0].to_string(), ran.read.len())
    }

    /// The reader's second variant (`records/briefs/102-handback.md`, part 6): H0's kernel
    /// writes a line as it begins, after boot's clear code and before the first row. What
    /// comes before the first row's code is boot's only to the end of its clear code; what
    /// follows that is no row, and is a difference, said with where it came.
    #[test]
    fn bytes_between_boot_s_clear_code_and_the_first_row_are_a_difference() {
        let double =
            Double::new(1, None).sending_as_it_begins(0, b"H0 begins in its own kernel\r\n");
        let (said, read) = one_difference(double, 6);
        assert_eq!(read, 0, "{said}");
        assert!(said.contains("boot's clear code"), "{said}");
        assert!(
            said.contains("H0 begins in its own kernel\\x0d\\x0a"),
            "{said}"
        );
    }

    /// The reader's first variant, at the end by the end key: H0 writes `stopping` after the
    /// last period's rows and the leaving. The program hears the machine to the emulator's
    /// end, and every byte after the leaving is a difference, said with where it came
    /// (`records/briefs/111-handback.md`, break 9). With nothing after it, nothing differs.
    #[test]
    fn bytes_after_the_leaving_to_the_emulator_s_end_are_a_difference() {
        for periods in [FEWEST, 6] {
            let double = Double::new(1, None).sending_at_the_end(b"stopping\r\n");
            let (said, read) = one_difference(double, periods);
            assert_eq!(read, usize::try_from(periods).unwrap(), "{said}");
            assert_eq!(
                said,
                format!(
                    "after period {periods}'s rows and the leaving, to the emulator's end, the \
                     machine sent: stopping\\x0d\\x0a"
                )
            );
        }
        let mut double = Double::new(1, None);
        let ran = run(
            &mut double,
            Plan::Clean,
            FEWEST,
            &THIS_BUILD,
            Typing::END_ALONE,
        )
        .unwrap();
        assert_eq!(ran.differences, []);
        assert_eq!(ran.end, Some(Ending::ByTheKey { period: FEWEST }));
    }

    /// A whole row the machine sends after the leaving is a difference: after the end is
    /// asked nothing is sent (`records/briefs/111-handback.md`, break 4). Here it is the last
    /// period's first row, sent again.
    #[test]
    fn a_whole_row_sent_after_the_leaving_is_a_difference() {
        let mut probe = Double::new(1, None);
        let clean = run(&mut probe, Plan::Clean, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
        let row = clean.read[5].sent[0].bytes();
        let mut double = Double::new(1, None).sending_at_the_end(&row);
        let ran = run(&mut double, Plan::Clean, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
        assert_eq!(ran.read.len(), 6);
        assert_eq!(
            ran.differences,
            [Difference::AfterLast {
                period: 6,
                said: shown(&row)
            }]
        );
        assert_eq!(ran.end, None);
    }

    /// A machine that, let go on to end by the end key, neither sends a byte more nor ends is
    /// no run that ended: the program fails, `NoEnd` (`records/briefs/111-handback.md`,
    /// break 5).
    #[test]
    fn a_machine_that_neither_sends_the_leaving_nor_ends_is_no_end() {
        for periods in [6, FEWEST] {
            let mut double = Double::new(1, None).never_ending();
            assert_eq!(
                run(
                    &mut double,
                    Plan::Clean,
                    periods,
                    &THIS_BUILD,
                    Typing::END_ALONE
                ),
                Err(Failure::NoEnd),
                "{periods}"
            );
        }
    }

    /// `records/briefs/115`, decided 5: the machine's end is held to the simulator's. A send
    /// that asks the end and is followed by no leaving, or an emulator that ends with a status
    /// of failure, is a difference of the end, and the run did not end by the key.
    #[test]
    fn an_end_with_no_leaving_or_not_well_is_a_difference_of_the_end() {
        for (double, said) in [
            (
                Double::new(1, None).leaving_nothing(),
                "at the end, in period 6: the machine sent no leaving after the send that asks \
                 the end",
            ),
            (
                Double::new(1, None).ending_badly(),
                "at the end, in period 6: the emulator did not end by itself with success",
            ),
        ] {
            let mut double = double;
            let ran = run(&mut double, Plan::Clean, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
            let words: Vec<String> = ran.differences.iter().map(ToString::to_string).collect();
            assert_eq!(words, [said]);
            assert_eq!(ran.end, None);
        }
    }

    /// The leaving is the one thing that is no row which may come, and only after the rows
    /// of the send that asks the end: heard after a row of an earlier period, it is a
    /// difference of that period, as any bytes that are no row are.
    #[test]
    fn the_leaving_heard_in_a_period_whose_send_asks_no_end_is_a_difference() {
        let double = Double::new(1, None)
            .changing_row(3, 4, |row| row.extend_from_slice(&crate::heard::leaving()));
        let (said, read) = one_difference(double, 6);
        assert_eq!(read, 2, "{said}");
        assert_eq!(
            said,
            format!(
                "where period 3's rows were due, the machine sent no row: {}",
                crate::heard::shown(&crate::heard::leaving())
            )
        );
    }

    /// Fewer periods than a run ended by the end key needs are refused before anything.
    #[test]
    fn fewer_than_three_periods_are_refused() {
        for periods in [0, 1, 2] {
            let mut double = Double::new(1, None);
            assert_eq!(
                run(
                    &mut double,
                    Plan::Clean,
                    periods,
                    &THIS_BUILD,
                    Typing::END_ALONE
                ),
                Err(Failure::Periods(periods))
            );
        }
    }

    /// With a seed the program types drawn bytes after each period before the end key's,
    /// and gives the simulator what the machine's copies took: every period is held, each
    /// period's input is what was typed after the one before, and the run ends by the key.
    #[test]
    fn with_a_seed_what_the_copies_took_is_the_simulator_s_input_and_every_period_is_held() {
        let mut double = Double::new(1, None);
        let typing = Typing::drawn(1_151_206, 3);
        let ran = run(&mut double, Plan::Clean, 8, &THIS_BUILD, typing).unwrap();
        assert_eq!(ran.differences, []);
        assert_eq!(ran.end, Some(Ending::ByTheKey { period: 8 }));
        let mut given = 0;
        for (period, typed) in ran.keys.typings() {
            let next = &ran.read[usize::try_from(period).unwrap()];
            assert_eq!(next.input, typed, "{period}");
            given += typed.len();
        }
        assert!(given > 16, "{given}");
        assert_eq!(
            ran.keys.typings().last().unwrap(),
            &(6, &[sos_parts::input::END_KEY][..])
        );
        assert_eq!(ran.keys.held(), given);
    }

    /// Where the simulator's last send asks no end, the run does not end by itself, and the
    /// program reads the last period as every other and says it ends the emulator. Here the
    /// third copy's period is turned to this period before period 3's drain, so the drain is
    /// not made, the end key typed after period 2 stays in the device, is drained in period
    /// 4, and is asked only in period 5, past the last asked for.
    #[test]
    fn where_the_last_send_asks_no_end_the_program_ends_the_emulator_and_says_so() {
        let change = Change::Byte(
            ByteChange::new(
                Name::Input(sos_parts::input::CopyId::Third),
                24,
                NonZeroU8::new(0x01).unwrap(),
            )
            .unwrap(),
        );
        let between = Between::edge(sos_sim::Phase::FirstLook);
        let stop = found(Place::Between(between), 3).unwrap();
        let fault = OneFault {
            clean: Clean::Two,
            what: What::Stored {
                change,
                at: Place::Between(between),
            },
        };
        let simulated = Simulated::fault(&ScopedFault::Kernel(fault), stop).unwrap();
        let mut double = Double::new(1, None);
        let plan = Plan::Fault(Box::new(simulated));
        let ran = run(&mut double, plan, 4, &THIS_BUILD, Typing::END_ALONE).unwrap();
        assert_eq!(ran.differences, []);
        assert_eq!(ran.keys.typings(), [(2, &[sos_parts::input::END_KEY][..])]);
        // `records/briefs/123`, decided 3: with a fault put in, an end by the program is no
        // difference; the copies held the end key all the same, in period 4.
        assert_eq!(ran.keys.never_held(), b"");
        let inputs: Vec<&[u8]> = ran.read.iter().map(|read| read.input.as_slice()).collect();
        assert_eq!(inputs, [&[][..], &[], &[], &[sos_parts::input::END_KEY]]);
        assert_eq!(ran.end, Some(Ending::ByTheProgram { period: 4 }));
        assert!(ran.trial.is_some());
    }

    /// A boot whose bytes before the first row hold no clear code is a difference, said with
    /// what it sent, and no period is read (`records/briefs/111-handback.md`, break 6).
    #[test]
    fn a_boot_whose_bytes_hold_no_clear_code_is_a_difference_and_no_period_is_read() {
        let mut double = Double::new(1, None).booting(b"SOS OS boot, with no clear code\r\n");
        let ran = run(&mut double, Plan::Clean, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
        assert!(ran.read.is_empty());
        assert_eq!(
            ran.differences,
            [Difference::AfterBoot {
                said: "no clear code, after SOS OS boot, with no clear code\\x0d\\x0a".to_string()
            }]
        );
        assert_eq!(ran.boot, b"SOS OS boot, with no clear code\r\n");
    }

    /// Bytes that come before a period's first row's code, after the rows of the period
    /// before were read, are a difference of that period: here a line as period 3 begins.
    /// The break of step 3's check (`records/briefs/102-handback.md`, part 7, break 7),
    /// those bytes ignored, is caught here.
    #[test]
    fn bytes_before_a_period_s_first_row_s_code_are_a_difference_of_that_period() {
        let double = Double::new(1, None).sending_as_it_begins(3, b"hart 2 stops\r\n");
        let (said, read) = one_difference(double, 6);
        assert_eq!(read, 2, "{said}");
        assert_eq!(
            said,
            "where period 3's rows were due, the machine sent no row: hart 2 stops\\x0d\\x0a"
        );
    }

    /// A boot that stops sends its line and no row, and its hart waits at the stop of its
    /// first code page, where every stop of boot's ends: the run says what was heard and
    /// where that hart is, and does not fail as a machine that sent nothing.
    #[test]
    fn a_boot_that_stops_is_said_with_where_its_hart_waits() {
        let mut double = Double::new(1, None).boot_stopping(seen(AT + 0xFEE, [0; 4]));
        let ran = run(&mut double, Plan::Clean, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
        assert!(ran.read.is_empty());
        assert!(
            matches!(
                &ran.differences[..],
                [
                    Difference::Row { due: 0, .. },
                    Difference::Stopped {
                        at: At::Period(0),
                        hart: Hart::H0,
                        how: crate::stopped::Halted::BootPage
                    }
                ]
            ),
            "{:?}",
            ran.differences
        );
    }

    #[test]
    fn a_row_a_byte_short_or_a_byte_long_or_at_a_place_the_screen_does_not_have_is_no_row() {
        let short = no_row_in_period_3(Double::new(1, None).changing_row(3, 2, |row| {
            row.pop();
        }));
        assert!(
            short.contains("no row: \\x1b[03;01Hbefore: all yes"),
            "{short}"
        );
        let long =
            no_row_in_period_3(Double::new(1, None).changing_row(3, 4, |row| row.push(b' ')));
        // Period 3's scan begins at the value's second row, at the sixth place.
        assert!(long.contains("no row: \\x1b[06;01Hvalue: typed"), "{long}");
        let far = no_row_in_period_3(
            Double::new(1, None).changing_row(3, 0, |row| row[2..4].copy_from_slice(b"25")),
        );
        assert!(
            far.contains("no row: \\x1b[25;01Hstatus of period"),
            "{far}"
        );
    }

    #[test]
    fn a_line_among_the_rows_or_before_a_period_s_first_row_is_a_difference() {
        // A hart's line after a row, as a hart that stops prints one.
        let among = no_row_in_period_3(
            Double::new(1, None)
                .changing_row(3, 1, |row| row.extend_from_slice(b"hart 2 stops\r\n")),
        );
        assert!(among.ends_with("hart 2 stops\\x0d\\x0a"), "{among}");
        // A line after the last row of period 2 comes before period 3's first row's code.
        let mut double = Double::new(1, None).changing_row(2, 4, |row| {
            row.extend_from_slice(b"hart 1 of the machine\r\n");
        });
        let ran = run(&mut double, Plan::Clean, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
        assert!(
            matches!(&ran.differences[..], [Difference::Row { due: 2, said }]
                if said.ends_with("hart 1 of the machine\\x0d\\x0a")),
            "{:?}",
            ran.differences
        );
    }

    #[test]
    fn a_first_row_that_says_no_period_is_a_difference_and_ends_the_run_before_any_period() {
        let mut double = Double::new(1, None).turning_row(1, 0, 10, 0x01);
        let ran = run(&mut double, Plan::Clean, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
        assert!(ran.read.is_empty());
        assert!(
            matches!(&ran.differences[..], [Difference::Row { due: 0, .. }]),
            "{:?}",
            ran.differences
        );
    }

    /// No period of its own stops the kernel: a machine whose first period is the third is
    /// held for all the periods asked, from it, and ends by the key at the last.
    #[test]
    fn a_machine_whose_first_period_is_later_is_held_from_it_for_every_period_asked() {
        let mut double = Double::new(3, None);
        let ran = run(&mut double, Plan::Clean, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
        assert_eq!(ran.differences, []);
        let periods: Vec<u64> = ran.read.iter().map(|read| read.period).collect();
        assert_eq!(periods, [3, 4, 5, 6, 7, 8]);
        assert_eq!(ran.end, Some(Ending::ByTheKey { period: 8 }));
    }

    #[test]
    fn fewer_periods_asked_are_fewer_held() {
        let mut double = Double::new(1, None);
        let ran = run(
            &mut double,
            Plan::Clean,
            FEWEST,
            &THIS_BUILD,
            Typing::END_ALONE,
        )
        .unwrap();
        assert_eq!(ran.read.len(), 3);
        assert_eq!(ran.end, Some(Ending::ByTheKey { period: 3 }));
    }

    /// A clean run on a double with `hand`, and what the program says of it, printed.
    fn by_hand(hand: Hand) -> Ran {
        let mut double = Double::new(1, Some(hand));
        let ran = run(&mut double, Plan::Clean, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
        println!("by hand: {hand:?}\n{}", crate::report::readings(&ran));
        ran
    }

    #[test]
    fn a_byte_changed_by_hand_on_the_machine_is_a_difference_of_its_period_and_ends_the_run() {
        // The hand lands at period 4's rows, in its out slice: H1's round number changed
        // there stops period 4's record on the machine, which repair puts right, while the
        // simulator records. Every difference is of period 4, of a name of the kernel's
        // scope's or, since the program's vote reads the kernel's answers, of the program's.
        let name = Name::Round(Hart::H1);
        let ran = by_hand(Hand {
            period: 4,
            name,
            at: 0,
            turn: 0x08,
        });
        assert_eq!(ran.read.len(), 4);
        assert!(!ran.differences.is_empty());
        assert!(ran.differences.iter().all(|difference| matches!(
            difference,
            Difference::Bytes {
                at: At::Period(4),
                ..
            } | Difference::ProgramBytes {
                at: At::Period(4),
                ..
            }
        )));
        assert!(ran.differences.iter().any(|difference| matches!(
            difference,
            Difference::Bytes {
                name: Name::Round(_),
                ..
            }
        )));
    }

    #[test]
    fn a_reference_changed_by_hand_past_its_eight_bytes_is_a_difference() {
        let name = Name::Reference {
            member: Third::One,
            of: Fixed::all().nth(13).unwrap(),
        };
        let ran = by_hand(Hand {
            period: 2,
            name,
            at: 40_000,
            turn: 0x01,
        });
        assert_eq!(ran.read.len(), 2);
        assert!(matches!(
            &ran.differences[..],
            [Difference::Change { at: At::Period(2), name: one, .. }] if *one == name
        ));
    }

    #[test]
    fn a_reference_not_its_thing_at_the_first_reading_is_a_difference() {
        let name = Name::Reference {
            member: Third::Two,
            of: Fixed::all().nth(1).unwrap(),
        };
        let ran = by_hand(Hand {
            period: 1,
            name,
            at: 9,
            turn: 0x10,
        });
        assert!(ran
            .differences
            .iter()
            .any(|one| matches!(one, Difference::Reference { name: other, .. } if *other == name)));
    }

    /// A fault of a round number's byte at `between`, after `clean` clean periods.
    fn fault_at(clean: Clean, between: Between) -> Option<(OneFault, u64)> {
        let change = Change::Byte(
            ByteChange::new(Name::Round(Hart::H3), 0, NonZeroU8::new(0x02).unwrap()).unwrap(),
        );
        let stop = found(Place::Between(between), clean.periods() + 1).ok()?;
        let fault = OneFault {
            clean,
            what: What::Stored {
                change,
                at: Place::Between(between),
            },
        };
        Some((fault, stop))
    }

    #[test]
    fn a_fault_at_every_place_the_machine_finds_is_put_there_and_every_period_after_is_held() {
        for clean in Clean::ALL {
            for between in Between::all() {
                let Some((fault, stop)) = fault_at(clean, between) else {
                    continue;
                };
                let simulated =
                    Simulated::fault(&ScopedFault::Kernel(fault.clone()), stop).unwrap();
                let mut double = Double::new(1, None);
                let plan = Plan::Fault(Box::new(simulated));
                let ran = run(&mut double, plan, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
                assert_eq!(ran.differences, [], "{fault:?}");
                assert_eq!(ran.read.len(), 6, "{fault:?}");
                assert_eq!(ran.end, Some(Ending::ByTheKey { period: 6 }), "{fault:?}");
                let put = ran.put.unwrap();
                assert_eq!(
                    put.at,
                    At::Place {
                        period: stop / SLICES,
                        slice: stop % SLICES
                    }
                );
                let reading = Reading::from_counter(put.counter);
                assert_eq!(sos_clock::at(reading).slices_before(), stop);
                assert_eq!(put.after, vec![put.before[0] ^ 0x02]);
            }
        }
    }

    /// `records/briefs/135`, decided 9, and `records/briefs/138`, decided 1, 2, 5 and 6: with
    /// nothing wrong, every period read says each scope's rounds on the machine, the machine's
    /// program's state and what the kernel's value says is shown (`records/briefs/141`). A
    /// space typed after period 1 chooses Bonk in period 2; it steps from period 3, a round a
    /// period, and is handed the period's keys while shown. Shown after period 3, three
    /// before the last, the end key is typed then, which shows the menu in period 4, handed
    /// to Bonk's step there as the period it is left; and again after period 4, which
    /// chooses `exit` in period 5, so period 6's send asks the end. The menu shown, Bonk's
    /// round stays. The report says each.
    #[test]
    fn with_nothing_wrong_each_period_read_says_both_scopes_rounds_the_program_s_state_and_what_is_shown(
    ) {
        use sos_parts::input::END_KEY;
        use sos_parts::menu::Choice;
        use sos_parts::program::MACHINE_PROGRAM_AT;
        let mut double = Double::new(1, None);
        let typing = Typing::script(vec![(1, b" ".to_vec())], 6).unwrap();
        let ran = run(&mut double, Plan::Clean, 6, &THIS_BUILD, typing).unwrap();
        assert_eq!(ran.differences, []);
        assert_eq!(ran.end, Some(Ending::ByTheKey { period: 6 }));
        assert_eq!(
            ran.keys.typings(),
            [(1, &b" "[..]), (3, &[END_KEY][..]), (4, &[END_KEY][..])]
        );
        let menu = Some(Shown::Menu(Choice::Program(MACHINE_PROGRAM_AT)));
        let program = Some(Shown::Program(MACHINE_PROGRAM_AT));
        // The machine's program's state: its start, stepped once with no key, and then
        // with the end key, which returns to the menu and is the program's all the same.
        let row = sos_parts::program::MACHINE_PROGRAM;
        let step = |before: &sos_parts::program::Next, keys: &[u8]| {
            let keys = sos_parts::input::Input::of(keys).unwrap();
            (row.step)(&state_of(&before.encode()), &keys)
        };
        let start = (row.start)();
        let one = step(&start, b"");
        let two = step(&one, &[END_KEY]);
        let [start, one, two] = [start, one, two].map(|next| state_of(&next.encode()));
        let want = [
            (0, start, menu),
            (0, start, program),
            (1, one, program),
            (2, two, menu),
            (2, two, menu),
        ];
        let read: Vec<&Read> = ran
            .read
            .iter()
            .filter(|read| read.held != Held::ToTheEnd)
            .collect();
        assert_eq!(read.len(), want.len());
        for (read, (program, state, shown)) in read.iter().zip(want) {
            let rounds = read.rounds.unwrap();
            assert_eq!(rounds.kernel, [read.period; 4], "{read:?}");
            assert_eq!(rounds.program, [program; 4], "{read:?}");
            assert_eq!(rounds.state, Some(state), "{read:?}");
            assert_eq!(rounds.shown, shown, "{read:?}");
        }
        let said = crate::report::readings(&ran);
        let hex = |state: [u8; STATE_LEN]| -> String {
            state.iter().map(|byte| format!("{byte:02x}")).collect()
        };
        for want in [
            format!(
                "rounds: the kernel's scope [1 1 1 1], the program [0 0 0 0]; its state: {}; \
                 shown: the menu, its mark on bonk",
                hex(start)
            ),
            format!(
                "rounds: the kernel's scope [3 3 3 3], the program [1 1 1 1]; its state: {}; \
                 shown: bonk",
                hex(one)
            ),
        ] {
            assert!(said.contains(&want), "{said}");
        }
    }

    /// `records/briefs/141`, "What to build", 3: the keys a script types reach Bonk. Bonk
    /// chosen after period 1, the keys typed after period 2 are drained in 3 and handed to
    /// its step there, so its state read after period 3 is its start stepped with them; and
    /// every row heard, Bonk's lower rows among them, is the simulator's.
    #[test]
    fn the_keys_a_script_types_reach_bonk_and_its_lower_rows_heard_are_the_simulator_s() {
        let mut double = Double::new(1, None);
        let keys = b"wwol".to_vec();
        let typing = Typing::script(vec![(1, b" ".to_vec()), (2, keys.clone())], 6).unwrap();
        let ran = run(&mut double, Plan::Clean, 6, &THIS_BUILD, typing).unwrap();
        assert_eq!(ran.differences, []);
        assert_eq!(ran.end, Some(Ending::ByTheKey { period: 6 }));
        let row = sos_parts::program::MACHINE_PROGRAM;
        let start = (row.start)();
        let input = sos_parts::input::Input::of(&keys).unwrap();
        let stepped = (row.step)(&state_of(&start.encode()), &input);
        assert_ne!(state_of(&stepped.encode()), state_of(&start.encode()));
        let third = ran.read.iter().find(|read| read.period == 3).unwrap();
        assert_eq!(
            third.rounds.unwrap().state,
            Some(state_of(&stepped.encode()))
        );
        // Period 4's send reads round 1, the stepped one, whose rows that changed it sends
        // after the kernel's six (`records/briefs/141`, decided 5).
        let fourth = ran.read.iter().find(|read| read.period == 4).unwrap();
        assert!(fourth.sent.len() > 6, "{:?}", fourth.sent.len());
    }

    /// `records/briefs/144`, "What to build", 4: the end is heard in whichever period the
    /// simulator's send asks it. A script of `s` and a space after period 2 moves the mark to
    /// `exit` and chooses it there: drained in period 3 and asked by period 4's send, which
    /// is heard to the emulator's end, though ten periods were asked for; every period
    /// before it is read and held, and nothing after it is typed.
    #[test]
    fn a_script_that_chooses_exit_ends_the_run_in_the_period_whose_send_asks_the_end() {
        let mut double = Double::new(1, None);
        let typing = Typing::script_of(&["2=7320"], 10).unwrap();
        let ran = run(&mut double, Plan::Clean, 10, &THIS_BUILD, typing).unwrap();
        assert_eq!(ran.differences, []);
        assert_eq!(ran.end, Some(Ending::ByTheKey { period: 4 }));
        let read: Vec<(u64, Held)> = ran
            .read
            .iter()
            .map(|read| (read.period, read.held))
            .collect();
        assert_eq!(read.len(), 4, "{read:?}");
        assert!(
            read[..3].iter().all(|(_, held)| *held != Held::ToTheEnd),
            "{read:?}"
        );
        assert_eq!(read[3], (4, Held::ToTheEnd));
        assert_eq!(ran.read[2].input, b"s ");
        assert_eq!(ran.keys.typings(), [(2, &b"s "[..])]);
    }

    /// `records/briefs/138`, decided 6: with nothing typed but the end key, the menu stays
    /// shown, the end key is typed once, after the period two before the last, and the
    /// counter never steps: its round stays 0 in every period read.
    #[test]
    fn with_the_end_key_alone_the_menu_stays_shown_and_the_counter_never_steps() {
        let mut double = Double::new(1, None);
        let ran = run(&mut double, Plan::Clean, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
        assert_eq!(ran.differences, []);
        assert_eq!(ran.keys.typings(), [(4, &[sos_parts::input::END_KEY][..])]);
        for read in ran.read.iter().filter(|read| read.held != Held::ToTheEnd) {
            let rounds = read.rounds.unwrap();
            assert_eq!(rounds.program, [0; 4], "{read:?}");
            let start = state_of(&(sos_parts::program::MACHINE_PROGRAM.start)().encode());
            assert_eq!(rounds.state, Some(start), "{read:?}");
            assert!(!rounds.program_shown(), "{read:?}");
        }
    }

    /// `records/briefs/135`, decided 9: a changed byte of a stored thing of the program's, H1's
    /// round number for the program, put in at every place between entries of both scopes
    /// the machine finds, at its address on the machine, and every period after it held,
    /// both scopes, with no difference; and each period read says each scope's rounds.
    #[test]
    fn a_fault_of_the_program_s_things_at_every_place_found_is_put_there_and_every_period_after_is_held(
    ) {
        use crate::found::found_scoped;
        use sos_parts::program::Name as ProgramName;
        use sos_sim::program::{ProgramByte, ProgramChange};
        use sos_sim::scoped::one::ProgramWhat;
        use sos_sim::scoped::place::{ScopedBetween, ScopedPlace};
        let name = ProgramName::Round(Hart::H1);
        let byte = ProgramByte::new(name, 0, NonZeroU8::new(0x02).unwrap()).unwrap();
        let mut put_in = 0;
        for between in ScopedBetween::all() {
            let place = ScopedPlace::Between(between);
            let Ok(stop) = found_scoped(place, 2) else {
                continue;
            };
            let fault = ScopedFault::Program {
                clean: Clean::One,
                what: ProgramWhat::Stored {
                    change: ProgramChange::Byte(byte),
                    at: place,
                },
            };
            let simulated = Simulated::fault(&fault, stop).unwrap();
            let mut double = Double::new(1, None);
            let plan = Plan::Fault(Box::new(simulated));
            let ran = run(&mut double, plan, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
            assert_eq!(ran.differences, [], "{fault:?}");
            assert_eq!(ran.read.len(), 6, "{fault:?}");
            assert_eq!(ran.end, Some(Ending::ByTheKey { period: 6 }), "{fault:?}");
            let put = ran.put.unwrap();
            assert_eq!(put.address, crate::lies::lies_program(name).machine.at);
            assert_eq!(put.after, vec![put.before[0] ^ 0x02]);
            for read in ran.read.iter().take(5) {
                let rounds = read.rounds.unwrap();
                assert!(rounds.kernel.iter().all(|round| *round <= read.period));
                assert!(rounds.program.iter().all(|round| *round <= read.period));
            }
            put_in += 1;
        }
        assert_eq!(put_in, 14);
    }

    #[test]
    fn a_fault_run_on_a_machine_whose_first_period_is_not_1_says_so_and_ends() {
        let (fault, stop) = fault_at(Clean::Two, Between::edge(sos_sim::Phase::Vote)).unwrap();
        let simulated = Simulated::fault(&ScopedFault::Kernel(fault), stop).unwrap();
        let mut double = Double::new(2, None);
        let plan = Plan::Fault(Box::new(simulated));
        let ran = run(&mut double, plan, 6, &THIS_BUILD, Typing::END_ALONE).unwrap();
        assert!(
            matches!(
                &ran.differences[..],
                [Difference::Sent { period: 1, machine, .. }, ..] if machine.is_empty()
            ),
            "{:?}",
            ran.differences
        );
        assert_eq!(ran.read.len(), 1);
    }
}
