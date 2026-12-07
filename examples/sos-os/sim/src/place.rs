//! Where a fault lands in its period. `simulator.md`, "The faults", where it
//! lands: at every edge; inside every phase with every subset of that phase's entries
//! having already run, but in the first look's phase none with a look run and the drain
//! not, since in lies before every look, and in the work's phase none with the send run,
//! since out lies after the work (`edge.md`, "A period, with the edge"); in the
//! repair phase, which goes in order, between slices; and the places inside an entry that
//! the page names.
//!
//! A place is a typed value, and every place there is comes from [`Between::all`] or is
//! one of the three inside an entry, so a place the page does not name cannot be written.

use crate::{schedule, Entry, Phase};
use sos_parts::tables::{Doing, PARTS};
use sos_types::{Seat, Third};

/// The entries of `phase`, in schedule order.
pub fn entries_of(phase: Phase) -> Vec<Entry> {
    schedule()
        .into_iter()
        .filter(|entry| entry.phase() == phase)
        .collect()
}

/// A place between two entries of a period: in `phase`, the entries of a subset have run
/// and the others have not. With none run it is the edge before the phase.
///
/// The set with every entry run is left out: it is the edge before the next phase, and the
/// set after the repair phase is the edge before the next period's first look. In repair
/// the harts go in order, so the only sets are the first so many slices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Between {
    phase: Phase,
    /// Bit `i` is set when the phase's entry `i`, in schedule order, has run.
    ran: u32,
}

impl Between {
    /// The edge before `phase`.
    pub const fn edge(phase: Phase) -> Between {
        Between { phase, ran: 0 }
    }

    /// Every place between entries of a period, in the order of the phases, and within a
    /// phase by the set that has run, read as a number. In the first look's phase the drain
    /// runs first: it lies in the in slice, before every look (`edge.md`, "A period, with
    /// the edge"), so a set with a look run and the drain not is no place. In the work's
    /// phase the send runs last: it lies in the out slice, after the work, so a set with the
    /// send run and a doing not is no place, and the one set with the send run is every
    /// entry, the edge before the next phase (`records/briefs/120`, item 4).
    pub fn all() -> Vec<Between> {
        Phase::ALL
            .into_iter()
            .flat_map(|phase| {
                let entries = entries_of(phase);
                let full = full(entries.len());
                let drain = bit_of(&entries, Entry::Drain);
                let send = bit_of(&entries, Entry::Send);
                (0..full)
                    .filter(move |ran| phase != Phase::Repair || is_prefix(*ran))
                    .filter(move |ran| drain.is_none_or(|bit| *ran == 0 || ran & bit != 0))
                    .filter(move |ran| send.is_none_or(|bit| ran & bit == 0))
                    .map(move |ran| Between { phase, ran })
            })
            .collect()
    }

    /// The place in `phase` where exactly `ran` of its entries have run, if the page names
    /// one: `ran` is a set of the phase's own entries, not all of them, and in repair the
    /// first so many.
    pub fn new(phase: Phase, ran: &[Entry]) -> Option<Between> {
        let entries = entries_of(phase);
        let mut bits: u32 = 0;
        for entry in ran {
            let at = entries.iter().position(|one| one == entry)?;
            bits |= 1_u32.checked_shl(u32::try_from(at).ok()?)?;
        }
        Between::all()
            .into_iter()
            .find(|place| place.phase == phase && place.ran == bits)
    }

    /// The phase it is in.
    pub const fn phase(self) -> Phase {
        self.phase
    }

    /// Whether `entry`, of this place's phase, has run when the fault lands here.
    pub fn has_run(self, entry: Entry) -> bool {
        entries_of(self.phase)
            .iter()
            .position(|one| *one == entry)
            .and_then(|at| u32::try_from(at).ok())
            .and_then(|at| 1_u32.checked_shl(at))
            .is_some_and(|bit| self.ran & bit != 0)
    }

    /// The entries that have run when the fault lands here, in schedule order.
    pub fn ran(self) -> Vec<Entry> {
        entries_of(self.phase)
            .into_iter()
            .filter(|entry| self.has_run(*entry))
            .collect()
    }
}

/// The set of every one of `count` entries.
fn full(count: usize) -> u32 {
    u32::try_from(count)
        .ok()
        .and_then(|count| 1_u32.checked_shl(count))
        .map_or(0, |past| past.saturating_sub(1))
}

/// The bit of `entry` in a set of `entries`, if it is one of them.
fn bit_of(entries: &[Entry], entry: Entry) -> Option<u32> {
    let at = entries.iter().position(|one| *one == entry)?;
    1_u32.checked_shl(u32::try_from(at).ok()?)
}

/// Whether the set `ran` is the first so many entries.
fn is_prefix(ran: u32) -> bool {
    ran & ran.wrapping_add(1) == 0
}

/// A place inside an entry that the page names, where a hand's write lands after a count
/// of the entry's writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Within {
    /// A stage, or its period, after the kernel filled it and before its step writes it.
    StageBeforeStep(Doing),
    /// A stage, or its period, after its step wrote it and before the kernel copies it.
    StageBeforeCopy(Doing),
    /// A member's own other slot, after its second look has copied side A's and before
    /// the look checks it.
    MemberCopied(Third),
}

impl Within {
    /// Every place inside an entry: each doing's two, in doing order, then each member's.
    pub fn all() -> Vec<Within> {
        Doing::all()
            .flat_map(|doing| {
                [
                    Within::StageBeforeStep(doing),
                    Within::StageBeforeCopy(doing),
                ]
            })
            .chain(Third::ALL.map(Within::MemberCopied))
            .collect()
    }

