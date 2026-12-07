//! The status as a value, held to `edge.md`, "The send".

use super::*;
use crate::gate::permit_or_reason;
use crate::read::refused::{made, Kind, GRANTED};
use crate::read::tests::{bytes, every_four, other};
use sos_types::{Hart, Label, Part, PartId, Seat, Vote, LABEL_LEN, PATTERN};

/// The period before `now`, or period 0 for period 0, which has none and in which no piece runs.
fn before(now: Tick) -> Tick {
    Tick::new(now.get().saturating_sub(1))
}

/// A gate with no permit, for the tests that read the period before.
fn refused() -> Gate {
    Gate::refused(Reason::NotHeld {
        round: Round::new(3),
        held: Round::new(4),
    })
}

#[test]
fn the_status_is_of_the_send_s_period_and_carries_its_gate() {
    for (now, r) in GRANTED {
        let votes = [made(Kind::Vote, before(now), Some(r)); HARTS];
        let seconds = [made(Kind::Second, before(now), Some(r)); OBSERVERS];
        let status = status(now, refused(), &votes, &seconds);
        assert_eq!(status.period(), now);
        assert_eq!(status.gate(), refused());
    }
}

#[test]
fn four_yes_votes_of_the_period_before_are_all_yes_whatever_the_second_answers_hold() {
    for (now, r) in GRANTED {
        let votes = [made(Kind::Vote, before(now), Some(r)); HARTS];
        for states in every_four() {
            let seconds = states.map(|state| bytes(Kind::Second, state, before(now), r));
            let status = status(now, refused(), &votes, &seconds);
            assert_eq!(status.before(), Before::Yes { round: r }, "{states:?}");
        }
    }
}

#[test]
fn votes_not_all_yes_carry_the_record_s_reason_and_the_second_answers_reading() {
    for (now, r) in GRANTED {
        let was = before(now);
        let cases: [[[u8; VOTE_LEN]; HARTS]; 3 * HARTS] = core::array::from_fn(|n| {
            let mut votes = [made(Kind::Vote, was, Some(r)); HARTS];
            votes[n / 3] = match n % 3 {
                0 => made(Kind::Vote, was, None),
                1 => made(Kind::Vote, was, Some(other(r))),
                _ => [PATTERN; VOTE_LEN],
            };
            votes
        });
        for votes in cases {
            let reason = record::reading(was, &votes).unwrap_err();
            for states in every_four() {
                let seconds = states.map(|state| bytes(Kind::Second, state, was, r));
                let status = status(now, refused(), &votes, &seconds);
                assert_eq!(
                    status.before(),
                    Before::Not {
                        votes: reason,
                        seconds: read::seconds(was, &seconds),
                    },
                    "{states:?}"
                );
            }
        }
    }
}

#[test]
fn votes_and_second_answers_of_the_send_s_own_period_are_of_another_period() {
    for (now, r) in GRANTED.into_iter().filter(|(now, _)| *now != Tick::BOOT) {
        let votes = [Vote::new(now, sos_types::Say::Yes { round: r }).encode(); HARTS];
        let seconds = [made(Kind::Second, now, Some(r)); OBSERVERS];
        let status = status(now, refused(), &votes, &seconds);
        assert_eq!(
            status.before(),
            Before::Not {
                votes: VotesReason::OtherPeriod(Hart::H0),
                seconds: Err(AnswerReason::OtherPeriod(Seat::Coordinator)),
            }
        );
    }
}

/// `records/briefs/120`, item 2: a gate with a permit is of the round of the permit spent,
/// and its sides are worked out of the slots it is handed for that round, and for no other.
#[test]
fn a_gate_with_a_permit_is_of_the_permit_s_round_and_its_sides_are_worked_out_for_it() {
    let first = [made(Kind::First, Tick::new(9), Some(R)); OBSERVERS];
    let spent = || {
        let permit = permit_or_reason(Tick::new(9), Hart::H0, R, &first).unwrap();
        permit.spend(Tick::new(9), Hart::H0, R).unwrap()
    };
    let mut differs = agreeing();
    differs.bytes[0] = Small(8).encode();
    let mut other = agreeing();
    other.labels = [label(Round::new(7)); 2];
    for (a, b, want) in [
        (agreeing(), agreeing(), Sides::Agree),
        (differs, agreeing(), Sides::Differ),
        (other, other, Sides::NotLabelled),
    ] {
        let a_views = [0, 1].map(|at| SlotView::new(&a.labels[at], &a.bytes[at]));
        let b_views = [0, 1].map(|at| SlotView::new(&b.labels[at], &b.bytes[at]));
        let gate = Gate::permitted(spent(), &ROWS, &a_views, &b_views);
        assert_eq!(gate, permitted_for(R, want));
        assert_eq!(want, sides_of(&a, &b));
    }
}

/// A part of two bytes for the tests: a number and its complement.
#[derive(Debug, PartialEq)]
struct Small(u8);

impl Part<2> for Small {
    const ID: PartId = PartId::of::<0>();
    const START: [u8; 2] = [0, 0xFF];

