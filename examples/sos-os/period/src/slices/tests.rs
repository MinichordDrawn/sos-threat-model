//! The tests of the slices and of what each hart runs in each: held to the table of
//! `programs.md`, "A period, with a program", written out here, and to `period`'s schedule
//! with a program, `program::with_a_program`.

extern crate alloc;

use super::*;
use crate::program::{with_a_program, ProgramEntry, Scoped};
use crate::schedule;
use alloc::vec::Vec;
use sos_types::{Phase, Seat, Side, Third};

/// The one row of today's step table.
fn row() -> Row {
    Row::all().next().unwrap()
}

/// The slices of `programs.md`'s table, written out here apart from [`slices`]: in, the
/// first look, the program's first look, the work of the one row, the program's work, out,
/// the second look, the program's second look, the vote, the record, and the four repairs,
/// H0 to H3.
fn the_table() -> [SliceFor; 14] {
    [
        SliceFor::In,
        SliceFor::FirstLook,
        SliceFor::ProgramFirstLook,
        SliceFor::Work(row()),
        SliceFor::ProgramWork,
        SliceFor::Out,
        SliceFor::SecondLook,
        SliceFor::ProgramSecondLook,
        SliceFor::Vote,
        SliceFor::Record,
        SliceFor::Repair(Hart::H0),
        SliceFor::Repair(Hart::H1),
        SliceFor::Repair(Hart::H2),
        SliceFor::Repair(Hart::H3),
    ]
}

/// A kernel's entry, one alone in its slice.
fn kernel(entry: Entry) -> Runs {
    Runs::One(Scoped::Kernel(entry))
}

/// A program's entry, one alone in its slice.
fn program(entry: ProgramEntry) -> Runs {
    Runs::One(Scoped::Program(entry))
}

/// What each hart runs in each slice of `programs.md`'s table, in the order of the harts,
/// written out from the table, from `protocol.md`'s "Who is where" and from the step table:
/// the drain on H0 alone, first; every hart's observer's first look; on H0 the program's
/// coordinator's first look, and on H1, H2 and H3 the OS member's entry for the program in
/// the first half and the program's member's first look in the second; side A's doing on H0
/// and side B's on H2; the program's doing on H2, its step's hart; the send on H0 alone;
/// every observer's second look; the program's four observers' second looks; and in the
/// vote, the record and each hart's own repair, the kernel's scope's entry and then the
/// program's.
fn who(slice: usize) -> [Runs; 4] {
    let a = Doing::new(row(), Side::A);
    let b = Doing::new(row(), Side::B);
    let seats = [
        Seat::Coordinator,
        Seat::Member(Third::Zero),
        Seat::Member(Third::One),
        Seat::Member(Third::Two),
    ];
    let harts = [Hart::H0, Hart::H1, Hart::H2, Hart::H3];
    let halves = |member: Third| {
        Runs::Halves(
            ProgramEntry::About(member),
            ProgramEntry::FirstLook(Seat::Member(member)),
        )
    };
    let repair = |hart: Hart| {
        harts.map(|each| {
            if each == hart {
                Runs::Then(Entry::Repair(hart), ProgramEntry::Repair(hart))
            } else {
                Runs::Nothing
            }
        })
    };
    match slice {
        0 => [
            kernel(Entry::Drain),
            Runs::Nothing,
            Runs::Nothing,
            Runs::Nothing,
        ],
        1 => seats.map(|seat| kernel(Entry::FirstLook(seat))),
        2 => [
            program(ProgramEntry::FirstLook(Seat::Coordinator)),
            halves(Third::Zero),
            halves(Third::One),
            halves(Third::Two),
        ],
        3 => [
            kernel(Entry::Doing(a)),
            Runs::Nothing,
            kernel(Entry::Doing(b)),
            Runs::Nothing,
        ],
        4 => [
            Runs::Nothing,
            Runs::Nothing,
            program(ProgramEntry::Doing),
            Runs::Nothing,
        ],
        5 => [
            kernel(Entry::Send),
            Runs::Nothing,
            Runs::Nothing,
            Runs::Nothing,
        ],
        6 => seats.map(|seat| kernel(Entry::SecondLook(seat))),
        7 => seats.map(|seat| program(ProgramEntry::SecondLook(seat))),
        8 => harts.map(|hart| Runs::Then(Entry::Vote(hart), ProgramEntry::Vote(hart))),
        9 => harts.map(|hart| Runs::Then(Entry::Record(hart), ProgramEntry::Record(hart))),
        _ => repair(harts[slice - 10]),
    }
}

