//! The simulator beside the machine, run period by period as the machine is read: its state
//! at the end of every period the machine runs, what it sent in each, and with a fault, its
//! state at the fault's place and the change. `records/briefs/79`, decided 1 and 4;
//! `simulator.md`, "A run". The simulator's system is the machine's, the one with Bonk
//! (`records/briefs/141`, decided 8), and every period runs the period with a program, the
//! kernel's scope's entries as built and the program's among them (`records/briefs/135`,
//! decided 8 and 9).
//!
//! The simulator's machine is begun at boot, in period 0. The kernel's first period is the
//! first whole one after its boot ends, whatever that is, and nothing runs before it; so
//! the simulator's clock is moved on with no entry run, period by period, to the period
//! before the kernel's first, and from there runs a period for each the machine runs. So
//! every period it stores, in labels, answers, votes and stages, of either scope, is the
//! machine's.
//!
//! Its input is the machine's (`records/briefs/115`, decided 5): for each period, what two
//! copies of that period held on the machine, read by the program, is typed into the
//! simulator's device just before that period's drain, so its drain takes what the
//! machine's wrote. How much one drain takes is the device's matter; what the program typed
//! is not given to the simulator. A period whose copies hold no input of it, a drain not
//! made, has nothing typed. It is given only a [`Taken`], which `keys` alone makes, having
//! held the copies' bytes to what the program typed (`records/briefs/123`, decided 4), and
//! only for the period it was taken from.
//!
//! A fault of a stored thing changed, of the kernel's scope's or of the program's, is run as
//! the simulator's own run of it runs it, in the machine's system (`sim`'s `scoped::trial`,
//! `run_typed_in`): its clean periods from
//! boot, then its period, its entries in order with the change landing at its place, then
//! clean periods, each typed as the machine's copies say. Once the run is over, the program
//! holds what it made to the simulator's own run of the same fault, typed with the same
//! input: every period's round numbers and slots, references, code and page tables, input
//! copies among them, and every byte of the program's; where they differ it refuses the run.

use crate::failure::Failure;
use crate::keys::Taken;
use crate::lies::{lies, lies_program};
use crate::memory::Memory;
use sos_parts::map::Name;
use sos_parts::program::{Name as ProgramName, MACHINE};
use sos_parts::screen::row::Row;
use sos_sim::change::Change;
use sos_sim::note::Run;
use sos_sim::one::{OneFault, What};
use sos_sim::place::{Between, Place};
use sos_sim::program::{with_a_program, Call, ProgramChange, Scoped, StepEnds};
use sos_sim::scoped::note::ScopedRun;
use sos_sim::scoped::one::{ProgramWhat, ScopedFault};
use sos_sim::scoped::place::{ScopedBetween, ScopedPlace};
use sos_sim::scoped::trial;
use sos_sim::{Entry, Limit, Machine, Outcome, Typed};
use sos_types::Tick;

/// A change put in at a fault's place: a stored thing of the kernel's scope's, or of the
/// program's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Put {
    /// A stored thing of the kernel's scope's.
    Kernel(Change),
    /// A stored thing of the program's (`records/briefs/135`, decided 9).
    Program(ProgramChange),
}

impl Put {
    /// The bytes of its name as `memory`, the machine's as read, holds them.
    pub fn held(self, memory: &Memory) -> &[u8] {
        match self {
            Put::Kernel(change) => memory.get(change.name()),
            Put::Program(change) => memory.get_program(change.name()),
        }
    }

    /// The bytes `held` become with the change.
    pub fn applied(self, held: &[u8]) -> Vec<u8> {
        match self {
            Put::Kernel(change) => change.applied(held),
            Put::Program(change) => change.applied(held),
        }
    }

    /// Where its name lies in the machine's memory.
    pub fn address(self) -> usize {
        match self {
            Put::Kernel(change) => lies(change.name()).machine.at,
            Put::Program(change) => lies_program(change.name()).machine.at,
        }
    }

    /// Whether it is of the program's things.
    pub const fn is_program_s(self) -> bool {
        matches!(self, Put::Program(_))
    }

    /// The name it changes, as it is said: the kernel's scope's, or the program's.
    pub fn name(self) -> String {
        match self {
            Put::Kernel(change) => format!("{:?}", change.name()),
            Put::Program(change) => format!("the program's {:?}", change.name()),
        }
    }
}

