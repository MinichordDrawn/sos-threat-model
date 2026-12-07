//! The tests of a program's rules: its round numbers and its record by the kernel's one
//! rule, the bare ring's two looks, the OS member's entry for it, its gate and its vote.

extern crate std;

use super::*;
use crate::gate as kernel_gate;
use crate::numbers::NumberRepair as KernelRepair;
use crate::once::Once;
use sos_types::program::{self as ours, FixedId, FIXED};
use sos_types::{
    Hart, Seat, Shape, SlotId, Third, Tick, ANSWER_LEN, HARTS, LABEL_LEN, MEMBERS, OBSERVERS,
    VOTE_LEN,
};

const NOW: Tick = Tick::new(7);
const R: ours::Round = ours::Round::new(12);
const K: sos_types::Round = sos_types::Round::new(30);

fn of_kernel(round: sos_types::Round) -> ours::Round {
    ours::Round::of_kernel(round)
}

/// The kernel's rounds the kernel's own rule is tried on in its tests, a few of each case.
fn cases() -> std::vec::Vec<[sos_types::Round; HARTS]> {
    let values = [0, 1, 5, 6, 7, 9, u64::MAX - 1, u64::MAX].map(sos_types::Round::new);
    let mut all = std::vec::Vec::new();
    for a in values {
        for b in values {
            for c in values {
                for d in values {
                    all.push([a, b, c, d]);
                }
            }
        }
    }
    all
}

#[test]
fn a_program_s_round_numbers_are_held_and_settled_by_the_kernel_s_one_rule() {
    for start in cases() {
        let program = start.map(of_kernel);
        assert_eq!(
            numbers::held_by_all(&program),
            crate::numbers::held_by_all(&start).map(of_kernel)
        );
        assert_eq!(
            numbers::held_by_most(&program),
            crate::numbers::held_by_most(&start).map(of_kernel)
        );
        for hart in Hart::ALL {
            let want = match crate::numbers::settle(hart, &start) {
                KernelRepair::Keep => numbers::NumberRepair::Keep,
                KernelRepair::Take(round) => numbers::NumberRepair::Take(of_kernel(round)),
            };
            assert_eq!(numbers::settle(hart, &program), want, "{hart:?} {start:?}");
        }
    }
}

/// A program's vote, in each of the ways a vote can be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    NotThere,
    OldYes,
    No,
    YesR,
    YesS,
    Kernel,
}

const STATES: [State; 6] = [
    State::NotThere,
    State::OldYes,
    State::No,
    State::YesR,
    State::YesS,
    State::Kernel,
];

fn vote_bytes(state: State) -> [u8; VOTE_LEN] {
    let yes = |round| ours::Say::Yes { round };
    match state {
        State::NotThere => [sos_types::PATTERN; VOTE_LEN],
        State::OldYes => ours::Vote::new(Tick::new(6), yes(R)).encode(),
        State::No => ours::Vote::new(NOW, ours::Say::No).encode(),
        State::YesR => ours::Vote::new(NOW, yes(R)).encode(),
        State::YesS => ours::Vote::new(NOW, yes(ours::Round::new(13))).encode(),
        State::Kernel => sos_types::Vote::new(NOW, sos_types::Say::Yes { round: K }).encode(),
    }
}

/// What the page says four votes in `states` read as.
fn said(states: [State; HARTS]) -> Result<ours::Round, record::VotesReason> {
    let mut h0 = None;
    for (hart, state) in Hart::ALL.into_iter().zip(states) {
        let round = match state {
            State::NotThere | State::Kernel => return Err(record::VotesReason::NotThere(hart)),
            State::OldYes => return Err(record::VotesReason::OtherPeriod(hart)),
            State::No => return Err(record::VotesReason::No(hart)),
            State::YesR => R,
            State::YesS => ours::Round::new(13),
        };
        match h0 {
            None => h0 = Some(round),
            Some(h0) if h0 != round => {
                return Err(record::VotesReason::OtherRound { hart, round, h0 })
            }
            Some(_) => {}
        }
    }
    Ok(h0.unwrap())
}