/// Every entry each hart runs, slice by slice and hart by hart, each hart's in the order it
/// runs them in its slice, with the slice's place.
fn walked() -> Vec<(usize, Hart, Scoped)> {
    let mut all = Vec::new();
    for (k, slice) in slices().enumerate() {
        for hart in Hart::ALL {
            all.extend(slice.runs(hart).entries().map(|entry| (k, hart, entry)));
        }
    }
    all
}

/// The phase of a scoped entry.
fn phase(entry: Scoped) -> Phase {
    match entry {
        Scoped::Kernel(entry) => entry.phase(),
        Scoped::Program(entry) => entry.phase(),
    }
}

/// The hart of a scoped entry.
fn hart(entry: Scoped) -> Hart {
    match entry {
        Scoped::Kernel(entry) => entry.hart(),
        Scoped::Program(entry) => entry.hart(),
    }
}

#[test]
fn a_period_has_a_slice_for_in_each_look_each_row_out_the_vote_the_record_each_repair_and_the_program_s_three(
) {
    // In, two looks, a row for each step, out, the vote, the record, a repair for each
    // hart, and the program's first look, work and second look.
    assert_eq!(SLICES, 1 + 2 + STEPS + 1 + 1 + 1 + HARTS + 3);
    assert_eq!(slices().count(), SLICES);
    // Today's tables: one row, four harts, one program.
    assert_eq!(SLICES, 14);
}

#[test]
fn the_slices_are_programs_md_s_table_in_its_order() {
    assert!(
        slices().eq(the_table()),
        "{:?}",
        slices().collect::<Vec<_>>()
    );
}

#[test]
fn each_hart_runs_in_each_slice_what_programs_md_s_table_gives_it() {
    let mut slices_seen = 0;
    for (k, slice) in slices().enumerate() {
        let got = Hart::ALL.map(|hart| slice.runs(hart));
        assert_eq!(got, who(k), "slice {k}: {slice:?}");
        slices_seen += 1;
    }
    assert_eq!(slices_seen, 14);
}

#[test]
fn every_entry_of_a_period_with_a_program_is_run_in_one_slice_by_one_hart_its_own() {
    let walked = walked();
    let mut entries = 0;
    for entry in with_a_program() {
        let found: Vec<_> = walked.iter().filter(|(_, _, one)| *one == entry).collect();
        assert_eq!(found.len(), 1, "{entry:?}: {found:?}");
        assert_eq!(found[0].1, hart(entry), "{entry:?}");
        entries += 1;
    }
    assert_eq!(walked.len(), entries);
    assert_eq!(entries, with_a_program().count());
}

/// Within a phase no entry reads what another of the phase writes, but in repair, where the
/// harts go one after another: so the entries walked are the period's with a program, each
/// phase's as one set, and the repair's in its order. The kernel's alone are its schedule in
/// its order.
#[test]
fn the_entries_run_slice_by_slice_are_the_period_s_with_a_program_and_the_kernel_s_its_schedule() {
    let walked: Vec<Scoped> = walked().into_iter().map(|(_, _, entry)| entry).collect();
    for one in Phase::ALL {
        let mut ran: Vec<Scoped> = walked
            .iter()
            .copied()
            .filter(|e| phase(*e) == one)
            .collect();
        let mut want: Vec<Scoped> = with_a_program().filter(|e| phase(*e) == one).collect();
        if one != Phase::Repair {
            let key = |entry: &Scoped| alloc::format!("{entry:?}");
            ran.sort_by_key(key);
            want.sort_by_key(key);
        }
        assert_eq!(ran, want, "{one:?}");
    }
    let kernel = walked.iter().filter_map(|entry| match entry {
        Scoped::Kernel(entry) => Some(*entry),
        Scoped::Program(_) => None,
    });
    assert!(kernel.eq(schedule()));
}

