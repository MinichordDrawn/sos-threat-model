//! The tests of how a program's entry is run for the fault run, `records/briefs/132`, item
//! 1: ended early after a count of its writes, with a hand after a count, with a landing in
//! a user piece once the comparison lets it in, and as told.

use super::*;
use crate::change::ByteChange;
use crate::outcome::Limit;
use crate::Machine;
use core::num::NonZeroU8;
use sos_parts::fixed::{Fixed as KernelFixed, Kind, Owner};
use sos_parts::map::Name as KernelName;
use sos_parts::program::value::state_of;
use sos_parts::program::{Counter, Fixed, Name, Piece, HEAD_LEN, VALUE_LEN, WITH_A_COUNTER};
use sos_period::program::{Call, ProgramEntry, Scoped};
use sos_types::program::{About, Finding, First, Label, Round, Second, Verdict};
use sos_types::{Hart, Seat, Third, Tick, HARTS, PATTERN};

/// A machine with the counter, run clean for a first period, in which a space typed
/// chooses the counter from the menu (`records/briefs/138`), and then for `periods` more,
/// in each of which the program records: its round is `periods`, the kernel's one more.
/// Then moved on to the next period and run whole up to the program's entry `entry`, which
/// has not run.
fn before(periods: u64, entry: ProgramEntry) -> Machine {
    let mut machine = Machine::boot_system(WITH_A_COUNTER).unwrap();
    machine.type_in(b" ");
    for _ in 0..=periods {
        machine.clean_scopes().unwrap();
    }
    machine.tick().unwrap();
    for scoped in with_a_program() {
        match scoped {
            Scoped::Program(one) if one == entry => break,
            Scoped::Program(one) => {
                machine.run_program(one, StepEnds::Calls(Call::InFirstHalf));
            }
            Scoped::Kernel(one) => {
                machine.run(one, Limit::Whole);
            }
        }
    }
    machine
}

/// Every program entry of a period, in its order.
fn program_entries() -> Vec<ProgramEntry> {
    with_a_program()
        .filter_map(|scoped| match scoped {
            Scoped::Program(entry) => Some(entry),
            Scoped::Kernel(_) => None,
        })
        .collect()
}

/// How an entry is run whole, with `limit`.
fn limited(limit: Limit) -> ProgramHow {
    ProgramHow {
        limit,
        ..ProgramHow::WHOLE
    }
}

#[test]
fn a_program_entry_ended_early_has_made_the_first_so_many_of_its_writes_and_no_more() {
    let mut met = 0;
    for entry in program_entries() {
        let start = before(2, entry);
        let whole = start.clone().run_program_how(entry, ProgramHow::WHOLE);
        assert_eq!(whole.ended, crate::Ended::Whole, "{entry:?}");
        assert_eq!(whole.limit, Limit::Whole);
        for count in 0..whole.writes.len() {
            let mut machine = start.clone();
            let cut = machine.run_program_how(entry, limited(Limit::Writes(count)));
            assert_eq!(cut.ended, crate::Ended::AtLimit, "{entry:?} {count}");
            assert_eq!(cut.limit, Limit::Writes(count));
            assert_eq!(cut.writes, whole.writes[..count], "{entry:?} {count}");
            let mut seen = Vec::new();
            for write in &whole.writes[count..] {
                if seen.contains(&write.name) {
                    continue;
                }
                seen.push(write.name);
                assert_eq!(
                    machine.read_program(write.name).unwrap(),
                    write.before.as_slice(),
                    "{entry:?} {count} {:?}",
                    write.name
                );
            }
            met += 1;
        }
        let exact = start
            .clone()
            .run_program_how(entry, limited(Limit::Writes(whole.writes.len())));
        assert_eq!(exact.ended, crate::Ended::Whole, "{entry:?}");
    }
    // Three OS members' four answers, four first looks' four, the doing's seven (the body,
    // the head and the stage's period; the step's body; the copy's bytes, rows that changed
    // and label), four second looks' four, four votes' four, four records' one, and no
    // repair write.
    assert_eq!(met, 3 * 4 + 4 * 4 + 7 + 4 * 4 + 4 * 4 + 4);
}