#[test]
fn a_program_s_four_votes_are_read_and_recorded_by_the_kernel_s_one_rule() {
    for n in 0..STATES.len().pow(4) {
        let states: [State; HARTS] = core::array::from_fn(|at| {
            STATES[n / STATES.len().pow(u32::try_from(at).unwrap()) % STATES.len()]
        });
        let votes = states.map(vote_bytes);
        assert_eq!(record::reading(NOW, &votes), said(states), "{states:?}");
        assert_eq!(
            record::record(NOW, &votes),
            said(states).ok().and_then(ours::Round::next),
            "{states:?}"
        );
    }
    let largest = ours::Vote::new(
        NOW,
        ours::Say::Yes {
            round: ours::Round::new(u64::MAX),
        },
    );
    assert_eq!(record::record(NOW, &[largest.encode(); HARTS]), None);
}

fn label(round: ours::Round, made: Tick) -> Option<[u8; LABEL_LEN]> {
    Some(ours::Label::For { round, made }.encode())
}

/// The two labels of a clean first look at round `R`: its slot labelled for it, the other
/// left by an earlier try.
fn clean_labels() -> [Option<[u8; LABEL_LEN]>; 2] {
    let mut labels = [None; 2];
    labels[R.slot().index()] = label(R, Tick::new(3));
    labels[R.slot().other().index()] = Some([0; LABEL_LEN]);
    labels
}

fn verdict_of_first(answer: ours::First) -> ours::Verdict {
    assert_eq!(answer.tick(), NOW);
    answer.verdict()
}

#[test]
fn the_bare_first_look_is_clear_for_four_equal_rounds_and_the_slot_for_the_round_labelled() {
    let given = looks::first(Shape::Bare, NOW, &[R; HARTS], &clean_labels());
    assert_eq!(verdict_of_first(given), ours::Verdict::Clear { round: R });
}

#[test]
fn the_bare_first_look_finds_each_of_its_checks_by_one_thing_changed() {
    for hart in 0..HARTS {
        let mut rounds = [R; HARTS];
        rounds[hart] = ours::Round::new(11);
        let given = looks::first(Shape::Bare, NOW, &rounds, &clean_labels());
        assert_eq!(
            verdict_of_first(given),
            ours::Verdict::Found(ours::Finding::RoundsDiffer)
        );
    }
    let at = R.slot().index();
    let wrongs = [
        None,
        Some([0; LABEL_LEN]),
        label(ours::Round::new(11), Tick::new(3)),
        label(ours::Round::new(13), NOW),
        Some(
            sos_types::Label::For {
                round: K,
                made: NOW,
            }
            .encode(),
        ),
        Some([0xA5; LABEL_LEN]),
    ];
    for wrong in wrongs {
        let mut labels = clean_labels();
        labels[at] = wrong;
        let given = looks::first(Shape::Bare, NOW, &[R; HARTS], &labels);
        assert_eq!(
            verdict_of_first(given),
            ours::Verdict::Found(ours::Finding::WrongLabel),
            "{wrong:02x?}"
        );
    }
    // The other slot is not looked at by the first look.
    let mut labels = clean_labels();
    labels[R.slot().other().index()] = Some([0xA5; LABEL_LEN]);
    let given = looks::first(Shape::Bare, NOW, &[R; HARTS], &labels);
    assert_eq!(verdict_of_first(given), ours::Verdict::Clear { round: R });
}

/// The labels after a step done and copied this period.
fn done_labels() -> [Option<[u8; LABEL_LEN]>; 2] {
    let next = R.next().unwrap();
    let mut labels = clean_labels();
    labels[next.slot().index()] = label(next, NOW);
    labels
}

#[test]
fn the_bare_second_look_is_clear_where_the_other_slot_is_labelled_for_the_next_round_now() {
    let given = looks::second(Shape::Bare, NOW, &[R; HARTS], &done_labels());
    assert_eq!(given.tick(), NOW);
    assert_eq!(given.verdict(), ours::Verdict::Clear { round: R });
}