/// A fault's landing on the machine: where the machine is stopped for it, and the change.
#[derive(Clone, Copy, Debug)]
pub struct Landing {
    /// The slice the machine is stopped in, counted from the counter's reset.
    pub stop: u64,
    /// The change.
    pub change: Put,
}

/// Where a fault lands between entries of its period: at a place of the kernel's scope's
/// entries, the program's entries of its phase each following the kernel's entry it follows
/// in the period with a program, as the simulator's own run puts them; or at a place of both
/// scopes' entries.
#[derive(Clone, Copy, Debug)]
enum Lands {
    /// A place between the kernel's scope's entries.
    Kernel(Between),
    /// A place between entries of both scopes.
    Program(ScopedBetween),
}

/// The fault of a run: the fault as the simulator has it, where it lands between entries,
/// and on the machine.
#[derive(Clone, Debug)]
struct Faulted {
    /// The fault.
    fault: ScopedFault,
    /// The place between entries of its period it lands at.
    lands: Lands,
    /// Its landing on the machine.
    landing: Landing,
}

impl Faulted {
    /// Whether `entry` of the fault's period runs before the fault lands.
    fn before(&self, entry: Scoped) -> bool {
        let phase = |entry: Scoped| match entry {
            Scoped::Kernel(entry) => entry.phase(),
            Scoped::Program(entry) => entry.phase(),
        };
        match self.lands {
            Lands::Program(at) => {
                phase(entry) < at.phase() || (phase(entry) == at.phase() && at.has_run(entry))
            }
            Lands::Kernel(at) => {
                let kernel = match entry {
                    Scoped::Kernel(entry) => Some(entry),
                    Scoped::Program(_) => followed(entry),
                };
                phase(entry) < at.phase()
                    || (phase(entry) == at.phase() && kernel.is_some_and(|one| at.has_run(one)))
            }
        }
    }
}

/// The kernel's scope's entry a program's `entry` follows in the period with a program: the
/// last of the kernel's before it.
fn followed(entry: Scoped) -> Option<Entry> {
    let mut last = None;
    for one in with_a_program() {
        if one == entry {
            return last;
        }
        if let Scoped::Kernel(kernel) = one {
            last = Some(kernel);
        }
    }
    None
}

/// What the simulator sent in one period: the rows its send handed out, each whole at its
/// place, where it handed out the leaving, and whether its send asked the end.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sent {
    /// The rows, in order.
    pub rows: Vec<Row>,
    /// Every leaving, as how many rows came before it.
    pub leaving: Vec<usize>,
    /// Whether the send asked the end of the run.
    pub asks_the_end: bool,
}

impl Sent {
    /// What `outcomes`, one period's entries of the kernel's scope, sent.
    fn of(outcomes: &[Outcome]) -> Sent {
        let mut sent = Sent::default();
        for outcome in outcomes {
            let before = sent.rows.len();
            sent.rows.extend(outcome.sent.iter().copied());
            sent.leaving
                .extend(outcome.leaving.iter().map(|at| at.saturating_add(before)));
            sent.asks_the_end |= outcome.asks_the_end();
        }
        sent
    }
}

/// The simulator's side of one run.
#[derive(Clone, Debug)]
pub struct Simulated {
    /// The simulator's machine, as far as it has run.
    machine: Machine,
    /// The first period it runs.
    first: u64,
    /// The fault, if there is one.
    fault: Option<Faulted>,
    /// Whether the fault's change has landed and the rest of its period is still to run.
    landed: bool,
    /// What the kernel's scope's entries of the fault's period that ran before it landed
    /// did: the rows its send handed out, where the send ran before the place.
    before_landing: Vec<Outcome>,
    /// What was typed in each period from period 1: the machine's input of it.
    typed: Vec<Vec<u8>>,
    /// Its state at the end of each period run, from the first.
    ends: Vec<Machine>,
    /// With a fault, once the run is over, the simulator's own run of it.
    trial: Option<ScopedRun>,
}

impl Simulated {
    /// The run with nothing wrong, from `first`, the machine's first period.
    pub fn clean(first: u64) -> Result<Simulated, Failure> {
        let mut machine = Machine::boot_system(MACHINE).map_err(refused)?;
        for _ in 1..first {
            machine.tick().map_err(refused)?;
        }
        Ok(Simulated {
            machine,
            first,
            fault: None,
            landed: false,
            before_landing: Vec::new(),
            typed: Vec::new(),
            ends: Vec::new(),
            trial: None,
        })
    }

