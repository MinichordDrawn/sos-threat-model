use super::*;
use crate::change::{ByteChange, Change};
use crate::judge::{judge, Judged};
use crate::note::{Drains, Run};
use crate::one::{Clean, OneFault, What};
use crate::place::{Between, Place};
use crate::trial::{run_typed, typing};
use crate::Typed;
use sos_types::Tick;

/// A stored fault that sets byte 0 of H1's round number to the value it has: a clean run.
fn clean(clean: Clean) -> OneFault {
    OneFault {
        clean,
        what: What::Stored {
            change: Change::Byte(ByteChange::none(Name::Round(Hart::H1), 0)),
            at: Place::Between(Between::all()[0]),
        },
    }
}

/// What each period's drain takes, worked out here apart from the code: the oldest sixteen
/// at most of what is typed and not yet drained, in every period.
fn drained_by_hand(typed: &Typed, periods: u64) -> Vec<Vec<u8>> {
    let mut held: Vec<u8> = Vec::new();
    (1..=periods)
        .map(|period| {
            held.extend_from_slice(typed.in_period(Tick::new(period)));
            let take = held.len().min(16);
            held.drain(..take).collect()
        })
        .collect()
}

/// The bytes of the state after `inputs`, one round each, worked out here apart from the
/// code: the counter and its complement, the count of every byte, the last thirty-two with
/// zeros before, whether the end was chosen, and what is shown. The machine's menu has two
/// choices, the counter at 0 and `exit` at 1; at boot it is shown, its mark on the counter.
/// On the menu `w` and `s` move the mark, a choosing key on the counter shows it and on
/// `exit` sets the end, and 04 sets the end; on the counter 04 shows the menu marked on it.
/// A key that changes what is shown leaves the rest of its period's keys alone
/// (`records/briefs/138`, decided 2).
fn state_by_hand(inputs: &[Vec<u8>]) -> Vec<u8> {
    let all: Vec<u8> = inputs.concat();
    let rounds = u64::try_from(inputs.len()).unwrap();
    let mut last = vec![0; 32];
    last.extend_from_slice(&all);
    let last = last[last.len() - 32..].to_vec();
    // What is shown: 1 for the menu and 2 for the counter, and the mark's place.
    let (mut kind, mut place, mut end) = (1_u8, 0_u8, false);
    for input in inputs {
        for key in input {
            match (kind, *key) {
                (1, b'w') => place = 0,
                (1, b's') => place = 1,
                (1, b' ' | b'\n' | b'\r') if place == 0 => {
                    kind = 2;
                    break;
                }
                (1, b' ' | b'\n' | b'\r' | 0x04) => end = true,
                (2, 0x04) => {
                    kind = 1;
                    break;
                }
                _ => {}
            }
        }
    }
    let mut form = rounds.to_le_bytes().to_vec();
    form.extend_from_slice(&(!rounds).to_le_bytes());
    form.extend_from_slice(&u64::try_from(all.len()).unwrap().to_le_bytes());
    form.extend_from_slice(&last);
    form.extend_from_slice(&u64::from(end).to_le_bytes());
    form.extend_from_slice(&[kind, place, 0, 0, 0, 0, 0, 0]);
    form
}

/// The run of `fault` typed by `typed`.
fn typed_run(fault: &OneFault, typed: &Typed) -> Run {
    run_typed(fault, typed).unwrap()
}

#[test]
fn with_no_fault_a_period_s_input_for_the_judge_is_what_the_device_answered_that_period_s_drain() {
    for seed in [0, 105, 20_261_205] {
        let typed = typing(seed, 3, Clean::ALL[2]);
        let run = typed_run(&clean(Clean::ALL[2]), &typed);
        let periods = u64::try_from(run.periods.len()).unwrap();
        let mut met = 0;
        for (note, took) in run.periods.iter().zip(drained_by_hand(&typed, periods)) {
            let Some(Drains::Ran { drained, .. }) = note.drains.first() else {
                unreachable!("every period drains")
            };
            assert_eq!(
                drained.answered,
                Some(took.len()),
                "{seed} {:?}",
                note.period
            );
            assert_eq!(input(note), Input::of(&took), "{seed} {:?}", note.period);
            met += usize::from(!took.is_empty());
        }
        assert!(met > 0, "{seed}");
    }
}

