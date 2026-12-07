//! Where a place of the simulator's run is found on the machine, and which places cannot be
//! found closely enough. `records/briefs/79`, decided 4; `simulator.md`, "The faults", where a
//! fault lands; `harts.md`, "One period, on four harts"; `programs.md`, "A period, with a
//! program".
//!
//! The simulator runs a period's entries one after another, and a fault lands between two
//! of them, or inside one. The machine runs each entry in one slice, by `period`'s one
//! function of the slice and the hart, and the entries of a phase in one slice at once,
//! but the repair phase's, which have a slice each; the program's entries in slices of their
//! own after the kernel's of their phase, and in the vote, the record and each repair after
//! the kernel's in the same slice. The program can stop the machine only at a quiet time in
//! a slice ([`crate::quiet`]), when every entry of that slice and of the slices before has
//! run and none after has begun.
//!
//! So the rule: **a place between entries is found when every entry the simulator has run
//! before it lies in a slice before every entry it has not run.** The machine is then
//! stopped in the slice just before the first entry not run, in the fault's period: for the
//! edge before a period's drain, the last slice of the period before, H3's repair. It is
//! one rule, [`stop_before`], asked of a place between the kernel's scope's entries,
//! [`found`], where each of the program's entries runs with the kernel's it follows, and of
//! a place between entries of both scopes, [`found_scoped`] (`records/briefs/135`, decided
//! 9).
//!
//! Of the kernel's scope's places that is every edge of the six; in the first look's phase,
//! the drain run and no look, the drain's being a slice of its own before the first look's
//! (`edge.md`); in the work phase, both doings run and the send not, the send's being a
//! slice of its own after the work's; and in the repair phase the first one, two or three
//! repair slices run. Of both scopes', every edge; in the first look's phase, the drain run
//! and nothing else, and the drain and the kernel's four looks run and none of the
//! program's; in the work's, the kernel's two doings run, and those and the program's; in the
//! second look's, the kernel's four run and none of the program's; and in the repair's, the
//! first one, two or three harts' two entries run. Every other place is left out, by one of
//! two reasons: a place inside an entry, since the machine runs an entry's pieces with no
//! edge between them; and a place among the entries of one slice, some run and some not,
//! since the machine runs them at once.

use sos_clock::{Slice, SLICES};
use sos_period::program::Scoped;
use sos_sim::place::{entries_of, Place, Within};
use sos_sim::scoped::place::{entries_of as scoped_entries_of, ScopedPlace, ScopedWithin};
use sos_sim::Entry;

/// Why a place is left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeftOut {
    /// It is inside an entry, between two of its pieces.
    Inside(Within),
    /// It is inside the program's doing, between two of its pieces.
    InsideProgram(ScopedWithin),
    /// Some of the entries the machine runs at once in one slice have run, and some not.
    Among,
}

/// The slice of a period in which the machine runs `entry`, of either scope, from 0: by
/// `period`'s one function, walked as the clock walks a period's slices. Every entry is run
/// in one.
pub fn scoped_slice_of(entry: Scoped) -> Option<u64> {
    let hart = match entry {
        Scoped::Kernel(entry) => entry.hart(),
        Scoped::Program(entry) => entry.hart(),
    };
    Slice::every()
        .find(|slice| slice.runs(hart).entries().any(|one| one == entry))
        .map(Slice::get)
}

/// The slice of a period in which the machine runs the kernel's scope's `entry`, from 0.
pub fn slice_of(entry: Entry) -> Option<u64> {
    scoped_slice_of(Scoped::Kernel(entry))
}

/// The slice the machine is stopped in for a fault at `place` in period `period`, a place
/// of the kernel's scope's entries, counted as the clock counts slices from the counter's
/// reset; or why the place is left out.
pub fn found(place: Place, period: u64) -> Result<u64, LeftOut> {
    let between = match place {
        Place::Within(within) => return Err(LeftOut::Inside(within)),
        Place::Between(between) => between,
    };
    let (ran, not_run): (Vec<Entry>, Vec<Entry>) = entries_of(between.phase())
        .into_iter()
        .partition(|entry| between.has_run(*entry));
    stop_before(
        ran.into_iter().map(Scoped::Kernel),
        not_run.into_iter().map(Scoped::Kernel),
        period,
    )
}