    /// The run of `fault`, a stored thing changed at a place between entries, of the kernel's
    /// scope's or of the program's, which lands where the machine is stopped in slice
    /// `stop`.
    pub fn fault(fault: &ScopedFault, stop: u64) -> Result<Simulated, Failure> {
        let (lands, change) = match fault {
            ScopedFault::Kernel(OneFault {
                what:
                    What::Stored {
                        change,
                        at: Place::Between(between),
                    },
                ..
            }) => (Lands::Kernel(*between), Put::Kernel(*change)),
            ScopedFault::Program {
                what:
                    ProgramWhat::Stored {
                        change,
                        at: ScopedPlace::Between(between),
                    },
                ..
            } => (Lands::Program(*between), Put::Program(*change)),
            _ => {
                return Err(Failure::Simulator(
                    "only a stored thing changed between entries is put in".to_string(),
                ))
            }
        };
        Ok(Simulated {
            fault: Some(Faulted {
                fault: fault.clone(),
                lands,
                landing: Landing { stop, change },
            }),
            ..Simulated::clean(1)?
        })
    }

    /// The first period.
    pub const fn first(&self) -> u64 {
        self.first
    }

    /// Where the fault lands, if there is one.
    pub fn landing(&self) -> Option<Landing> {
        self.fault.as_ref().map(|faulted| faulted.landing)
    }

    /// Whether the fault's period's drain runs before its place: then its input is the
    /// machine's at the place.
    pub fn drained_at_place(&self) -> bool {
        self.fault
            .as_ref()
            .is_some_and(|faulted| faulted.before(Scoped::Kernel(Entry::Drain)))
    }

    /// Runs `entry` of either scope whole on the simulator's machine, the program's step
    /// calling in the first half of its slice, as in a clean period: what a kernel's entry
    /// did, where it is one.
    fn run(&mut self, entry: Scoped) -> Option<Outcome> {
        match entry {
            Scoped::Kernel(entry) => Some(self.machine.run(entry, Limit::Whole)),
            Scoped::Program(entry) => {
                let _ = self
                    .machine
                    .run_program(entry, StepEnds::Calls(Call::InFirstHalf));
                None
            }
        }
    }

    /// The state at the fault's place, before it lands: the fault's period begun, `taken`,
    /// the machine's input of it read at the place, typed before its drain where the drain
    /// runs before the place, and its entries of both scopes before the place run. Then the
    /// change lands, and the rest of the period waits for [`Simulated::period`]. An input
    /// given where the drain runs after the place, none where it runs before, or one of
    /// another period, is refused.
    pub fn at_place(&mut self, taken: Option<&Taken>) -> Result<Machine, Failure> {
        let faulted = self
            .fault
            .clone()
            .ok_or_else(|| Failure::Simulator("no fault to land".to_string()))?;
        let now = self.machine.tick().map_err(refused)?;
        match (faulted.before(Scoped::Kernel(Entry::Drain)), taken) {
            (true, Some(taken)) => {
                let typed = of_period(taken, now.get())?;
                self.type_in(now, typed);
            }
            (false, None) => {}
            (true, None) | (false, Some(_)) => {
                return Err(Failure::Simulator(format!(
                    "the input at the fault's place in period {} is given where the drain runs \
                     after the place, or not given where it runs before",
                    now.get()
                )))
            }
        }
        let mut ran = Vec::new();
        for entry in with_a_program() {
            if faulted.before(entry) {
                ran.extend(self.run(entry));
            }
        }
        self.before_landing = ran;
        let before = self.machine.clone();
        match faulted.landing.change {
            Put::Kernel(change) => {
                let name = change.name();
                let held = self.machine.read(name).ok_or_else(|| missing(name))?;
                let changed = change.applied(held);
                self.machine.put_by_hand(name, &changed).map_err(refused)?;
            }
            Put::Program(change) => {
                let name = change.name();
                let held = self
                    .machine
                    .read_program(name)
                    .ok_or_else(|| missing_program(name))?;
                let changed = change.applied(held);
                self.machine
                    .put_by_hand_program(name, &changed)
                    .map_err(refused)?;
            }
        }
        self.landed = true;
        Ok(before)
    }