#[test]
fn the_bare_second_look_finds_no_step_done_and_rounds_that_differ() {
    let next = R.next().unwrap();
    let at = next.slot().index();
    let wrongs = [
        None,
        Some([0; LABEL_LEN]),
        label(next, Tick::new(6)),
        label(R, NOW),
        label(ours::Round::new(14), NOW),
        Some([0xA5; LABEL_LEN]),
    ];
    for wrong in wrongs {
        let mut labels = done_labels();
        labels[at] = wrong;
        let given = looks::second(Shape::Bare, NOW, &[R; HARTS], &labels);
        assert_eq!(
            given.verdict(),
            ours::Verdict::Found(ours::Finding::ResultMissing),
            "{wrong:02x?}"
        );
    }
    let mut rounds = [R; HARTS];
    rounds[3] = next;
    let given = looks::second(Shape::Bare, NOW, &rounds, &done_labels());
    assert_eq!(
        given.verdict(),
        ours::Verdict::Found(ours::Finding::RoundsDiffer)
    );
    let largest = ours::Round::new(u64::MAX);
    let given = looks::second(Shape::Bare, NOW, &[largest; HARTS], &done_labels());
    assert_eq!(
        given.verdict(),
        ours::Verdict::Found(ours::Finding::ResultMissing)
    );
}

#[test]
fn an_os_member_s_answer_about_a_program_is_clear_for_its_own_hart_s_round_or_the_first_difference()
{
    let all = [true; FIXED];
    let given = looks::about(NOW, R, &all, &all);
    assert_eq!(given.tick(), NOW);
    assert_eq!(given.verdict(), ours::Verdict::Clear { round: R });
    for at in 0..FIXED {
        let mut things = all;
        things[at] = false;
        let given = looks::about(NOW, R, &things, &all);
        let id = FixedId::new(at).unwrap();
        assert_eq!(
            given.verdict(),
            ours::Verdict::Found(ours::Finding::FixedDiffers(id))
        );
        let given = looks::about(NOW, R, &all, &things);
        assert_eq!(
            given.verdict(),
            ours::Verdict::Found(ours::Finding::ReferenceDiffers(id))
        );
        // A thing that differs is found before a reference that does.
        let given = looks::about(NOW, R, &things, &things);
        assert_eq!(
            given.verdict(),
            ours::Verdict::Found(ours::Finding::FixedDiffers(id))
        );
    }
}

#[test]
fn a_look_about_a_program_is_made_once_in_a_period() {
    let clear = ours::Verdict::Clear { round: R };
    assert_eq!(
        once::first(NOW, &ours::First::new(NOW, clear).encode()),
        Once::Made
    );
    assert_eq!(
        once::first(NOW, &ours::First::new(Tick::new(6), clear).encode()),
        Once::Make
    );
    assert_eq!(
        once::second(NOW, &ours::Second::new(NOW, clear).encode()),
        Once::Made
    );
    assert_eq!(
        once::about(NOW, &ours::About::new(NOW, clear).encode()),
        Once::Made
    );
    assert_eq!(
        once::first(NOW, &ours::Second::new(NOW, clear).encode()),
        Once::Make
    );
    assert_eq!(once::about(NOW, &[0; ANSWER_LEN]), Once::Make);
}

/// The kernel's four first answers, clear for `K` now.
fn kernel_firsts() -> [[u8; ANSWER_LEN]; OBSERVERS] {
    [sos_types::First::new(NOW, sos_types::Verdict::Clear { round: K }).encode(); OBSERVERS]
}

fn ring_firsts() -> [[u8; ANSWER_LEN]; OBSERVERS] {
    [ours::First::new(NOW, ours::Verdict::Clear { round: R }).encode(); OBSERVERS]
}

fn abouts() -> [[u8; ANSWER_LEN]; MEMBERS] {
    [ours::About::new(NOW, ours::Verdict::Clear { round: R }).encode(); MEMBERS]
}

fn ring_seconds() -> [[u8; ANSWER_LEN]; OBSERVERS] {
    [ours::Second::new(NOW, ours::Verdict::Clear { round: R }).encode(); OBSERVERS]
}

/// Every way one answer about a program can be not clear for `R` now.
fn wrongs(make: fn(Tick, ours::Verdict) -> [u8; ANSWER_LEN]) -> [[u8; ANSWER_LEN]; 6] {
    let clear = ours::Verdict::Clear { round: R };
    [
        [sos_types::PATTERN; ANSWER_LEN],
        [0; ANSWER_LEN],
        make(Tick::new(6), clear),
        make(NOW, ours::Verdict::Found(ours::Finding::WrongLabel)),
        make(
            NOW,
            ours::Verdict::Clear {
                round: ours::Round::new(13),
            },
        ),
        sos_types::First::new(NOW, sos_types::Verdict::Clear { round: K }).encode(),
    ]
}