#[test]
fn in_a_typed_run_each_round_s_state_is_the_one_before_taken_on_by_its_period_s_input() {
    for seed in [0, 105, 20_261_205] {
        let typed = typing(seed, 5, Clean::ALL[1]);
        let fault = clean(Clean::ALL[1]);
        let run = typed_run(&fault, &typed);
        let periods = u64::try_from(run.periods.len()).unwrap();
        let took = drained_by_hand(&typed, periods);
        let states = States::of_run(&run.periods);
        for (at, note) in run.periods.iter().enumerate() {
            // With no fault every period records its round, from round 1 in period 1, but
            // the last, which the end ends at its send.
            let Some(round) = recorded(note) else {
                assert_eq!(at + 1, run.periods.len(), "{seed}");
                assert_eq!(note.ran.last(), Some(&crate::Entry::Send), "{seed}");
                continue;
            };
            assert_eq!(round.get(), note.period.get());
            let want = state_by_hand(&took[..=at]);
            assert_eq!(
                states[at].of(round).map(|bytes| bytes.to_vec()),
                Some(want.clone()),
                "{seed} {round:?}"
            );
            // And every instance holds it.
            let bytes = note.at_end(Name::Bytes {
                row: sos_parts::tables::Row::all().next().unwrap(),
                instance: sos_types::Instance::Side(sos_types::Side::B),
                slot: round.slot(),
            });
            assert_eq!(bytes, Some(want.as_slice()), "{seed} {round:?}");
        }
        assert_eq!(judge(&run, fault.judging()), Judged::Pass { back: Some(1) });
    }
}

#[test]
fn a_typed_run_judged_against_the_untyped_states_would_fail_and_against_its_own_passes() {
    // Drawn typing gives some periods input: the recorded values then are not the counter
    // alone, which an `S(r)` of the round number alone would call false.
    // The end key is typed in period 9, the last of the eight after the fault's period 1,
    // so the run ends at period 10's send with every rule judged.
    let typed =
        Typed::given(vec![b"ab".to_vec(), Vec::new(), b"c".to_vec()]).with_end(Tick::new(9));
    let fault = clean(Clean::ALL[0]);
    let run = typed_run(&fault, &typed);
    let states = States::of_run(&run.periods);
    let first = recorded(&run.periods[0]).unwrap();
    let untyped = KernelPart::untyped(sos_parts::counter::Counter::new(first.get())).encode();
    assert_ne!(states[0].of(first), Some(untyped));
    let ninth = states[8].of(Round::new(9)).unwrap();
    assert!(KernelPart::decode(&ninth).unwrap().end());
    assert_eq!(run.periods.len(), 10);
    assert_eq!(judge(&run, fault.judging()), Judged::Pass { back: Some(1) });
}

#[test]
fn a_round_made_in_a_period_whose_copies_hold_no_two_alike_of_it_has_no_state() {
    let typed = Typed::given(vec![b"xy".to_vec(); 4]);
    let mut run = typed_run(&clean(Clean::ALL[0]), &typed);
    let note = &mut run.periods[2];
    for (id, turn) in CopyId::ALL.into_iter().zip([1_u8, 2, 3]) {
        let kept = note
            .end
            .iter_mut()
            .find(|(name, _)| *name == Name::Input(id))
            .unwrap();
        kept.1[8] ^= turn;
    }
    assert_eq!(input(note), None);
    let states = States::of_run(&run.periods);
    assert!(states[1].of(Round::new(2)).is_some());
    assert_eq!(states[2].of(Round::new(3)), None);
    // And the rounds after it have none either: each is worked out from the one before.
    assert_eq!(states[3].of(Round::new(4)), None);
}