    /// The entry it is inside.
    pub const fn entry(self) -> Entry {
        match self {
            Within::StageBeforeStep(doing) | Within::StageBeforeCopy(doing) => Entry::Doing(doing),
            Within::MemberCopied(member) => Entry::SecondLook(Seat::Member(member)),
        }
    }

    /// After how many of the entry's writes it is: the fill's two, the stage's bytes and
    /// then its period; those and the step's write; a member's copy of every part, bytes
    /// and label.
    pub const fn after(self) -> usize {
        match self {
            Within::StageBeforeStep(_) => 2,
            Within::StageBeforeCopy(_) => 3,
            Within::MemberCopied(_) => PARTS.saturating_mul(2),
        }
    }
}

/// Where a fault lands: between entries, or inside one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Between entries.
    Between(Between),
    /// Inside an entry.
    Within(Within),
}

impl Place {
    /// The phase it is in.
    pub const fn phase(self) -> Phase {
        match self {
            Place::Between(between) => between.phase(),
            Place::Within(within) => within.entry().phase(),
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::one::Clean;
    use crate::trial::state_at;
    use sos_parts::kernel_part::KernelPart;
    use sos_parts::map::Name;
    use sos_types::{Part, Tick, PATTERN};

    /// `simulator.md`, "The faults": "A stage is changed before its step writes
    /// it, and after its step is done and before the kernel copies it." Before its step: the
    /// fill whole, the stage the pattern and its period this one. Before its copy: the step's
    /// result written.
    #[test]
    fn a_doing_s_two_places_are_after_its_fill_whole_and_after_its_step_s_write() {
        for clean in Clean::ALL {
            let now = Tick::new(clean.periods() + 1);
            for doing in Doing::all() {
                let before_step =
                    state_at(clean, Place::Within(Within::StageBeforeStep(doing))).unwrap();
                let stage = before_step.read(Name::Stage(doing)).unwrap();
                assert!(stage.iter().all(|byte| *byte == PATTERN), "{doing:?}");
                let period = before_step.read(Name::StagePeriod(doing)).unwrap();
                assert_eq!(period, now.encode(), "{clean:?} {doing:?}");

                let before_copy =
                    state_at(clean, Place::Within(Within::StageBeforeCopy(doing))).unwrap();
                let stage = before_copy.read(Name::Stage(doing)).unwrap();
                let value = KernelPart::decode(&stage.try_into().unwrap());
                assert!(value.is_some(), "{clean:?} {doing:?}");
            }
        }
    }

    #[test]
    fn a_period_has_sixty_nine_places_between_entries() {
        // Six edges; then, inside the first look's phase, the drain alone, and the drain with
        // every set of the four looks but none and all: 15; inside the three other phases of
        // four entries that may run in any order, every set but none and all: 14 each; the
        // work phase's two doings, either or both, and the send after them: 3; the repair
        // phase's first one, two and three slices. 87 while a look could run before the
        // drain (`records/briefs/108-handback.md`, part 2); 72 while the send could run
        // before a doing (`records/briefs/114-handback.md`, part 9).
        assert_eq!(Between::all().len(), 6 + 15 + 3 * 14 + 3 + 3);
        assert_eq!(Between::all().len(), 69);
        let edges = Between::all()
            .into_iter()
            .filter(|place| place.ran().is_empty())
            .count();
        assert_eq!(edges, 6);
    }

    /// `edge.md`, "A period, with the edge": in lies before the first look. In every place
    /// between entries of the first look's phase where a look has run, the drain has run.
    #[test]
    fn no_place_has_a_look_run_before_the_drain() {
        let first: Vec<Between> = Between::all()
            .into_iter()
            .filter(|place| place.phase() == Phase::FirstLook)
            .collect();
        assert_eq!(first.len(), 16);
        for place in first {
            if place.ran().iter().any(|entry| *entry != Entry::Drain) {
                assert!(place.has_run(Entry::Drain), "{place:?}");
            }
        }
        assert_eq!(
            Between::new(Phase::FirstLook, &[Entry::FirstLook(Seat::Coordinator)]),
            None
        );
    }

    /// `edge.md`, "A period, with the edge": out lies after the work. In no place between
    /// entries of the work's phase has the send run: it runs only once both doings have,
    /// and that set is the edge before the next phase (`records/briefs/114-handback.md`,
    /// part 9; `records/briefs/120`, item 4).
    #[test]
    fn no_place_has_the_send_run_before_the_doings() {
        let work: Vec<Between> = Between::all()
            .into_iter()
            .filter(|place| place.phase() == Phase::Work)
            .collect();
        // The edge, and each doing or both run.
        assert_eq!(work.len(), 4);
        for place in work {
            assert!(!place.has_run(Entry::Send), "{place:?}");
        }
        assert_eq!(Between::new(Phase::Work, &[Entry::Send]), None);
    }

    #[test]
    fn a_place_is_made_again_from_its_phase_and_what_has_run() {
        for place in Between::all() {
            assert_eq!(Between::new(place.phase(), &place.ran()), Some(place));
        }
        let all = entries_of(Phase::Vote);
        assert_eq!(Between::new(Phase::Vote, &all), None);
        let repair = entries_of(Phase::Repair);
        assert_eq!(Between::new(Phase::Repair, &repair[1..2]), None);
    }
}