fn kernel_permit<'k>(
    firsts: &'k [[u8; ANSWER_LEN]; OBSERVERS],
    hart: Hart,
) -> kernel_gate::Permit<'k> {
    kernel_gate::permit(NOW, hart, K, firsts).unwrap()
}

#[test]
fn a_program_s_permit_is_made_of_the_kernel_s_and_seven_answers_clear_for_its_held_round() {
    let kernel = kernel_firsts();
    let (firsts, abouts) = (ring_firsts(), abouts());
    for hart in Hart::ALL {
        let given = gate::permit(
            kernel_permit(&kernel, hart),
            NOW,
            hart,
            K,
            R,
            &firsts,
            &abouts,
        );
        let spent = given.unwrap().spend(NOW, hart, R).unwrap();
        assert_eq!(spent.round(), R);
    }
}

#[test]
fn any_one_of_the_seven_not_clear_or_the_kernel_s_spent_otherwise_gives_no_permit() {
    let kernel = kernel_firsts();
    let (clear_firsts, clear_abouts) = (ring_firsts(), abouts());
    let first = |tick, verdict| ours::First::new(tick, verdict).encode();
    let about = |tick, verdict| ours::About::new(tick, verdict).encode();
    for hart in Hart::ALL {
        for at in 0..OBSERVERS {
            for wrong in wrongs(first) {
                let mut firsts = ring_firsts();
                firsts[at] = wrong;
                let permit = kernel_permit(&kernel, hart);
                let given = gate::permit(permit, NOW, hart, K, R, &firsts, &clear_abouts);
                assert!(given.is_none(), "first {at} {wrong:02x?}");
            }
        }
        for at in 0..MEMBERS {
            for wrong in wrongs(about) {
                let mut those = abouts();
                those[at] = wrong;
                let permit = kernel_permit(&kernel, hart);
                let given = gate::permit(permit, NOW, hart, K, R, &clear_firsts, &those);
                assert!(given.is_none(), "about {at} {wrong:02x?}");
            }
        }
        let other = ours::Round::new(13);
        let permit = kernel_permit(&kernel, hart);
        let given = gate::permit(permit, NOW, hart, K, other, &clear_firsts, &clear_abouts);
        assert!(given.is_none(), "a round the hart does not hold");
        let permit = kernel_permit(&kernel, hart);
        let wrong_k = sos_types::Round::new(31);
        let given = gate::permit(permit, NOW, hart, wrong_k, R, &clear_firsts, &clear_abouts);
        assert!(
            given.is_none(),
            "the kernel's permit spent for another round"
        );
        let permit = kernel_permit(&kernel, hart);
        let later = Tick::new(8);
        let given = gate::permit(permit, later, hart, K, R, &clear_firsts, &clear_abouts);
        assert!(
            given.is_none(),
            "the kernel's permit spent in another period"
        );
    }
}

#[test]
fn a_program_s_permit_spent_against_another_period_hart_or_round_says_no() {
    let kernel = kernel_firsts();
    let (firsts, abouts) = (ring_firsts(), abouts());
    let make = || {
        gate::permit(
            kernel_permit(&kernel, Hart::H2),
            NOW,
            Hart::H2,
            K,
            R,
            &firsts,
            &abouts,
        )
        .unwrap()
    };
    assert!(make().spend(Tick::new(8), Hart::H2, R).is_none());
    assert!(make().spend(NOW, Hart::H1, R).is_none());
    assert!(make().spend(NOW, Hart::H2, ours::Round::new(13)).is_none());
    assert!(make().spend(NOW, Hart::H2, R).is_some());
}

/// The kernel's eight answers, clear for `K` now.
fn kernel_eight() -> ([[u8; ANSWER_LEN]; OBSERVERS], [[u8; ANSWER_LEN]; OBSERVERS]) {
    let second =
        [sos_types::Second::new(NOW, sos_types::Verdict::Clear { round: K }).encode(); OBSERVERS];
    (kernel_firsts(), second)
}