    /// Runs `period`, or where the fault landed in it, what is left of it, with `taken`, the
    /// machine's input of it, typed before its drain where the drain has not run; no entry
    /// after a send that asks the end. Gives back what it sent. An input of another period
    /// is refused.
    pub fn period(&mut self, period: u64, taken: &Taken) -> Result<Sent, Failure> {
        let typed = of_period(taken, period)?;
        let outcomes = if self.landed {
            self.landed = false;
            let faulted = self
                .fault
                .clone()
                .ok_or_else(|| Failure::Simulator("a landing with no fault".to_string()))?;
            if self.machine.now().get() != period {
                return Err(Failure::Simulator(format!(
                    "the fault landed in period {}, and period {period} was asked",
                    self.machine.now().get()
                )));
            }
            if !faulted.before(Scoped::Kernel(Entry::Drain)) {
                self.type_in(Tick::new(period), typed);
            }
            let mut outcomes = core::mem::take(&mut self.before_landing);
            for entry in with_a_program() {
                if !faulted.before(entry) {
                    let Some(outcome) = self.run(entry) else {
                        continue;
                    };
                    let asks = outcome.asks_the_end();
                    outcomes.push(outcome);
                    if asks {
                        break;
                    }
                }
            }
            outcomes
        } else {
            if self.machine.now().get().saturating_add(1) != period {
                return Err(Failure::Simulator(format!(
                    "period {period} asked of the simulator in period {}",
                    self.machine.now().get()
                )));
            }
            self.type_in(Tick::new(period), typed);
            self.machine.clean_scopes().map_err(refused)?.kernel
        };
        self.ends.push(self.machine.clone());
        Ok(Sent::of(&outcomes))
    }

    /// Types `typed` into the simulator's device as `period`'s input, and keeps it.
    fn type_in(&mut self, period: Tick, typed: &[u8]) {
        self.machine.type_in(typed);
        if let Some(at) = usize::try_from(period.get())
            .ok()
            .and_then(|at| at.checked_sub(1))
        {
            if self.typed.len() <= at {
                self.typed.resize(at.saturating_add(1), Vec::new());
            }
            if let Some(kept) = self.typed.get_mut(at) {
                *kept = typed.to_vec();
            }
        }
    }

    /// The state at the end of `period`, if it is one the simulator has run.
    pub fn end_of(&self, period: u64) -> Option<&Machine> {
        let index = usize::try_from(period.checked_sub(self.first)?).ok()?;
        self.ends.get(index)
    }

    /// With a fault, once the run is over: what this run made held to the simulator's own
    /// run of the fault, typed as this run was, in every period both ran; refused where they
    /// differ. With nothing wrong there is nothing to hold.
    pub fn held_to_own(&mut self) -> Result<(), Failure> {
        let Some(faulted) = &self.fault else {
            return Ok(());
        };
        let typed = Typed::given(self.typed.clone());
        let own = trial::run_typed_in(MACHINE, &faulted.fault, &typed).map_err(refused)?;
        self.held_to(&own)?;
        self.trial = Some(own);
        Ok(())
    }

    /// Whether every period's end this run made is `own`'s, in every name of the kernel's
    /// scope `own` keeps and in every byte of the program's, for every period both ran; a
    /// failure, naming the first name and period, where not.
    fn held_to(&self, own: &ScopedRun) -> Result<(), Failure> {
        for note in &own.kernel.periods {
            let Some(end) = self.end_of(note.period.get()) else {
                continue;
            };
            for (name, bytes) in &note.end {
                if end.read(*name) != Some(bytes.as_slice()) {
                    return Err(Failure::Simulator(format!(
                        "the program's run of the fault is not the simulator's own at {name:?} \
                         in period {}",
                        note.period.get()
                    )));
                }
            }
        }
        for note in &own.program {
            let Some(end) = self.end_of(note.period.get()) else {
                continue;
            };
            if end.program_bytes() != note.end {
                return Err(Failure::Simulator(format!(
                    "the program's run of the fault is not the simulator's own in the program's \
                     things in period {}",
                    note.period.get()
                )));
            }
        }
        Ok(())
    }

