//! Faults of a stored thing changed, drawn from the simulator's own lists by a seed, across
//! every kind of name, the program's things among them, and every phase. `records/briefs/79`,
//! decided 4 and Show 2; `records/briefs/135`, decided 9; `simulator.md`, "The faults" and
//! "What is run".
//!
//! The lists are `sim`'s, and the draw is `sim`'s: the `n`th index drawn from a seed is a
//! function of the seed and `n` alone. The program goes round the kinds of name and the
//! phases in turn: its `i`th fault is the next drawn whose name is of kind `i mod 12`, the
//! map's eleven in the order of the map and then a stored thing of the program's, and whose
//! place is in phase `i / 12 mod 6`, and whose place the machine finds by
//! [`crate::found`]'s rule. A fault of the kernel's scope's is drawn from the list of the
//! system without a program and run beside the program, as `sim`'s run of a system with a
//! program runs it; a fault of the program's things from the list of the system with the
//! counter. A draw of the kind and phase wanted that is left out by that rule is counted, by
//! its reason. So the same seed gives the same faults, and the first 72 meet every kind of
//! name in every phase.
//!
//! Asked, it draws among the faults of an input copy alone that land after their period's
//! drain and before its step, after one clean period or more, so that the copy changed
//! holds what was typed after the period before (`records/briefs/123`, item 4).

use crate::failure::Failure;
use crate::found::{found, found_scoped, LeftOut};
use sos_parts::map::Name;
use sos_parts::tables::Doing;
use sos_sim::kinds::List;
use sos_sim::one::{OneFault, What};
use sos_sim::place::Place;
use sos_sim::scoped::kinds::ScopedList;
use sos_sim::scoped::one::{ProgramWhat, ScopedFault};
use sos_sim::{Entry, Phase};

/// How many kinds of name there are: as many as the map has runs, and the program's stored
/// things, one kind more.
pub const KINDS: usize = 12;

/// The kind of a stored thing of the program's: the last.
pub const PROGRAM_S: usize = 11;

/// How many draws the program makes at most for one fault before it says none was found.
const DRAWS: u64 = 100_000_000;

/// The kind of `name`, in the order of the map's runs.
pub fn kind(name: Name) -> usize {
    match name {
        Name::Label { .. } => 0,
        Name::Bytes { .. } => 1,
        Name::Round(_) => 2,
        Name::First { .. } => 3,
        Name::Second { .. } => 4,
        Name::Vote { .. } => 5,
        Name::Reference { .. } => 6,
        Name::Fixed(_) => 7,
        Name::StagePeriod(_) => 8,
        Name::Stage(_) => 9,
        Name::Input(_) => 10,
    }
}

/// The simulator's lists a draw is made from: the kernel's scope's stored things changed,
/// and the program's.
#[derive(Clone, Copy, Debug)]
pub struct Lists<'l> {
    /// The list of a stored thing of the kernel's scope's changed.
    pub kernel: &'l List,
    /// The list of a stored thing of the program's changed.
    pub program: &'l ScopedList,
}

/// One fault drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drawn {
    /// Its index in the simulator's list it was drawn from, by which it can be run again
    /// alone.
    pub index: u64,
    /// The fault, of the kernel's scope's things or of the program's.
    pub fault: ScopedFault,
    /// The slice the machine is stopped in for it.
    pub stop: u64,
}

impl Drawn {
    /// Whether it is of the program's things.
    pub const fn is_program_s(&self) -> bool {
        matches!(self.fault, ScopedFault::Program { .. })
    }
}

/// What a draw gives back: the faults, and how many draws it took and why some were left
/// out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draws {
    /// The faults, in order.
    pub drawn: Vec<Drawn>,
    /// How many indexes were drawn in all.
    pub tried: u64,
    /// How many of them, of the kind of name and the phase wanted, were left out as inside
    /// an entry.
    pub inside: u64,
    /// How many, of the kind of name and the phase wanted, were left out as among the
    /// entries of one slice.
    pub among: u64,
}

/// Which faults a draw is among.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Among {
    /// Every kind of name in every phase, in turn.
    All,
    /// Faults of an input copy that land after their period's drain and before its step,
    /// after one clean period or more: so the copy changed holds what was typed after the
    /// period before, where anything was, and the step has yet to take it
    /// (`records/briefs/123`, item 4). Going round, one fault in twelve is of an input
    /// copy, and of those only some land there.
    TypedInput,
}

/// The kind of name of an input copy.
const INPUT: usize = 10;

/// `count` faults drawn from `lists` by `seed`, going round every kind of name in every
/// phase.
pub fn draw(lists: Lists<'_>, seed: u64, count: usize) -> Result<Draws, Failure> {
    draw_among(lists, seed, count, Among::All)
}

