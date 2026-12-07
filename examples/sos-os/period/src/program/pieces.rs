//! The tests of what a program's pieces do, over a store of the tests' own, as the kernel's
//! scope's pieces are tested in the crate: each a check of a piece put to a case only it can
//! settle, so a slip of the hand in that check is seen (`records/briefs/136`, item 1).

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

extern crate std;

use super::both::{Both, Stop};
use super::{run_program_piece, Call, Filled, ProgramDid, ProgramEntry, ProgramPiece};
use crate::plain::now;
use crate::End;
use sos_parts::input::Input;
use sos_parts::kernel_part::KernelPart;
use sos_parts::map::Name as KernelName;
use sos_parts::program::{Fixed, Name, Writer, COUNTER, STEP_HART};
use sos_parts::screen::lower::Changed;
use sos_parts::tables::{Row, KERNEL_PART};
use sos_types::program::{Finding, Label, Round, Verdict};
use sos_types::{Hart, Instance, Part, Seat, Side, Third, Tick, LABEL_LEN};
use std::vec;

/// How many clean periods run before the tests' piece: the counter is chosen in the first
/// and shown from round 1, so it steps from the second.
const CLEAN: u64 = 3;

/// The period the tests run their piece in, after the clean periods: the program holds
/// round 2, its stage was filled in period 3.
const PERIOD: u64 = CLEAN + 1;

/// The program's round held after the clean periods.
const HELD: Round = Round::new(2);

/// `both`, with the step's hart's own side's slot of the kernel's value for the kernel's
/// round held saying the menu is shown: a value of the same counter, nothing typed, from
/// boot. The other side's says the counter is shown (`records/briefs/138`, decided 4: a
/// side's slot changed, where the two sides must differ).
fn hidden_on_the_step_s_side(both: Both) -> Both {
    hidden_on(STEP_HART.side(), both)
}

/// `both`, with `side`'s slot of the kernel's value for the kernel's round held saying the
/// menu is shown: a value of the same counter, nothing typed, from boot.
fn hidden_on(side: Side, mut both: Both) -> Both {
    let held = sos_types::Round::new(CLEAN);
    let menu = (0..CLEAN).fold(KernelPart::START, |value, _| {
        value.next(&Input::NONE).unwrap()
    });
    let at = KernelName::Bytes {
        row: Row::of(KERNEL_PART).unwrap(),
        instance: Instance::Side(side),
        slot: held.slot(),
    };
    both.kernel.put(at, &menu.encode());
    both
}

/// What each hart says in its vote for the program in the tests' period, run hart by hart
/// on `both`, brought to the period's first vote for the program: H0 to H3, `true` for yes.
fn votes(mut both: Both) -> [bool; 4] {
    use sos_types::program::{Say, Vote};
    Hart::ALL.map(|hart| {
        let (_, stop) = both.program_entry(now(PERIOD), &COUNTER, ProgramEntry::Vote(hart));
        assert_eq!(stop, None, "{hart:?}");
        let name = Name::Vote {
            by: hart,
            copy: hart,
        };
        let vote = Vote::decode(&both.get(name).try_into().unwrap()).unwrap();
        assert_eq!(vote.tick(), Tick::new(PERIOD), "{hart:?}");
        matches!(vote.say(), Say::Yes { .. })
    })
}

/// `records/briefs/142-handback.md`, break 10: a hart reads what is shown in its own side's
/// slot of the kernel's value at its vote for the program. With the step run and every look
/// clear, where one side's slot says the menu is shown and the other's the counter, the two
/// harts of the side that reads the menu vote no and the other two yes; read of one side's
/// slot by every hart, the four would vote alike.
#[test]
fn a_hart_votes_for_the_program_by_its_own_side_s_slot_where_the_two_sides_differ() {
    let before = Both::before(CLEAN, &COUNTER, ProgramEntry::Vote(Hart::H0));
    assert_eq!(votes(before.refusing_after(None)), [true; 4]);
    for hidden in Side::ALL {
        let said = votes(hidden_on(hidden, before.refusing_after(None)));
        let want = Hart::ALL.map(|hart| hart.side() != hidden);
        assert_eq!(said, want, "the menu on side {hidden:?}");
    }
}

/// `records/briefs/142-handback.md`, break 11: a program not shown gets no yes. With the step
/// run and every look clear, where both sides' slots say the menu is shown, every hart votes
/// no; taken as shown whatever the slot says, every hart would vote yes.
#[test]
fn a_program_not_shown_on_either_side_gets_no_yes_though_every_look_is_clear() {
    let before = Both::before(CLEAN, &COUNTER, ProgramEntry::Vote(Hart::H0));
    let hidden = Side::ALL
        .into_iter()
        .fold(before, |both, side| hidden_on(side, both));
    assert_eq!(votes(hidden), [false; 4]);
}