#[test]
fn a_vote_for_a_program_is_yes_for_its_round_only_with_every_answer_clear_and_it_shown() {
    let (kf, ks) = kernel_eight();
    let yes = vote::vote(
        NOW,
        (&kf, &ks),
        (&ring_firsts(), &abouts(), &ring_seconds()),
        vote::Shown::This,
    );
    assert_eq!(yes, ours::Vote::new(NOW, ours::Say::Yes { round: R }));
    let no = ours::Vote::new(NOW, ours::Say::No);
    let not_shown = vote::vote(
        NOW,
        (&kf, &ks),
        (&ring_firsts(), &abouts(), &ring_seconds()),
        vote::Shown::Not,
    );
    assert_eq!(not_shown, no, "not shown");
    let first = |tick, verdict| ours::First::new(tick, verdict).encode();
    let about = |tick, verdict| ours::About::new(tick, verdict).encode();
    let second = |tick, verdict| ours::Second::new(tick, verdict).encode();
    for at in 0..OBSERVERS {
        for wrong in wrongs(first) {
            let mut firsts = ring_firsts();
            firsts[at] = wrong;
            let given = vote::vote(
                NOW,
                (&kf, &ks),
                (&firsts, &abouts(), &ring_seconds()),
                vote::Shown::This,
            );
            assert_eq!(given, no, "first {at}");
        }
        for wrong in wrongs(second) {
            let mut seconds = ring_seconds();
            seconds[at] = wrong;
            let given = vote::vote(
                NOW,
                (&kf, &ks),
                (&ring_firsts(), &abouts(), &seconds),
                vote::Shown::This,
            );
            assert_eq!(given, no, "second {at}");
        }
        let mut kernel_second = ks;
        kernel_second[at] = [0; ANSWER_LEN];
        let given = vote::vote(
            NOW,
            (&kf, &kernel_second),
            (&ring_firsts(), &abouts(), &ring_seconds()),
            vote::Shown::This,
        );
        assert_eq!(given, no, "the kernel's second {at}");
    }
    for at in 0..MEMBERS {
        for wrong in wrongs(about) {
            let mut those = abouts();
            those[at] = wrong;
            let given = vote::vote(
                NOW,
                (&kf, &ks),
                (&ring_firsts(), &those, &ring_seconds()),
                vote::Shown::This,
            );
            assert_eq!(given, no, "about {at}");
        }
    }
}

#[test]
fn a_vote_is_no_where_the_seven_are_clear_for_one_round_and_the_four_second_for_another() {
    // Each of the seven and each of the four second answers clear on its own, each set for
    // one round: only the check that the two sets name one round can find it.
    let (kf, ks) = kernel_eight();
    let other = ours::Round::new(13);
    let seconds =
        [ours::Second::new(NOW, ours::Verdict::Clear { round: other }).encode(); OBSERVERS];
    let program = (&ring_firsts(), &abouts(), &seconds);
    assert_eq!(
        vote::reading(NOW, (&kf, &ks), program, vote::Shown::This),
        Err(vote::VoteReason::TwoRounds {
            first: R,
            second: other
        })
    );
    assert_eq!(
        vote::vote(NOW, (&kf, &ks), program, vote::Shown::This),
        ours::Vote::new(NOW, ours::Say::No)
    );
}

#[test]
fn the_gate_and_the_vote_for_a_program_read_the_seven_answers_alike() {
    let (kf, ks) = kernel_eight();
    let first = |tick, verdict| ours::First::new(tick, verdict).encode();
    let mut tried = std::vec![ring_firsts()];
    for at in 0..OBSERVERS {
        for wrong in wrongs(first) {
            let mut firsts = ring_firsts();
            firsts[at] = wrong;
            tried.push(firsts);
        }
    }
    for firsts in tried {
        let permitted = gate::permit(
            kernel_permit(&kf, Hart::H0),
            NOW,
            Hart::H0,
            K,
            R,
            &firsts,
            &abouts(),
        )
        .is_some();
        let voted = vote::vote(
            NOW,
            (&kf, &ks),
            (&firsts, &abouts(), &ring_seconds()),
            vote::Shown::This,
        ) == ours::Vote::new(NOW, ours::Say::Yes { round: R });
        assert_eq!(permitted, voted, "{firsts:02x?}");
    }
}

#[test]
fn the_slot_a_look_reads_is_the_round_s_slot() {
    assert_eq!(R.slot(), SlotId::Zero);
    assert_eq!(R.next().unwrap().slot(), SlotId::One);
    let _ = Seat::ALL;
    let _ = Third::ALL;
}
