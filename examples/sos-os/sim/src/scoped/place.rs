//! Where a fault of a program's things lands in its period. `records/briefs/132`, decided 6:
//! at every edge of a period with a program, and inside every phase that has entries of the
//! program, with every subset of that phase's entries of both scopes having run; and inside
//! the program's doing, its stage changed before its step writes it and after the step is
//! done and before the copy.
//!
//! As the kernel's `place`, said for a period with a program: in the first look's phase no
//! set with an entry run and the drain not, since in lies before every look; in the work's
//! phase none with the send run, since out lies after the work; in repair, where the harts
//! go in turn, each the kernel's scope and then the program's, only the first so many
//! entries. Every phase of a period has entries of the program, so every phase has places.
//! A place is a typed value, and every place there is comes from [`ScopedBetween::all`] or
//! is one of the two inside the program's doing.

use crate::program::{with_a_program, ProgramEntry, Scoped};
use crate::{Entry, Phase};
use sos_types::Hart;

/// The phase a scoped entry runs in.
pub const fn phase_of(entry: Scoped) -> Phase {
    match entry {
        Scoped::Kernel(entry) => entry.phase(),
        Scoped::Program(entry) => entry.phase(),
    }
}

/// The hart a scoped entry runs on.
pub const fn hart_of(entry: Scoped) -> Hart {
    match entry {
        Scoped::Kernel(entry) => entry.hart(),
        Scoped::Program(entry) => entry.hart(),
    }
}

/// The entries of both scopes of `phase`, in the order of a period with a program.
pub fn entries_of(phase: Phase) -> Vec<Scoped> {
    with_a_program()
        .filter(|entry| phase_of(*entry) == phase)
        .collect()
}

/// A place between two entries of a period with a program: in `phase`, the entries of a
/// subset of both scopes' entries of that phase have run and the others have not. With none
/// run it is the edge before the phase. The set with every entry run is left out: it is the
/// edge before the next phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScopedBetween {
    phase: Phase,
    /// Bit `i` is set when the phase's entry `i`, in the period's order, has run.
    ran: u32,
}

impl ScopedBetween {
    /// The edge before `phase`.
    pub const fn edge(phase: Phase) -> ScopedBetween {
        ScopedBetween { phase, ran: 0 }
    }

    /// Every place between entries of a period with a program, in the order of the phases,
    /// and within a phase by the set that has run, read as a number.
    pub fn all() -> Vec<ScopedBetween> {
        Phase::ALL
            .into_iter()
            .flat_map(|phase| {
                let entries = entries_of(phase);
                let full = full(entries.len());
                let drain = bit_of(&entries, Scoped::Kernel(Entry::Drain));
                let send = bit_of(&entries, Scoped::Kernel(Entry::Send));
                (0..full)
                    .filter(move |ran| phase != Phase::Repair || is_prefix(*ran))
                    .filter(move |ran| drain.is_none_or(|bit| *ran == 0 || ran & bit != 0))
                    .filter(move |ran| send.is_none_or(|bit| ran & bit == 0))
                    .map(move |ran| ScopedBetween { phase, ran })
            })
            .collect()
    }

    /// The place in `phase` where exactly the entries `ran` have run, if there is one.
    pub fn new(phase: Phase, ran: &[Scoped]) -> Option<ScopedBetween> {
        let entries = entries_of(phase);
        let mut bits: u32 = 0;
        for entry in ran {
            let at = entries.iter().position(|one| one == entry)?;
            bits |= 1_u32.checked_shl(u32::try_from(at).ok()?)?;
        }
        ScopedBetween::all()
            .into_iter()
            .find(|place| place.phase == phase && place.ran == bits)
    }

    /// The phase it is in.
    pub const fn phase(self) -> Phase {
        self.phase
    }

    /// Whether `entry`, of this place's phase, has run when the fault lands here.
    pub fn has_run(self, entry: Scoped) -> bool {
        bit_of(&entries_of(self.phase), entry).is_some_and(|bit| self.ran & bit != 0)
    }