    fn decode(bytes: &[u8; 2]) -> Option<Small> {
        let [number, check] = *bytes;
        (check == !number).then_some(Small(number))
    }

    fn encode(&self) -> [u8; 2] {
        [self.0, !self.0]
    }

    fn allowed(before: &Small, after: &Small) -> bool {
        before.0 < after.0
    }
}

/// The test table: the small part twice.
static ROWS: [PartRow; 2] = [PartRow::of::<Small, 2>(), PartRow::of::<Small, 2>()];

const R: Round = Round::new(6);

/// A label for `round`, made in period 5.
fn label(round: Round) -> [u8; LABEL_LEN] {
    Label::For {
        round,
        made: Tick::new(5),
    }
    .encode()
}

/// One side's two slots: labels and bytes.
#[derive(Clone, Copy)]
struct Side {
    labels: [[u8; LABEL_LEN]; 2],
    bytes: [[u8; 2]; 2],
}

/// A side whose slots for `R` hold the value 7 in both parts.
fn agreeing() -> Side {
    Side {
        labels: [label(R); 2],
        bytes: [Small(7).encode(); 2],
    }
}

fn sides_of(a: &Side, b: &Side) -> Sides {
    let a = [0, 1].map(|at| SlotView::new(&a.labels[at], &a.bytes[at]));
    let b = [0, 1].map(|at| SlotView::new(&b.labels[at], &b.bytes[at]));
    sides(R, &ROWS, &a, &b)
}

#[test]
fn two_sides_labelled_for_the_round_equal_and_a_value_agree() {
    assert_eq!(sides_of(&agreeing(), &agreeing()), Sides::Agree);
}

#[test]
fn a_side_not_labelled_for_the_round_in_any_part_is_not_labelled() {
    for part in 0..2 {
        for wrong in [
            Label::Empty.encode(),
            label(Round::new(5)),
            label(Round::new(7)),
            [PATTERN; LABEL_LEN],
            [0; LABEL_LEN],
        ] {
            let mut one = agreeing();
            one.labels[part] = wrong;
            assert_eq!(sides_of(&one, &agreeing()), Sides::NotLabelled);
            assert_eq!(sides_of(&agreeing(), &one), Sides::NotLabelled);
            assert_eq!(sides_of(&one, &one), Sides::NotLabelled);
        }
    }
}

#[test]
fn two_sides_labelled_for_the_round_that_differ_in_label_or_bytes_differ() {
    for part in 0..2 {
        let mut one = agreeing();
        one.bytes[part] = Small(8).encode();
        assert_eq!(sides_of(&one, &agreeing()), Sides::Differ);
        let mut one = agreeing();
        one.labels[part] = Label::For {
            round: R,
            made: Tick::new(4),
        }
        .encode();
        assert_eq!(sides_of(&agreeing(), &one), Sides::Differ);
    }
}

#[test]
fn two_sides_equal_that_are_not_a_value_are_not_a_value() {
    for part in 0..2 {
        let mut one = agreeing();
        one.bytes[part] = [PATTERN, PATTERN];
        assert_eq!(sides_of(&one, &one), Sides::NotAValue);
    }
}

#[test]
fn the_three_are_asked_in_order_over_every_part() {
    // Part 0 differs and part 1 is not labelled: not labelled, though part 0 comes first.
    let mut a = agreeing();
    a.bytes[0] = Small(8).encode();
    a.labels[1] = Label::Empty.encode();
    assert_eq!(sides_of(&a, &agreeing()), Sides::NotLabelled);
    // Part 0 is no value on both sides and part 1 differs: they differ.
    let mut a = agreeing();
    let mut b = agreeing();
    a.bytes[0] = [1, 1];
    b.bytes[0] = [1, 1];
    a.bytes[1] = Small(9).encode();
    assert_eq!(sides_of(&a, &b), Sides::Differ);
}

/// `records/briefs/141`, decided 6: where a program shown has no permit, the status says
/// whose answer stopped it, as the program's gate read them.
#[test]
fn a_program_s_gate_s_reason_says_whose_answer_stopped_it() {
    use crate::program::gate::Reason as ProgramGate;
    use sos_types::program::{self, Finding};
    let round = program::Round::new(3);
    assert_eq!(Stopped::of(ProgramGate::Kernel), Stopped::Kernel);
    assert_eq!(
        Stopped::of(ProgramGate::NotHeld {
            round,
            held: program::Round::new(4)
        }),
        Stopped::NotHeld
    );
    for whose in Seat::ALL
        .map(Whose::Ring)
        .into_iter()
        .chain(sos_types::Third::ALL.map(Whose::Member))
    {
        for reason in [
            ProgramReason::NotThere(whose),
            ProgramReason::OtherPeriod(whose),
            ProgramReason::Found(whose, Finding::RoundsDiffer),
            ProgramReason::OtherRound {
                whose,
                round,
                first: program::Round::new(4),
            },
        ] {
            assert_eq!(
                Stopped::of(ProgramGate::Answer(reason)),
                Stopped::Answer(whose)
            );
        }
    }
}