/// The stage's period, as the store holds it.
fn stage_period(both: &Both) -> Tick {
    Tick::decode(&both.get(Name::StagePeriod).try_into().unwrap())
}

#[test]
fn the_copy_takes_no_stage_filled_in_an_earlier_period() {
    // Before period 4's fill, the stage is period 3's: the step's call now finds a stage of
    // an earlier period, and the copy copies nothing.
    let mut both = Both::before(CLEAN, &COUNTER, ProgramEntry::Doing);
    assert_eq!(stage_period(&both), Tick::new(CLEAN));
    let copy = ProgramPiece::Copy(Call::InFirstHalf);
    let ran = run_program_piece(&mut both, now(PERIOD), &COUNTER, copy);
    assert_eq!(ran.did, ProgramDid::Copied(false));
    assert_eq!(ran.end, End::Ends);
    assert!(both.writes().is_empty());
}

/// `records/briefs/138`, decided 5: with nothing typed the menu stays shown, so the counter
/// is not. Its observers look in every period and find nothing; its step is not started;
/// its second look finds no result, no hart votes yes, and its round stays.
#[test]
fn a_program_not_shown_has_no_step_its_looks_are_clear_no_hart_votes_yes_and_its_round_stays() {
    use sos_types::program::{First, Say, Second, Vote};
    let mut both = Both::boot(&COUNTER);
    for period in 1..=3 {
        both.period_where(period, &COUNTER, |_| true);
        for hart in Hart::ALL {
            let round = Round::decode(&both.get(Name::Round(hart)).try_into().unwrap());
            assert_eq!(round, Round::ZERO, "{period} {hart:?}");
            for by in Seat::ALL {
                let first =
                    First::decode(&both.get(Name::First { by, copy: hart }).try_into().unwrap())
                        .unwrap();
                assert_eq!(
                    (first.tick(), first.verdict()),
                    (Tick::new(period), Verdict::Clear { round: Round::ZERO }),
                    "{period} {hart:?} {by:?}"
                );
                let second = Second::decode(
                    &both
                        .get(Name::Second { by, copy: hart })
                        .try_into()
                        .unwrap(),
                )
                .unwrap();
                assert_eq!(second.tick(), Tick::new(period));
                assert!(
                    matches!(second.verdict(), Verdict::Found(_)),
                    "no result: {:?}",
                    second.verdict()
                );
            }
            for by in Hart::ALL {
                let vote =
                    Vote::decode(&both.get(Name::Vote { by, copy: hart }).try_into().unwrap())
                        .unwrap();
                assert_eq!((vote.tick(), vote.say()), (Tick::new(period), Say::No));
            }
        }
        assert_eq!(stage_period(&both), Tick::BOOT, "never filled");
    }
}

#[test]
fn the_step_is_not_started_where_its_hart_s_side_reads_the_program_not_shown() {
    let mut both = hidden_on_the_step_s_side(Both::before(CLEAN, &COUNTER, ProgramEntry::Doing));
    let (did, stop) = both.program_entry(now(PERIOD), &COUNTER, ProgramEntry::Doing);
    assert_eq!(stop, None);
    let not_shown = Filled {
        kernel_permit: true,
        shown: false,
        permit: false,
        filled: false,
    };
    assert_eq!(did, vec![ProgramDid::Filled(not_shown)]);
    assert!(both.writes().is_empty());
    // The counter, shown on both sides, from the same place: filled, stepped and copied.
    let mut both = Both::before(CLEAN, &COUNTER, ProgramEntry::Doing);
    let (did, stop) = both.program_entry(now(PERIOD), &COUNTER, ProgramEntry::Doing);
    assert_eq!(stop, None);
    let shown = Filled {
        kernel_permit: true,
        shown: true,
        permit: true,
        filled: true,
    };
    assert_eq!(
        did,
        vec![
            ProgramDid::Filled(shown),
            ProgramDid::Stepped {
                labelled: true,
                wrote: true
            },
            ProgramDid::Copied(true)
        ]
    );
}