    /// The entries that have run when the fault lands here, in the period's order.
    pub fn ran(self) -> Vec<Scoped> {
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
fn bit_of(entries: &[Scoped], entry: Scoped) -> Option<u32> {
    let at = entries.iter().position(|one| *one == entry)?;
    1_u32.checked_shl(u32::try_from(at).ok()?)
}

/// Whether the set `ran` is the first so many entries.
fn is_prefix(ran: u32) -> bool {
    ran & ran.wrapping_add(1) == 0
}

/// A place inside the program's doing, where a hand's write lands after a count of its
/// writes: its stage after the fill's three writes, the body, the head and the period last;
/// and after the step's write too, before the copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopedWithin {
    /// The stage, after the kernel filled it and before the step writes it.
    StageBeforeStep,
    /// The stage, after the step wrote it and before the kernel copies it.
    StageBeforeCopy,
}

impl ScopedWithin {
    /// Both, in order.
    pub const ALL: [ScopedWithin; 2] =
        [ScopedWithin::StageBeforeStep, ScopedWithin::StageBeforeCopy];

    /// The entry it is inside: the program's doing.
    pub const fn entry(self) -> ProgramEntry {
        ProgramEntry::Doing
    }

    /// After how many of the doing's writes it is.
    pub const fn after(self) -> usize {
        match self {
            ScopedWithin::StageBeforeStep => 3,
            ScopedWithin::StageBeforeCopy => 4,
        }
    }
}

/// Where a fault of a program's things lands: between entries, or inside the doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopedPlace {
    /// Between entries.
    Between(ScopedBetween),
    /// Inside the program's doing.
    Within(ScopedWithin),
}

impl ScopedPlace {
    /// The phase it is in.
    pub const fn phase(self) -> Phase {
        match self {
            ScopedPlace::Between(between) => between.phase(),
            ScopedPlace::Within(within) => within.entry().phase(),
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
    use sos_types::{Seat, Third};

    #[test]
    fn a_period_with_a_program_has_two_thousand_eight_hundred_and_twenty_nine_places() {
        // The first look's phase: the drain, the kernel's four looks, the OS members' three
        // entries for the program and its ring's four looks, twelve; its edge, and the drain
        // with every set of the other eleven but all. The work's: the two doings, the
        // program's and the send, the send never run: eight. The second look's, the vote's
        // and the record's, eight entries each, every set but all: 255 each. The repair's,
        // each hart's kernel's slice and then the program's, eight in turn: eight.
        let counts: Vec<usize> = Phase::ALL
            .into_iter()
            .map(|phase| entries_of(phase).len())
            .collect();
        assert_eq!(counts, [12, 4, 8, 8, 8, 8]);
        assert_eq!(ScopedBetween::all().len(), 2048 + 8 + 3 * 255 + 8);
        let edges = ScopedBetween::all()
            .into_iter()
            .filter(|place| place.ran().is_empty())
            .count();
        assert_eq!(edges, 6);
    }

    #[test]
    fn no_place_has_an_entry_run_before_the_drain_or_the_send_run() {
        for place in ScopedBetween::all() {
            let ran = place.ran();
            if place.phase() == Phase::FirstLook && !ran.is_empty() {
                assert!(place.has_run(Scoped::Kernel(Entry::Drain)), "{place:?}");
            }
            assert!(!place.has_run(Scoped::Kernel(Entry::Send)), "{place:?}");
        }
        let about = Scoped::Program(ProgramEntry::About(Third::Zero));
        assert_eq!(ScopedBetween::new(Phase::FirstLook, &[about]), None);
        let send = Scoped::Kernel(Entry::Send);
        assert_eq!(ScopedBetween::new(Phase::Work, &[send]), None);
    }

    #[test]
    fn in_repair_a_place_is_the_first_so_many_entries_of_both_scopes() {
        let repair = entries_of(Phase::Repair);
        assert_eq!(
            repair[..2],
            [
                Scoped::Kernel(Entry::Repair(Hart::H0)),
                Scoped::Program(ProgramEntry::Repair(Hart::H0))
            ]
        );
        for count in 0..repair.len() {
            assert!(ScopedBetween::new(Phase::Repair, &repair[..count]).is_some());
        }
        assert_eq!(ScopedBetween::new(Phase::Repair, &repair[1..2]), None);
    }

    #[test]
    fn a_place_is_made_again_from_its_phase_and_what_has_run() {
        for place in ScopedBetween::all() {
            assert_eq!(ScopedBetween::new(place.phase(), &place.ran()), Some(place));
        }
        let look = Scoped::Program(ProgramEntry::FirstLook(Seat::Coordinator));
        let drain = Scoped::Kernel(Entry::Drain);
        let place = ScopedBetween::new(Phase::FirstLook, &[drain, look]).unwrap();
        assert_eq!(place.ran(), [drain, look]);
    }
}