#[test]
fn a_hand_after_the_fill_changes_the_keys_the_step_reads_and_after_the_step_what_is_copied() {
    let keys = sos_parts::program::head_of(&sos_parts::input::Input::of(b"ab").unwrap());
    let mut machine = before(2, ProgramEntry::Doing);
    let hand = ProgramHand::new(3, Name::Head, keys.to_vec()).unwrap();
    let how = ProgramHow {
        hand: Some(hand),
        ..ProgramHow::WHOLE
    };
    let outcome = machine.run_program_how(ProgramEntry::Doing, how);
    assert_eq!(
        outcome.hand,
        ProgramHanded::Landed {
            before: sos_parts::program::head_of(&sos_parts::input::Input::NONE).to_vec(),
            after: keys.to_vec(),
        }
    );
    let slot = Round::new(3).slot();
    let value: [u8; VALUE_LEN] = machine
        .read_program(Name::Bytes(slot))
        .unwrap()
        .try_into()
        .unwrap();
    assert_eq!(Counter::read(&state_of(&value)), Counter::new(3, 2));

    let mut machine = before(2, ProgramEntry::Doing);
    let changed = Counter::new(40, 41).value().encode();
    let hand = ProgramHand::new(4, Name::Body, changed.to_vec()).unwrap();
    let how = ProgramHow {
        hand: Some(hand),
        ..ProgramHow::WHOLE
    };
    let outcome = machine.run_program_how(ProgramEntry::Doing, how);
    assert!(outcome.hand.is_landed());
    assert_eq!(
        machine.read_program(Name::Bytes(slot)).unwrap(),
        changed.as_slice()
    );
    assert_eq!(
        ProgramHand::new(0, Name::Head, vec![0; HEAD_LEN + 1]).map(|_| ()),
        Err(crate::Fault::Program(
            sos_period::program::ProgramFault::WrongLength {
                name: Name::Head,
                length: HEAD_LEN + 1
            }
        ))
    );
}

/// Byte 3 of `fixed` of the program, bit 6 turned.
fn program_byte(fixed: Fixed) -> ProgramByte {
    ProgramByte::new(Name::Fixed(fixed), 3, NonZeroU8::new(0x40).unwrap()).unwrap()
}

/// Byte 3 of `member`'s code, of the kernel's scope, bit 6 turned.
fn member_byte(member: Third) -> ByteChange {
    let fixed = KernelFixed::of(Owner::Observer(Seat::Member(member)), Kind::Code).unwrap();
    ByteChange::new(KernelName::Fixed(fixed), 3, NonZeroU8::new(0x40).unwrap()).unwrap()
}

#[test]
fn a_landing_is_made_only_of_the_code_or_page_table_its_piece_runs_on() {
    let step = Piece::Step.fixed().next().unwrap();
    let coordinator = Piece::Observer(Seat::Coordinator).fixed().next().unwrap();
    let own = LandingChange::Program(program_byte(step));
    let other = LandingChange::Program(program_byte(coordinator));
    assert!(ProgramLanding::new(ProgramPiece::Step, own).is_some());
    assert!(ProgramLanding::new(ProgramPiece::Step, other).is_none());
    let seat = Seat::Coordinator;
    assert!(ProgramLanding::new(ProgramPiece::FirstLook(seat), other).is_some());
    assert!(ProgramLanding::new(ProgramPiece::SecondLook(seat), own).is_none());
    let member = LandingChange::Kernel(member_byte(Third::One));
    assert!(ProgramLanding::new(ProgramPiece::About(Third::One), member).is_some());
    assert!(ProgramLanding::new(ProgramPiece::About(Third::Two), member).is_none());
    assert!(ProgramLanding::new(ProgramPiece::About(Third::One), own).is_none());
    assert!(ProgramLanding::new(ProgramPiece::CheckAndFill, own).is_none());
    assert!(ProgramLanding::new(ProgramPiece::Vote(Hart::H1), member).is_none());
}

#[test]
fn a_landing_lands_once_its_piece_is_let_in_and_the_entry_by_the_rules_is_as_without_it() {
    let mut cases: Vec<(ProgramEntry, ProgramLanding)> = Vec::new();
    for seat in Seat::ALL {
        let fixed = Piece::Observer(seat).fixed().nth(1).unwrap();
        let change = LandingChange::Program(program_byte(fixed));
        for (entry, piece) in [
            (ProgramEntry::FirstLook(seat), ProgramPiece::FirstLook(seat)),
            (
                ProgramEntry::SecondLook(seat),
                ProgramPiece::SecondLook(seat),
            ),
        ] {
            cases.push((entry, ProgramLanding::new(piece, change).unwrap()));
        }
    }
    let step = LandingChange::Program(program_byte(Piece::Step.fixed().next().unwrap()));
    cases.push((
        ProgramEntry::Doing,
        ProgramLanding::new(ProgramPiece::Step, step).unwrap(),
    ));
    for member in Third::ALL {
        let change = LandingChange::Kernel(member_byte(member));
        let landing = ProgramLanding::new(ProgramPiece::About(member), change).unwrap();
        cases.push((ProgramEntry::About(member), landing));
    }
    for (entry, landing) in cases {
        let start = before(2, entry);
        let plain = start.clone().run_program_how(entry, ProgramHow::WHOLE);
        let mut machine = start.clone();
        let how = ProgramHow {
            landing: Some(landing),
            ..ProgramHow::WHOLE
        };
        let outcome = machine.run_program_how(entry, how);
        assert!(outcome.landed.is_landed(), "{entry:?}");
        assert_eq!(outcome.writes, plain.writes, "{entry:?}");
        assert_eq!(outcome.not_entered, None, "{entry:?}");
        match landing.change() {
            LandingChange::Program(byte) => {
                let was = start.read_program(byte.name()).unwrap();
                assert_eq!(
                    machine.read_program(byte.name()).unwrap(),
                    byte.applied(was).as_slice(),
                    "{entry:?}"
                );
            }
            LandingChange::Kernel(byte) => {
                let was = start.read(byte.name()).unwrap();
                assert_eq!(
                    machine.read(byte.name()).unwrap(),
                    byte.applied(was).as_slice(),
                    "{entry:?}"
                );
            }
        }
    }
    // A piece the entry never reaches: nothing lands.
    let landing = ProgramLanding::new(ProgramPiece::Step, step).unwrap();
    let mut machine = before(2, ProgramEntry::Vote(Hart::H0));
    let how = ProgramHow {
        landing: Some(landing),
        ..ProgramHow::WHOLE
    };
    let outcome = machine.run_program_how(ProgramEntry::Vote(Hart::H0), how);
    assert_eq!(outcome.landed, ProgramHanded::NotLanded);
}