#[test]
fn an_os_member_s_answer_about_the_program_names_its_own_hart_s_round_and_not_h0_s() {
    for member in Third::ALL {
        let first = ProgramEntry::About(Third::Zero);
        let mut both = Both::before(CLEAN, &COUNTER, first);
        // H0 holds another round than the member's hart, which holds the round held.
        both.put(Name::Round(Hart::H0), &Round::new(9).encode());
        assert_eq!(
            both.get(Name::Round(Seat::Member(member).hart())),
            HELD.encode()
        );
        let (did, stop) = both.program_entry(now(PERIOD), &COUNTER, ProgramEntry::About(member));
        assert_eq!(stop, None);
        let clear = Verdict::Clear { round: HELD };
        assert_eq!(did, vec![ProgramDid::Look(Some(clear))], "{member:?}");
    }
}

#[test]
fn an_os_member_finds_a_reference_that_differs_from_that_of_the_member_it_checks() {
    // Every piece's code and page table equals this member's reference, and its reference
    // differs from the checked member's alone: only that comparison can find it.
    for member in Third::ALL {
        for fixed in Fixed::all() {
            let mut both = Both::before(CLEAN, &COUNTER, ProgramEntry::About(Third::Zero));
            let theirs = Name::Reference {
                member: member.checks(),
                of: fixed,
            };
            let mut bytes = both.get(theirs).to_vec();
            bytes[1] ^= 0x40;
            both.put(theirs, &bytes);
            let (did, stop) =
                both.program_entry(now(PERIOD), &COUNTER, ProgramEntry::About(member));
            assert_eq!(stop, None);
            let found = Verdict::Found(Finding::ReferenceDiffers(fixed.id()));
            assert_eq!(
                did,
                vec![ProgramDid::Look(Some(found))],
                "{member:?} {fixed:?}"
            );
        }
    }
}

/// `records/briefs/141`, "What to build", 4: an OS member's entry for the program is held to
/// once by the last copy of its answer, H3's. Cut after its first copy, H0's, it is made
/// again whole, every copy of this period; made whole, it is not made again.
#[test]
fn an_os_member_s_entry_cut_after_its_first_copy_is_made_again_whole() {
    use sos_types::program::About;
    for member in Third::ALL {
        let entry = ProgramEntry::About(member);
        let mut cut = Both::before(CLEAN, &COUNTER, entry).refusing_after(Some(1));
        let (_, stop) = cut.program_entry(now(PERIOD), &COUNTER, entry);
        assert_eq!(stop, Some(Stop::Refused), "{member:?}");
        let first = Name::About {
            by: member,
            copy: Hart::H0,
        };
        assert_eq!(cut.writes(), [(Writer::Member(member), first)]);
        let tick = |both: &Both, hart| {
            let name = Name::About {
                by: member,
                copy: hart,
            };
            About::decode(&both.get(name).try_into().unwrap()).map(|about| about.tick())
        };
        assert_eq!(tick(&cut, Hart::H0), Some(Tick::new(PERIOD)));
        let mut again = cut.refusing_after(None);
        let (did, stop) = again.program_entry(now(PERIOD), &COUNTER, entry);
        assert_eq!(stop, None, "{member:?}");
        assert_eq!(did.len(), 1, "{member:?}");
        assert!(matches!(did[0], ProgramDid::Look(Some(_))), "{member:?}");
        assert_eq!(again.writes().len(), 4, "{member:?}");
        for hart in Hart::ALL {
            assert_eq!(tick(&again, hart), Some(Tick::new(PERIOD)), "{member:?}");
        }
        let mut once_more = again.refusing_after(None);
        let (did, _) = once_more.program_entry(now(PERIOD), &COUNTER, entry);
        assert_eq!(did, vec![ProgramDid::Look(None)], "{member:?}");
        assert!(once_more.writes().is_empty(), "{member:?}");
    }
}

#[test]
fn a_copy_cut_after_its_first_write_leaves_no_label_for_the_next_round() {
    let mut both = Both::before(CLEAN, &COUNTER, ProgramEntry::Doing);
    for piece in [ProgramPiece::CheckAndFill, ProgramPiece::Step] {
        let ran = run_program_piece(&mut both, now(PERIOD), &COUNTER, piece);
        assert_eq!(ran.end, End::GoesOn, "{piece:?}");
    }
    let next = HELD.next().unwrap();
    let before: [u8; LABEL_LEN] = both.get(Name::Label(next.slot())).try_into().unwrap();
    assert_eq!(
        Label::decode(&before),
        Some(Label::For {
            round: Round::new(1),
            made: Tick::new(2)
        })
    );
    let copy = ProgramPiece::Copy(Call::InFirstHalf);
    let mut cut = both.refusing_after(Some(1));
    let ran = run_program_piece(&mut cut, now(PERIOD), &COUNTER, copy);
    assert_eq!(ran.end, End::Stopped(Stop::Refused));
    assert_eq!(cut.get(Name::Label(next.slot())), before);
    let by = Writer::Kernel(STEP_HART);
    assert_eq!(cut.writes(), [(by, Name::Bytes(next.slot()))]);
    // Whole, the rows that changed follow the bytes, and the label is its last write, and
    // names the next round, made now (`records/briefs/141`, decided 2 and 3).
    let mut whole = both.refusing_after(None);
    let ran = run_program_piece(&mut whole, now(PERIOD), &COUNTER, copy);
    assert_eq!(ran.did, ProgramDid::Copied(true));
    assert_eq!(
        whole.writes(),
        [
            (by, Name::Bytes(next.slot())),
            (by, Name::Changed(next.slot())),
            (by, Name::Label(next.slot()))
        ]
    );
    let label: [u8; LABEL_LEN] = whole.get(Name::Label(next.slot())).try_into().unwrap();
    assert_eq!(
        Label::decode(&label),
        Some(Label::For {
            round: next,
            made: Tick::new(PERIOD)
        })
    );
}