#[test]
fn a_round_kept_at_the_period_s_end_after_its_record_phase_takes_that_period_s_input() {
    let typed = Typed::given(vec![b"k".to_vec(); 3]);
    let mut run = typed_run(&clean(Clean::ALL[0]), &typed);
    // As if period 2's record were late: at the end of its record phase two harts held
    // round 2, and at the period's end, after repair, all four.
    let note = &mut run.periods[1];
    note.record_end = [Round::new(2), Round::new(2), Round::new(1), Round::new(1)];
    assert_eq!(recorded(note), None);
    assert_eq!(made(note), Some(Round::new(2)));
    let states = States::of_run(&run.periods);
    assert_eq!(
        states[1].of(Round::new(2)).map(|bytes| bytes.to_vec()),
        Some(state_by_hand(&[b"k".to_vec(), b"k".to_vec()]))
    );
}

/// `records/briefs/138`: a program is shown in a period where `S(r)` of the round held at
/// its record phase's start says so. A space typed in period 1 chooses the counter, shown
/// from period 2; after `w`, `s` and a space the mark is on `exit`, which the space chooses,
/// and the menu stays shown; with nothing typed the menu is shown throughout.
#[test]
fn a_program_is_shown_in_a_period_where_s_r_of_the_round_held_says_so() {
    let chosen = typed_run(&clean(Clean::ALL[0]), &Typed::given(vec![b" ".to_vec()]));
    assert!(!program_shown_in(&chosen.periods, Tick::new(1)));
    for period in 2..=4 {
        assert!(
            program_shown_in(&chosen.periods, Tick::new(period)),
            "{period}"
        );
    }
    assert!(!program_shown_in(&chosen.periods, Tick::new(99)));
    let exit = typed_run(&clean(Clean::ALL[0]), &Typed::given(vec![b"ws ".to_vec()]));
    assert_eq!(
        exit.periods.len(),
        2,
        "the end chosen in period 1 is asked in period 2"
    );
    assert!(exit
        .periods
        .iter()
        .all(|note| !program_shown_in(&exit.periods, note.period)));
    let none = typed_run(&clean(Clean::ALL[0]), &Typed::none());
    assert!(none
        .periods
        .iter()
        .all(|note| !program_shown_in(&none.periods, note.period)));
}

/// `records/briefs/142-handback.md`, break 15: a round three harts hold at the record
/// phase's start, and the fourth not, is the round held, and what is shown is its state's.
/// Asked of all four, the period would say nothing.
#[test]
fn a_round_three_harts_hold_and_one_does_not_is_held_for_what_is_shown() {
    let chosen = typed_run(&clean(Clean::ALL[0]), &Typed::given(vec![b" ".to_vec()]));
    let all = chosen.periods[2].record_start;
    assert_eq!(all, [Round::new(2); 4]);
    for behind in Hart::ALL {
        let mut three = all;
        *behind.pick_mut(&mut three) = Round::new(1);
        let mut run = chosen.periods.clone();
        run[2].record_start = three;
        assert!(
            program_shown_in(&run, Tick::new(3)),
            "{behind:?} behind: three harts hold round 2"
        );
        let shown = shown_in(&run);
        assert_eq!(shown[2], shown_in(&chosen.periods)[2], "{behind:?}");
    }
    let mut two = all;
    two[0] = Round::new(1);
    two[1] = Round::new(1);
    let mut run = chosen.periods.clone();
    run[2].record_start = two;
    assert_eq!(shown_in(&run)[2], None, "two and two hold no round");
}

#[test]
fn round_0_counts_as_recorded_with_the_part_at_boot() {
    assert_eq!(
        States::boot().of(Round::ZERO),
        Some(KernelPart::START.encode())
    );
    assert_eq!(States::boot().of(Round::new(1)), None);
}