#[test]
fn the_program_s_slices_each_come_after_the_kernel_s_of_their_phase() {
    let table = the_table();
    let at = |one: SliceFor| table.iter().position(|slice| *slice == one).unwrap();
    assert_eq!(at(SliceFor::ProgramFirstLook), at(SliceFor::FirstLook) + 1);
    assert_eq!(at(SliceFor::ProgramWork), at(SliceFor::Work(row())) + 1);
    assert_eq!(
        at(SliceFor::ProgramSecondLook),
        at(SliceFor::SecondLook) + 1
    );
    assert_eq!(at(SliceFor::Out), at(SliceFor::ProgramWork) + 1);
    assert_eq!(at(SliceFor::Vote), at(SliceFor::ProgramSecondLook) + 1);
}

#[test]
fn in_the_vote_the_record_and_a_repair_the_kernel_s_entry_comes_first_and_the_program_s_after_it() {
    for slice in slices() {
        for hart in Hart::ALL {
            let entries: Vec<Scoped> = slice.runs(hart).entries().collect();
            if let [first, second] = entries[..] {
                match slice {
                    SliceFor::ProgramFirstLook => {
                        assert!(matches!(
                            (first, second),
                            (
                                Scoped::Program(ProgramEntry::About(_)),
                                Scoped::Program(ProgramEntry::FirstLook(_))
                            )
                        ));
                    }
                    _ => {
                        assert!(matches!(first, Scoped::Kernel(_)), "{slice:?} {hart:?}");
                        assert!(matches!(second, Scoped::Program(_)), "{slice:?} {hart:?}");
                        assert_eq!(phase(first), phase(second), "{slice:?} {hart:?}");
                    }
                }
            }
            assert!(entries.len() <= 2, "{slice:?} {hart:?}");
        }
    }
}

#[test]
fn the_send_is_run_in_one_slice_after_the_work_and_before_the_second_look_by_h0_alone() {
    let mut sends = Vec::new();
    for (k, slice) in slices().enumerate() {
        for hart in Hart::ALL {
            if slice.runs(hart) == kernel(Entry::Send) {
                sends.push((k, hart, slice));
            }
        }
    }
    assert_eq!(sends, [(3 + STEPS + 1, Hart::H0, SliceFor::Out)]);
    assert_eq!(OUT, Hart::H0);
    assert_eq!(slices().nth(STEPS + 5), Some(SliceFor::SecondLook));
    assert_eq!(slices().last(), Some(SliceFor::Repair(Hart::H3)));
}

#[test]
fn the_drain_is_run_in_the_first_slice_of_every_period_before_the_first_look_by_h0_alone() {
    let mut drains = Vec::new();
    for (k, slice) in slices().enumerate() {
        for hart in Hart::ALL {
            if slice.runs(hart) == kernel(Entry::Drain) {
                drains.push((k, hart, slice));
            }
        }
    }
    assert_eq!(drains, [(0, Hart::H0, SliceFor::In)]);
    assert_eq!(IN, Hart::H0);
    assert_eq!(slices().nth(1), Some(SliceFor::FirstLook));
    for hart in [Hart::H1, Hart::H2, Hart::H3] {
        assert_eq!(SliceFor::In.runs(hart), Runs::Nothing, "{hart:?}");
    }
}

#[test]
fn in_a_repair_slice_only_its_own_hart_runs_anything() {
    for hart in Hart::ALL {
        for other in Hart::ALL {
            let runs = SliceFor::Repair(hart).runs(other);
            if other == hart {
                assert_eq!(
                    runs,
                    Runs::Then(Entry::Repair(hart), ProgramEntry::Repair(hart))
                );
            } else {
                assert_eq!(runs, Runs::Nothing, "{hart:?} {other:?}");
            }
        }
    }
}

#[test]
fn the_entries_of_what_a_hart_runs_are_one_two_or_none_in_their_order() {
    let k = Entry::Vote(Hart::H1);
    let p = ProgramEntry::Vote(Hart::H1);
    assert!(Runs::Nothing.entries().eq([]));
    assert!(kernel(k).entries().eq([Scoped::Kernel(k)]));
    assert!(Runs::Then(k, p)
        .entries()
        .eq([Scoped::Kernel(k), Scoped::Program(p)]));
    let (a, f) = (
        ProgramEntry::About(Third::One),
        ProgramEntry::FirstLook(Seat::Member(Third::One)),
    );
    assert!(Runs::Halves(a, f)
        .entries()
        .eq([Scoped::Program(a), Scoped::Program(f)]));
}