/// The step run, and the copy brought to its call: what the copy writes as the rows that
/// changed in the slot for the next round, of `both` as it is then, and whether it copied.
fn rows_the_copy_takes_as_changed(both: impl FnOnce(Both) -> Both) -> (ProgramDid, Changed) {
    let mut stepped = Both::before(CLEAN, &COUNTER, ProgramEntry::Doing);
    for piece in [ProgramPiece::CheckAndFill, ProgramPiece::Step] {
        let ran = run_program_piece(&mut stepped, now(PERIOD), &COUNTER, piece);
        assert_eq!(ran.end, End::GoesOn, "{piece:?}");
    }
    let mut both = both(stepped);
    let copy = ProgramPiece::Copy(Call::InFirstHalf);
    let ran = run_program_piece(&mut both, now(PERIOD), &COUNTER, copy);
    let next = HELD.next().unwrap();
    let changed = both.get(Name::Changed(next.slot())).try_into().unwrap();
    (ran.did, Changed::decode(&changed))
}

/// `records/briefs/143-handback.md`, break 10: the rows that changed are the body's rows
/// held to the slot's for the round; where that slot's bytes do not copy out alike, they are
/// not the round's value, and the copy writes every row as changed. Taken as no row changed,
/// a screen that showed other bytes would never have its rows sent again.
#[test]
fn where_the_slot_for_the_round_does_not_copy_out_alike_the_copy_writes_every_row_as_changed() {
    let (did, alike) = rows_the_copy_takes_as_changed(|both| both);
    assert_eq!(did, ProgramDid::Copied(true));
    assert_ne!(alike, Changed::EVERY, "a step changes some rows, not all");
    let (did, unlike) =
        rows_the_copy_takes_as_changed(|both| both.unlike(Name::Bytes(HELD.slot())));
    assert_eq!(did, ProgramDid::Copied(true));
    assert_eq!(unlike, Changed::EVERY);
}

#[test]
fn a_stage_already_of_this_period_is_not_filled_again() {
    let mut both = Both::before(CLEAN, &COUNTER, ProgramEntry::Doing);
    both.put(Name::StagePeriod, &Tick::new(PERIOD).encode());
    let ran = run_program_piece(&mut both, now(PERIOD), &COUNTER, ProgramPiece::CheckAndFill);
    let not_again = Filled {
        kernel_permit: true,
        shown: true,
        permit: true,
        filled: false,
    };
    assert_eq!(ran.did, ProgramDid::Filled(not_again));
    assert_eq!(ran.end, End::Ends);
    assert!(both.writes().is_empty());
}

#[test]
fn a_stage_of_a_period_far_off_is_filled() {
    for far in [PERIOD + 1, PERIOD + (1 << 32), u64::MAX] {
        let mut both = Both::before(CLEAN, &COUNTER, ProgramEntry::Doing);
        both.put(Name::StagePeriod, &Tick::new(far).encode());
        let ran = run_program_piece(&mut both, now(PERIOD), &COUNTER, ProgramPiece::CheckAndFill);
        let filled = Filled {
            kernel_permit: true,
            shown: true,
            permit: true,
            filled: true,
        };
        assert_eq!(ran.did, ProgramDid::Filled(filled), "{far}");
        assert_eq!(ran.end, End::GoesOn, "{far}");
        let by = Writer::Kernel(STEP_HART);
        assert_eq!(
            both.writes(),
            [(by, Name::Body), (by, Name::Head), (by, Name::StagePeriod)],
            "{far}"
        );
        assert_eq!(stage_period(&both), Tick::new(PERIOD), "{far}");
    }
}