#[test]
fn a_look_about_the_program_as_told_gives_each_hart_what_it_is_told_and_no_more() {
    let round = Round::new(2);
    let answers = [
        Some(Verdict::Clear { round }),
        None,
        Some(Verdict::Found(Finding::RoundsDiffer)),
        Some(Verdict::Clear {
            round: Round::new(3),
        }),
    ];
    let now = Tick::new(4);
    let entries = [
        ProgramEntry::About(Third::Zero),
        ProgramEntry::FirstLook(Seat::Coordinator),
        ProgramEntry::SecondLook(Seat::Member(Third::One)),
    ];
    for entry in entries {
        let mut machine = before(2, entry);
        let how = ProgramHow {
            told: ProgramTold::Answers { entry, answers },
            ..ProgramHow::WHOLE
        };
        let outcome = machine.run_program_how(entry, how);
        assert_eq!(outcome.writes.len(), 3, "{entry:?}");
        for (hart, told) in Hart::ALL.into_iter().zip(answers) {
            let name = match entry {
                ProgramEntry::About(by) => Name::About { by, copy: hart },
                ProgramEntry::FirstLook(by) => Name::First { by, copy: hart },
                _ => Name::Second {
                    by: Seat::Member(Third::One),
                    copy: hart,
                },
            };
            let held = machine.read_program(name).unwrap().to_vec();
            let want = told.map(|verdict| match entry {
                ProgramEntry::About(_) => About::new(now, verdict).encode().to_vec(),
                ProgramEntry::FirstLook(_) => First::new(now, verdict).encode().to_vec(),
                _ => Second::new(now, verdict).encode().to_vec(),
            });
            match want {
                Some(want) => assert_eq!(held, want, "{entry:?} {hart:?}"),
                None => assert!(
                    outcome.writes.iter().all(|write| write.name != name),
                    "{entry:?} {hart:?}"
                ),
            }
        }
    }
}

/// `records/briefs/132`, decided 3, claim 1: a piece that asks for a kernel's write, a copy
/// or the way in is refused, and the store counts each, so a piece that goes on past the
/// refusal is still seen to have reached out.
#[test]
fn a_piece_asking_for_the_kernel_s_way_in_is_refused_and_the_store_counts_it() {
    let kernel = crate::boot::memory().unwrap();
    let mut program = super::memory::Program::boot(&sos_parts::program::COUNTER).unwrap();
    let mut kept = store::Kept::new(Limit::Whole, None, ProgramTold::Nothing, Tick::new(1));
    let mut both = store::Both::new(&kernel, &mut program, &mut kept);
    for _ in 0..2 {
        assert_eq!(
            sos_period::Store::way_in(&mut both, &mut [0; sos_parts::input::TYPED]),
            Err(crate::writes::Stop::Fault(crate::Fault::OutOfScope))
        );
    }
    let (_, made, _, reached) = kept.finish();
    assert!(made.is_empty());
    assert_eq!(reached, 2);
}

#[test]
fn a_step_told_leaves_the_pattern_or_its_result_turned_and_the_copy_copies_it() {
    let slot = Round::new(3).slot();
    let mut machine = before(2, ProgramEntry::Doing);
    let how = ProgramHow {
        told: ProgramTold::Body(Body::Pattern),
        ..ProgramHow::WHOLE
    };
    let outcome = machine.run_program_how(ProgramEntry::Doing, how);
    // The fill's three and the copy's three: the step told writes nothing.
    assert_eq!(outcome.writes.len(), 6);
    assert_eq!(
        machine.read_program(Name::Bytes(slot)).unwrap(),
        [PATTERN; VALUE_LEN].as_slice()
    );
    let mut machine = before(2, ProgramEntry::Doing);
    let how = ProgramHow {
        told: ProgramTold::Body(Body::Turned),
        ..ProgramHow::WHOLE
    };
    machine.run_program_how(ProgramEntry::Doing, how);
    let mut want = Counter::new(3, 0).value().encode();
    want[0] = !want[0];
    assert_eq!(
        machine.read_program(Name::Bytes(slot)).unwrap(),
        want.as_slice()
    );
    let label = Label::decode(
        &machine
            .read_program(Name::Label(slot))
            .unwrap()
            .try_into()
            .unwrap(),
    );
    assert!(label.unwrap().names(Round::new(3)));
    assert_eq!(HARTS, 4);
}