/// The slice the machine is stopped in for a fault at `place` in period `period`, a place
/// of both scopes' entries, counted as the clock counts slices from the counter's reset; or
/// why the place is left out.
pub fn found_scoped(place: ScopedPlace, period: u64) -> Result<u64, LeftOut> {
    let between = match place {
        ScopedPlace::Within(within) => return Err(LeftOut::InsideProgram(within)),
        ScopedPlace::Between(between) => between,
    };
    let (ran, not_run): (Vec<Scoped>, Vec<Scoped>) = scoped_entries_of(between.phase())
        .into_iter()
        .partition(|entry| between.has_run(*entry));
    stop_before(ran, not_run, period)
}

/// The rule: where every entry of `ran` lies in a slice before every entry of `not_run`,
/// the slice before the first with an entry not run, counted from the counter's reset in
/// period `period`; otherwise the place is among one slice's entries.
fn stop_before(
    ran: impl IntoIterator<Item = Scoped>,
    not_run: impl IntoIterator<Item = Scoped>,
    period: u64,
) -> Result<u64, LeftOut> {
    // The first slice with an entry not run: the place's edge. Every place leaves one.
    let edge = not_run
        .into_iter()
        .filter_map(scoped_slice_of)
        .min()
        .ok_or(LeftOut::Among)?;
    let before_edge = ran
        .into_iter()
        .all(|entry| scoped_slice_of(entry).is_some_and(|slice| slice < edge));
    if !before_edge {
        return Err(LeftOut::Among);
    }
    // The slice before the edge, counted from the counter's reset: in the period before
    // for the edge at a period's start. Period 0 has no slice before it.
    period
        .checked_mul(SLICES)
        .and_then(|start| start.checked_add(edge))
        .and_then(|at| at.checked_sub(1))
        .ok_or(LeftOut::Among)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use sos_period::program::ProgramEntry;
    use sos_sim::place::Between;
    use sos_sim::scoped::place::ScopedBetween;
    use sos_sim::Phase;
    use sos_types::Hart;

    #[test]
    fn each_entry_runs_in_the_slice_programs_md_gives_it() {
        let want = |entry: Entry| match entry {
            Entry::Drain => 0,
            Entry::FirstLook(_) => 1,
            Entry::Doing(_) => 3,
            Entry::Send => 5,
            Entry::SecondLook(_) => 6,
            Entry::Vote(_) => 8,
            Entry::Record(_) => 9,
            Entry::Repair(hart) => 10 + u64::try_from(hart.index()).unwrap(),
        };
        for entry in sos_sim::schedule() {
            assert_eq!(slice_of(entry), Some(want(entry)), "{entry:?}");
        }
        let program = |entry: ProgramEntry| match entry {
            ProgramEntry::About(_) | ProgramEntry::FirstLook(_) => 2,
            ProgramEntry::Doing => 4,
            ProgramEntry::SecondLook(_) => 7,
            ProgramEntry::Vote(_) => 8,
            ProgramEntry::Record(_) => 9,
            ProgramEntry::Repair(hart) => 10 + u64::try_from(hart.index()).unwrap(),
        };
        for entry in sos_period::program::with_a_program() {
            if let Scoped::Program(one) = entry {
                assert_eq!(scoped_slice_of(entry), Some(program(one)), "{entry:?}");
            }
        }
    }

    #[test]
    fn every_edge_is_found_in_the_slice_before_it_the_first_look_s_in_the_period_before() {
        let period = 3;
        let edge = |phase| found(Place::Between(Between::edge(phase)), period);
        assert_eq!(edge(Phase::FirstLook), Ok(2 * SLICES + 13));
        assert_eq!(edge(Phase::Work), Ok(3 * SLICES + 2));
        assert_eq!(edge(Phase::SecondLook), Ok(3 * SLICES + 5));
        assert_eq!(edge(Phase::Vote), Ok(3 * SLICES + 7));
        assert_eq!(edge(Phase::Record), Ok(3 * SLICES + 8));
        assert_eq!(edge(Phase::Repair), Ok(3 * SLICES + 9));
        let scoped = |phase| found_scoped(ScopedPlace::Between(ScopedBetween::edge(phase)), 3);
        for phase in Phase::ALL {
            assert_eq!(scoped(phase), edge(phase), "{phase:?}");
        }
    }

    #[test]
    fn the_drain_run_and_no_look_is_found_in_the_in_slice() {
        let place = Between::new(Phase::FirstLook, &[Entry::Drain]).unwrap();
        assert_eq!(found(Place::Between(place), 3), Ok(3 * SLICES));
    }

    #[test]
    fn both_doings_run_and_the_send_not_is_found_in_the_program_s_work_s_slice() {
        let doings: Vec<Entry> = entries_of(Phase::Work)
            .into_iter()
            .filter(|entry| *entry != Entry::Send)
            .collect();
        assert_eq!(doings.len(), 2);
        let place = Between::new(Phase::Work, &doings).unwrap();
        assert_eq!(found(Place::Between(place), 3), Ok(3 * SLICES + 4));
    }

    #[test]
    fn the_first_one_two_or_three_repair_slices_run_are_found_in_the_last_of_them() {
        let repairs = entries_of(Phase::Repair);
        for run in 1..=3 {
            let place = Between::new(Phase::Repair, &repairs[..run]).unwrap();
            assert_eq!(
                found(Place::Between(place), 1),
                Ok(SLICES + 9 + u64::try_from(run).unwrap()),
                "{run}"
            );
        }
        assert_eq!(repairs[0], Entry::Repair(Hart::H0));
    }

    #[test]
    fn a_place_among_the_entries_of_one_slice_is_left_out() {
        for place in Between::all() {
            let ran = place.ran();
            let doings_alone = ran.len() == 2 && !ran.contains(&Entry::Send);
            let drain_alone = ran == [Entry::Drain];
            let among = !ran.is_empty()
                && place.phase() != Phase::Repair
                && !(place.phase() == Phase::Work && doings_alone)
                && !(place.phase() == Phase::FirstLook && drain_alone);
            if among {
                assert_eq!(
                    found(Place::Between(place), 2),
                    Err(LeftOut::Among),
                    "{place:?}"
                );
            }
        }
    }

    #[test]
    fn a_place_inside_an_entry_is_left_out() {
        for within in Within::all() {
            assert_eq!(
                found(Place::Within(within), 2),
                Err(LeftOut::Inside(within)),
                "{within:?}"
            );
        }
        for within in ScopedWithin::ALL {
            assert_eq!(
                found_scoped(ScopedPlace::Within(within), 2),
                Err(LeftOut::InsideProgram(within)),
                "{within:?}"
            );
        }
    }

    #[test]
    fn eleven_of_the_sixty_nine_places_between_entries_are_found() {
        let found = Between::all()
            .into_iter()
            .filter(|place| found(Place::Between(*place), 1).is_ok())
            .count();
        // The drain in the first look's phase, run before every look, makes its sets of
        // entries one more, and that one, the drain run and no look, is found. The send, run
        // after the doings, takes three sets from the work's phase, none of them found
        // (`records/briefs/120`, item 4).
        assert_eq!((Between::all().len(), found), (69, 11));
    }

    /// `records/briefs/135`, decided 9: of the places between entries of both scopes, those
    /// whose every entry run lies in a slice before every entry not run, written out here by
    /// what has run: each of the six edges; the drain alone, and the drain with the kernel's
    /// four looks; the kernel's two doings, and those with the program's; the kernel's four
    /// second looks; and the first one, two or three harts' repairs of both scopes. Every
    /// other is among one slice's entries.
    #[test]
    fn fourteen_of_the_places_between_entries_of_both_scopes_are_found() {
        let found: Vec<ScopedBetween> = ScopedBetween::all()
            .into_iter()
            .filter(|place| found_scoped(ScopedPlace::Between(*place), 1).is_ok())
            .collect();
        assert_eq!(found.len(), 14);
        let kernel = |entry: &Scoped| matches!(entry, Scoped::Kernel(_));
        for place in &found {
            let ran = place.ran();
            let ok = match place.phase() {
                Phase::FirstLook => {
                    ran.is_empty()
                        || ran == [Scoped::Kernel(Entry::Drain)]
                        || (ran.len() == 5 && ran.iter().all(kernel))
                }
                Phase::Work => {
                    ran.is_empty()
                        || (ran.len() == 2 && ran.iter().all(kernel))
                        || (ran.len() == 3 && !ran.contains(&Scoped::Kernel(Entry::Send)))
                }
                Phase::SecondLook => ran.is_empty() || (ran.len() == 4 && ran.iter().all(kernel)),
                Phase::Vote | Phase::Record => ran.is_empty(),
                Phase::Repair => ran.len() % 2 == 0,
            };
            assert!(ok, "{place:?}");
        }
    }
}