/// Whether `fault` lands after its period's drain and before its step: in the first look's
/// phase with the drain run, or in the work's with no doing run.
fn between_the_drain_and_the_step(fault: &OneFault) -> bool {
    let What::Stored {
        at: Place::Between(between),
        ..
    } = fault.what
    else {
        return false;
    };
    match between.phase() {
        Phase::FirstLook => between.has_run(Entry::Drain),
        Phase::Work => !Doing::all().any(|doing| between.has_run(Entry::Doing(doing))),
        Phase::SecondLook | Phase::Vote | Phase::Record | Phase::Repair => false,
    }
}

/// One index drawn from a list of `count` faults: what was drawn, or a failure.
fn drawn_index(seed: u64, draws: &mut Draws, count: u64) -> Result<u64, Failure> {
    let index = sos_sim::draw::index(seed, draws.tried, count)
        .ok_or_else(|| Failure::Simulator("an empty list".to_string()))?;
    draws.tried = draws.tried.saturating_add(1);
    Ok(index)
}

/// `count` faults drawn from `lists` by `seed`, among those `among` says.
pub fn draw_among(
    lists: Lists<'_>,
    seed: u64,
    count: usize,
    among: Among,
) -> Result<Draws, Failure> {
    let mut draws = Draws::default();
    for i in 0..count {
        let kind_wanted = match among {
            Among::All => i.checked_rem(KINDS).unwrap_or(0),
            Among::TypedInput => INPUT,
        };
        let phase_wanted = i
            .checked_div(KINDS)
            .and_then(|turn| turn.checked_rem(Phase::ALL.len()))
            .and_then(|at| Phase::ALL.get(at).copied())
            .unwrap_or(Phase::FirstLook);
        let wanted = |fault: &OneFault, name: Name| match among {
            Among::All => kind(name) == kind_wanted && fault.lands_in() == phase_wanted,
            Among::TypedInput => {
                kind(name) == INPUT
                    && fault.clean.periods() >= 1
                    && between_the_drain_and_the_step(fault)
            }
        };
        let drawn = loop {
            if draws.tried >= DRAWS.saturating_mul(u64::try_from(count).unwrap_or(u64::MAX)) {
                return Err(Failure::Simulator(format!(
                    "no fault of kind {kind_wanted} in {phase_wanted:?}, among {among:?}, in {} \
                     draws",
                    draws.tried
                )));
            }
            let (index, fault, found) = if kind_wanted == PROGRAM_S {
                let index = drawn_index(seed, &mut draws, lists.program.count())?;
                let fault = lists
                    .program
                    .get(index)
                    .ok_or_else(|| Failure::Simulator(format!("no fault at index {index}")))?;
                let ScopedFault::Program {
                    clean,
                    what: ProgramWhat::Stored { at, .. },
                } = &fault
                else {
                    return Err(Failure::Simulator(format!(
                        "a fault not of a stored thing of the program's at index {index}"
                    )));
                };
                if fault.lands_in() != phase_wanted {
                    continue;
                }
                let found = found_scoped(*at, clean.periods().saturating_add(1));
                (index, fault, found)
            } else {
                let index = drawn_index(seed, &mut draws, lists.kernel.count())?;
                let fault = lists
                    .kernel
                    .get(index)
                    .ok_or_else(|| Failure::Simulator(format!("no fault at index {index}")))?;
                let What::Stored { change, at } = fault.what else {
                    return Err(Failure::Simulator(format!(
                        "a fault not of a stored thing at index {index}"
                    )));
                };
                if !wanted(&fault, change.name()) {
                    continue;
                }
                let found = found(at, fault.clean.periods().saturating_add(1));
                (index, ScopedFault::Kernel(fault), found)
            };
            match found {
                Ok(stop) => break Drawn { index, fault, stop },
                Err(LeftOut::Inside(_) | LeftOut::InsideProgram(_)) => {
                    draws.inside = draws.inside.saturating_add(1);
                }
                Err(LeftOut::Among) => draws.among = draws.among.saturating_add(1),
            }
        };
        draws.drawn.push(drawn);
    }
    Ok(draws)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use sos_sim::kinds::FaultKind;
    use sos_sim::scoped::kinds::ScopedKind;
    use sos_sim::scoped::place::ScopedPlace;
    use std::collections::HashSet;
    use std::sync::OnceLock;

    /// The simulator's lists of a stored thing changed, made once for these tests.
    fn lists() -> Lists<'static> {
        static KERNEL: OnceLock<List> = OnceLock::new();
        static PROGRAM: OnceLock<ScopedList> = OnceLock::new();
        Lists {
            kernel: KERNEL.get_or_init(|| List::new(FaultKind::Stored).unwrap()),
            program: PROGRAM.get_or_init(|| ScopedList::new(ScopedKind::ProgramStored).unwrap()),
        }
    }

    /// The kind of name a drawn fault changes.
    fn kind_of(drawn: &Drawn) -> usize {
        match &drawn.fault {
            ScopedFault::Kernel(fault) => {
                let What::Stored { change, .. } = fault.what else {
                    unreachable!("{drawn:?}");
                };
                kind(change.name())
            }
            ScopedFault::Program { .. } => PROGRAM_S,
        }
    }

    /// `records/briefs/135`, decided 9: going round twelve kinds, the program's stored
    /// things the twelfth, the first seventy-two meet every kind in every phase, each at a
    /// place the machine finds, and each is the fault at its index of its list.
    #[test]
    fn the_first_seventy_two_meet_every_kind_of_name_in_every_phase_each_at_a_place_found() {
        let draws = draw(lists(), 79, 72).unwrap();
        assert_eq!(draws.drawn.len(), 72);
        let mut met = HashSet::new();
        for (i, drawn) in draws.drawn.iter().enumerate() {
            let phase = drawn.fault.lands_in();
            assert_eq!(kind_of(drawn), i % KINDS, "{drawn:?}");
            assert_eq!(phase, Phase::ALL[(i / KINDS) % 6], "{drawn:?}");
            let period = drawn.fault.clean().periods() + 1;
            match &drawn.fault {
                ScopedFault::Kernel(fault) => {
                    let What::Stored { at, .. } = fault.what else {
                        unreachable!()
                    };
                    assert_eq!(found(at, period), Ok(drawn.stop), "{drawn:?}");
                    assert_eq!(lists().kernel.get(drawn.index).as_ref(), Some(fault));
                }
                ScopedFault::Program { what, .. } => {
                    let ProgramWhat::Stored { at, .. } = what else {
                        unreachable!()
                    };
                    assert!(matches!(at, ScopedPlace::Between(_)), "{drawn:?}");
                    assert_eq!(found_scoped(*at, period), Ok(drawn.stop), "{drawn:?}");
                    assert_eq!(lists().program.get(drawn.index), Some(drawn.fault.clone()));
                }
            }
            assert_eq!(drawn.is_program_s(), i % KINDS == PROGRAM_S);
            met.insert((kind_of(drawn), format!("{phase:?}")));
        }
        assert_eq!(met.len(), 72);
        assert!(draws.tried >= 72);
        assert!(draws.inside + draws.among > 0);
    }

    /// `records/briefs/123`, item 4: drawn among the faults of a typed input copy, every
    /// fault is of an input copy, after one clean period or more, landing after its period's
    /// drain and before its step, at a place the machine finds; and both such places are met.
    #[test]
    fn drawn_among_typed_input_copies_every_fault_is_of_a_copy_between_the_drain_and_the_step() {
        let draws = draw_among(lists(), 123, 12, Among::TypedInput).unwrap();
        assert_eq!(draws.drawn.len(), 12);
        let mut places = HashSet::new();
        for drawn in &draws.drawn {
            let ScopedFault::Kernel(fault) = &drawn.fault else {
                unreachable!("{drawn:?}");
            };
            let What::Stored {
                change,
                at: Place::Between(between),
            } = fault.what
            else {
                unreachable!("{drawn:?}");
            };
            assert_eq!(kind(change.name()), 10, "{drawn:?}");
            assert!(fault.clean.periods() >= 1, "{drawn:?}");
            let drain_run = between.phase() > Phase::FirstLook || between.has_run(Entry::Drain);
            let step_run = between.phase() > Phase::Work
                || Doing::all().any(|doing| between.has_run(Entry::Doing(doing)));
            assert!(drain_run && !step_run, "{drawn:?}");
            assert_eq!(
                found(Place::Between(between), fault.clean.periods() + 1),
                Ok(drawn.stop)
            );
            places.insert(between.phase().index());
        }
        assert_eq!(places.len(), 2, "{places:?}");
        assert_eq!(
            draws,
            draw_among(lists(), 123, 12, Among::TypedInput).unwrap()
        );
    }

    #[test]
    fn the_same_seed_draws_the_same_faults_and_another_seed_others() {
        let one = draw(lists(), 5, 12).unwrap();
        assert_eq!(one, draw(lists(), 5, 12).unwrap());
        assert_ne!(one.drawn, draw(lists(), 6, 12).unwrap().drawn);
    }
}