    /// The simulator's own run of the fault, the kernel's scope's, once the run is over and
    /// held to it.
    pub fn trial(&self) -> Option<&Run> {
        self.trial.as_ref().map(|run| &run.kernel)
    }
}

/// The bytes of `taken`, where it was taken from `period`'s copies; a failure where it is
/// another period's input.
fn of_period(taken: &Taken, period: u64) -> Result<&[u8], Failure> {
    if taken.period() == period {
        Ok(taken.bytes())
    } else {
        Err(Failure::Simulator(format!(
            "period {}'s input given for period {period}",
            taken.period()
        )))
    }
}

/// The simulator's fault, as the program's failure.
fn refused(fault: sos_sim::Fault) -> Failure {
    Failure::Simulator(format!("{fault:?}"))
}

/// A name the simulator could not read, which its map does not leave.
fn missing(name: Name) -> Failure {
    Failure::Simulator(format!("no place for {name:?}"))
}

/// A name of the program's the simulator could not read, which its map does not leave.
fn missing_program(name: ProgramName) -> Failure {
    Failure::Simulator(format!("no place for the program's {name:?}"))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::double::Double;
    use crate::found::{found, found_scoped};
    use crate::keys::Keys;
    use core::num::NonZeroU8;
    use sos_parts::input::{CopyId, InputCopy, INPUT_LEN};
    use sos_parts::program::value::state_of;
    use sos_sim::change::ByteChange;
    use sos_sim::one::Clean;
    use sos_sim::program::{ProgramByte, ProgramChange};
    use sos_types::Hart;

    /// Every name of `machine`, of both scopes, read as the program reads the machine's.
    fn read(machine: &Machine) -> Memory {
        Memory {
            names: Name::all()
                .map(|name| (name, machine.read(name).unwrap().to_vec()))
                .collect(),
            program: ProgramName::all()
                .map(|name| (name, machine.read_program(name).unwrap().to_vec()))
                .collect(),
        }
    }

    /// `bytes` as `period`'s input.
    fn given(period: u64, bytes: &[u8]) -> Taken {
        Taken::given(period, bytes)
    }

    /// Nothing as `period`'s input.
    fn nothing(period: u64) -> Taken {
        Taken::given(period, &[])
    }

    /// `simulated` at its fault's place in `period`, with nothing typed: given as the input
    /// at the place where its drain runs before it.
    fn untyped_at_place(simulated: &mut Simulated, period: u64) -> Machine {
        let taken = simulated.drained_at_place().then(|| nothing(period));
        simulated.at_place(taken.as_ref()).unwrap()
    }

    /// A kernel's fault: H2's round number's first byte turned, between entries at `between`.
    fn kernel_fault(clean: Clean, between: Between) -> ScopedFault {
        let name = Name::Round(Hart::H2);
        let change = Change::Byte(ByteChange::new(name, 0, NonZeroU8::new(0x01).unwrap()).unwrap());
        ScopedFault::Kernel(OneFault {
            clean,
            what: What::Stored {
                change,
                at: Place::Between(between),
            },
        })
    }

    /// A fault of the program's things: H2's round number for the program's first byte
    /// turned, between entries of both scopes at `between`.
    fn program_fault(clean: Clean, between: ScopedBetween) -> ScopedFault {
        let name = ProgramName::Round(Hart::H2);
        let byte = ProgramByte::new(name, 0, NonZeroU8::new(0x01).unwrap()).unwrap();
        ScopedFault::Program {
            clean,
            what: ProgramWhat::Stored {
                change: ProgramChange::Byte(byte),
                at: ScopedPlace::Between(between),
            },
        }
    }

    /// `records/briefs/135`, decided 9, and `141`, decided 8: the simulator beside the
    /// machine is the machine's system, with Bonk, every period the period with a program;
    /// its state at each period's end is that of the simulator's clean periods of the same
    /// system, typed alike, both scopes, and Bonk's state is its step of the keys of each
    /// period. Period 1's first byte, a space, chooses Bonk (`records/briefs/138`, decided
    /// 2), which steps from period 2.
    #[test]
    fn the_clean_run_from_period_1_is_the_machine_s_system_s_clean_periods_typed_as_given() {
        let mut simulated = Simulated::clean(1).unwrap();
        let mut sim = Machine::boot_system(MACHINE).unwrap();
        assert!(sim.has_a_program());
        for period in 1..=6 {
            let mut typed = vec![b'a' + u8::try_from(period).unwrap(); 3];
            if period == 1 {
                typed[0] = b' ';
            }
            simulated.period(period, &given(period, &typed)).unwrap();
            sim.type_in(&typed);
            sim.clean_scopes().unwrap();
            assert_eq!(simulated.end_of(period), Some(&sim), "{period}");
        }
        assert_eq!(simulated.end_of(0), None);
        assert_eq!(simulated.end_of(7), None);
        // Five periods recorded, 2 to 6, the last's value in the slot of round 5: Bonk's
        // start stepped five times, each with the keys typed in its own period.
        let end = simulated.end_of(6).unwrap();
        let slot = sos_types::program::Round::new(5).slot();
        let bytes = end.read_program(ProgramName::Bytes(slot)).unwrap();
        let row = MACHINE.program().unwrap();
        let mut want = (row.start)();
        for period in 2..=6_u8 {
            let keys = sos_parts::input::Input::of(&[b'a' + period; 3]).unwrap();
            want = (row.step)(&state_of(&want.encode()), &keys);
        }
        assert_eq!(bytes, want.encode().as_slice());
    }

    #[test]
    fn a_clean_run_from_a_later_period_moves_the_clock_on_with_nothing_run_before_it() {
        let mut simulated = Simulated::clean(3).unwrap();
        let mut sim = Machine::boot_system(MACHINE).unwrap();
        sim.tick().unwrap();
        sim.tick().unwrap();
        for period in 3..=6 {
            simulated.period(period, &nothing(period)).unwrap();
            sim.clean_scopes().unwrap();
            assert_eq!(simulated.end_of(period), Some(&sim), "{period}");
        }
        assert_eq!(simulated.end_of(2), None);
        assert!(simulated.period(8, &nothing(8)).is_err());
    }

    /// `records/briefs/123`, decided 4: the simulator is given a period's input only for
    /// that period.
    #[test]
    fn an_input_taken_from_another_period_s_copies_is_refused() {
        let mut simulated = Simulated::clean(1).unwrap();
        assert_eq!(
            simulated.period(1, &given(2, b"ab")),
            Err(Failure::Simulator(
                "period 2's input given for period 1".to_string()
            ))
        );
        assert_eq!(simulated.end_of(1), None);
        simulated.period(1, &given(1, b"ab")).unwrap();
    }

    /// The other direction: an earlier period's input, given for a later period, is refused
    /// too, at a period's end and at a fault's place.
    #[test]
    fn an_input_taken_from_an_earlier_period_s_copies_is_refused() {
        let mut simulated = Simulated::clean(1).unwrap();
        simulated.period(1, &given(1, b"ab")).unwrap();
        assert_eq!(
            simulated.period(2, &given(1, b"ab")),
            Err(Failure::Simulator(
                "period 1's input given for period 2".to_string()
            ))
        );
        assert_eq!(simulated.end_of(2), None);
        simulated.period(2, &given(2, b"ab")).unwrap();
        let between = Between::all()
            .into_iter()
            .find(|between| {
                between.has_run(Entry::Drain) && found(Place::Between(*between), 2).is_ok()
            })
            .unwrap();
        let stop = found(Place::Between(between), 2).unwrap();
        let mut simulated = Simulated::fault(&kernel_fault(Clean::One, between), stop).unwrap();
        assert!(simulated.drained_at_place());
        simulated.period(1, &nothing(1)).unwrap();
        assert_eq!(
            simulated.at_place(Some(&given(1, b"ab"))),
            Err(Failure::Simulator(
                "period 1's input given for period 2".to_string()
            ))
        );
    }

    /// `records/briefs/115`, decided 5: what a period's copies hold is typed into the
    /// simulator before its drain, so its copies of that period hold it; where the copies
    /// hold no input of the period, nothing is typed.
    #[test]
    fn the_machine_s_input_of_a_period_is_what_its_copies_of_that_period_hold() {
        let mut keys = Keys::default();
        keys.type_after(&mut Double::new(1, None), 0, b"typed")
            .unwrap();
        let mut simulated = Simulated::clean(1).unwrap();
        simulated.period(1, &given(1, b"typed")).unwrap();
        let memory = read(simulated.end_of(1).unwrap());
        let third = <[u8; INPUT_LEN]>::try_from(memory.get(Name::Input(CopyId::Third))).unwrap();
        assert!(InputCopy::decode(&third).unwrap().typed().eq(b"typed"));
        assert_eq!(keys.clone().take(&memory, 2).unwrap().bytes(), b"");
        assert_eq!(keys.take(&memory, 1).unwrap().bytes(), b"typed");
        simulated.period(2, &nothing(2)).unwrap();
        let memory = read(simulated.end_of(2).unwrap());
        assert_eq!(keys.take(&memory, 2).unwrap().bytes(), b"");
    }

    /// A fault of the kernel's scope's, beside the program, is run as the simulator's own
    /// run of it with a program runs it at every place the machine finds: its state at the
    /// place is, in the kernel's scope, the run without a program's there, and every period's
    /// end is the own run's, both scopes.
    #[test]
    fn a_kernel_s_fault_is_run_as_the_simulator_s_own_run_runs_it_at_every_place_the_machine_finds()
    {
        for clean in Clean::ALL {
            for between in Between::all() {
                let period = clean.periods() + 1;
                let Ok(stop) = found(Place::Between(between), period) else {
                    continue;
                };
                let fault = kernel_fault(clean, between);
                let mut simulated = Simulated::fault(&fault, stop).unwrap();
                assert_eq!(simulated.landing().unwrap().stop, stop);
                for one in 1..=6 {
                    if one == period {
                        let before = untyped_at_place(&mut simulated, one);
                        let alone =
                            sos_sim::trial::state_at(clean, Place::Between(between)).unwrap();
                        assert_eq!(before.kernel_bytes(), alone.kernel_bytes(), "{fault:?}");
                    }
                    simulated.period(one, &nothing(one)).unwrap();
                }
                simulated.held_to_own().unwrap();
                assert!(simulated.trial().is_some());
                assert_eq!(simulated.first(), 1);
            }
        }
    }

    /// `records/briefs/135`, decided 9: a changed byte of a stored thing of the program's is
    /// put in at the fault's place, at every place between entries of both scopes the
    /// machine finds, and run as the simulator's own run of it runs it: its state at the
    /// place is the own run's there, and every period's end is the own run's, both scopes.
    #[test]
    fn a_program_s_fault_is_run_as_the_simulator_s_own_run_runs_it_at_every_place_the_machine_finds(
    ) {
        let mut tried = 0;
        for clean in Clean::ALL {
            for between in ScopedBetween::all() {
                let period = clean.periods() + 1;
                let Ok(stop) = found_scoped(ScopedPlace::Between(between), period) else {
                    continue;
                };
                let fault = program_fault(clean, between);
                let mut simulated = Simulated::fault(&fault, stop).unwrap();
                assert!(simulated.landing().unwrap().change.is_program_s());
                // A space in period 1 chooses Bonk, as the own run's state at the place is
                // typed (`records/briefs/138`, decided 8).
                let input = |one: u64| {
                    if one == 1 {
                        given(1, b" ")
                    } else {
                        nothing(one)
                    }
                };
                for one in 1..=6 {
                    if one == period {
                        let drained = simulated.drained_at_place();
                        let taken = drained.then(|| input(one));
                        let mut before = simulated.at_place(taken.as_ref()).unwrap();
                        // Before period 1's drain the own run's space waits in the device,
                        // where the machine's input is typed only at the drain.
                        if one == 1 && !drained {
                            before.type_in(b" ");
                        }
                        let place = ScopedPlace::Between(between);
                        let own = trial::state_at_in(MACHINE, clean, place).unwrap();
                        assert_eq!(before, own, "{fault:?}");
                    }
                    simulated.period(one, &input(one)).unwrap();
                }
                simulated.held_to_own().unwrap();
                tried += 1;
            }
        }
        assert!(tried > 0);
    }

    /// `records/briefs/119-handback.md`, part 5, the break B22: in a fault's period the
    /// machine's input is typed into the simulator once, before its drain, whether the fault
    /// lands before the drain, at the first look's edge, or after it, with the drain run and
    /// no look. So every period's three copies hold that period's bytes and that period, and
    /// nothing is left in the device: typed twice, the next period's drain would take two
    /// periods' bytes; not typed, the fault's period's copies would hold none.
    #[test]
    fn in_a_fault_s_period_its_input_is_typed_once_before_its_drain_on_either_side_of_it() {
        use sos_sim::Phase;
        let after = Between::all()
            .into_iter()
            .find(|between| {
                between.phase() == Phase::FirstLook
                    && between.has_run(Entry::Drain)
                    && found(Place::Between(*between), 2).is_ok()
            })
            .unwrap();
        for (between, drained) in [(Between::edge(Phase::FirstLook), false), (after, true)] {
            let fault = kernel_fault(Clean::One, between);
            let stop = found(Place::Between(between), 2).unwrap();
            let mut simulated = Simulated::fault(&fault, stop).unwrap();
            assert_eq!(simulated.drained_at_place(), drained);
            for period in 1..=4 {
                let typed = [b'a' + u8::try_from(period).unwrap(); 3];
                let taken = given(period, &typed);
                if period == 2 {
                    simulated.at_place(drained.then_some(&taken)).unwrap();
                }
                simulated.period(period, &taken).unwrap();
                let end = simulated.end_of(period).unwrap();
                for id in CopyId::ALL {
                    let bytes = <[u8; INPUT_LEN]>::try_from(end.read(Name::Input(id)).unwrap());
                    let copy = InputCopy::decode(&bytes.unwrap()).unwrap();
                    assert!(copy.typed().eq(&typed), "{drained} {period} {id:?}");
                    assert_eq!(copy.period().get(), period, "{drained} {id:?}");
                }
                assert_eq!(end.device().held(), [], "{drained} {period}");
            }
        }
    }

    /// The program's run of a fault, where it differs from the simulator's own, is refused
    /// (`records/briefs/95`): its state at the end of a period is changed, one byte of one
    /// name the simulator's own run keeps, for every such name and every period the program
    /// ran, and each is held to the simulator's own run and refused, naming the name and the
    /// period; and so is a byte of the program's things (`records/briefs/135`). As made, it
    /// is held and not refused.
    #[test]
    fn the_program_s_run_of_a_fault_where_it_differs_from_the_simulator_s_own_is_refused() {
        let between = Between::all()[0];
        let fault = kernel_fault(Clean::One, between);
        let mut simulated = Simulated::fault(&fault, 0).unwrap();
        for one in 1..=6 {
            if one == 2 {
                untyped_at_place(&mut simulated, one);
            }
            simulated.period(one, &nothing(one)).unwrap();
        }
        let own = trial::run_typed_in(MACHINE, &fault, &Typed::given(Vec::new())).unwrap();
        assert_eq!(simulated.held_to(&own), Ok(()));
        let mut refused = 0;
        for note in own
            .kernel
            .periods
            .iter()
            .filter(|note| note.period.get() <= 6)
        {
            let period = note.period.get();
            for (kept, bytes) in &note.end {
                let mut differs = simulated.clone();
                let index = usize::try_from(period - differs.first).unwrap();
                let mut changed = bytes.clone();
                changed[0] ^= 0x80;
                differs.ends[index].put_by_hand(*kept, &changed).unwrap();
                let said = format!(
                    "the program's run of the fault is not the simulator's own at {kept:?} in \
                     period {period}"
                );
                assert_eq!(
                    differs.held_to(&own),
                    Err(Failure::Simulator(said)),
                    "{kept:?} {period}"
                );
                refused += 1;
            }
            let mut differs = simulated.clone();
            let index = usize::try_from(period - differs.first).unwrap();
            let name = ProgramName::Round(Hart::H1);
            let mut round = differs.ends[index].read_program(name).unwrap().to_vec();
            round[0] ^= 0x80;
            differs.ends[index]
                .put_by_hand_program(name, &round)
                .unwrap();
            let said = format!(
                "the program's run of the fault is not the simulator's own in the program's \
                 things in period {period}"
            );
            assert_eq!(differs.held_to(&own), Err(Failure::Simulator(said)));
        }
        assert!(refused >= 6 * 4, "{refused}");
    }

    #[test]
    fn only_a_stored_thing_changed_between_entries_is_run() {
        let fault = ScopedFault::Kernel(OneFault {
            clean: Clean::None,
            what: What::EndsEarly {
                entry: sos_sim::Entry::Vote(Hart::H0),
                after: 0,
            },
        });
        assert!(Simulated::fault(&fault, 0).is_err());
    }
}
