//! The four round numbers read together: the round all four hold, which every look takes
//! as its round; and, where they differ, what a hart does with its own in its repair
//! slice. `protocol.md`, "One period", steps 1 and 4, and step 7, steps 1 and 2; "Round
//! numbers that differ"; the row of the table for the round number.
//!
//! "Three" is all the harts but one and "two and two" is half and half, both taken from
//! the count of harts, so no count is written here as a number. The rules themselves are
//! the page's for four harts. For another count they would need reading again: all but
//! one is more than half only from three harts up, and half and half needs an even
//! count.

use sos_types::{Hart, Round, HARTS};

/// "Three": all the harts but one.
const MOST: usize = HARTS - 1;

/// "Two and two": half the harts and half.
const HALF: usize = HARTS / 2;

/// The round number that three or more harts hold, if there is one. Repair's step 2
/// takes it as the round whose slots it copies, and with none it copies no slot.
///
/// With three or more harts, at most one number can be held by all the harts but one, so
/// this is never a choice.
pub fn held_by_most(numbers: &[Round; HARTS]) -> Option<Round> {
    numbers
        .iter()
        .copied()
        .find(|number| holders(numbers, *number) >= MOST)
}

/// The round number all four harts hold, or `None` if they are not all equal. Every look
/// takes it as its round `r`, and with none it has found that the numbers differ.
pub fn held_by_all(numbers: &[Round; HARTS]) -> Option<Round> {
    let [first, ..] = *numbers;
    numbers
        .iter()
        .all(|number| *number == first)
        .then_some(first)
}

/// What hart `own` does with its round number in its repair slice, from the four numbers
/// it reads there:
///
/// - three agree and its own differs: it takes theirs, forward or back;
/// - two and two, one apart, and its own is the higher: it takes the lower;
/// - anything else: it keeps its own.
///
/// A round to take is never the one the hart holds, so the caller writes on
/// [`NumberRepair::Take`] and compares nothing.
pub fn settle(own: Hart, numbers: &[Round; HARTS]) -> NumberRepair {
    let mine = *own.pick(numbers);
    if let Some(theirs) = held_by_most(numbers) {
        // Three agree. With its own among them there is nothing to take, and the two and
        // two below is never reached with three.
        return if theirs == mine {
            NumberRepair::Keep
        } else {
            NumberRepair::Take(theirs)
        };
    }
    // Two and two, one apart, and its own the higher: `other` is the first number that
    // is not its own, and it is the lower only when the next round after it is its own.
    match numbers.iter().copied().find(|number| *number != mine) {
        Some(other)
            if holders(numbers, mine) == HALF
                && holders(numbers, other) == HALF
                && other.next() == Some(mine) =>
        {
            NumberRepair::Take(other)
        }
        _ => NumberRepair::Keep,
    }
}

/// What step 1 decides for a hart's own round number: keep it, or take another. It is
/// the decision, so a caller writes on `Take` and makes no comparison of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum NumberRepair {
    /// Keep the number held: write nothing.
    Keep,
    /// Take this round, which is not the one held: write it as the hart's number.
    Take(Round),
}

/// How many harts hold `number`.
fn holders(numbers: &[Round; HARTS], number: Round) -> usize {
    numbers.iter().filter(|held| **held == number).count()
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    /// The values a hart's number may take in the tries: round 0 and the round after it;
    /// three in a row and one two past the last; the round before the largest and the
    /// largest. So both ends of the range are tried, and the largest round and round 0
    /// sit side by side in a case without being one apart.
    const VALUES: [Round; 8] = [
        Round::ZERO,
        Round::new(1),
        Round::new(5),
        Round::new(6),
        Round::new(7),
        Round::new(9),
        Round::new(u64::MAX - 1),
        Round::new(u64::MAX),
    ];

    /// How many cases there are: each hart given each of `VALUES`.
    const CASES: usize = {
        let mut cases = 1;
        let mut hart = 0;
        while hart < HARTS {
            cases *= VALUES.len();
            hart += 1;
        }
        cases
    };

    /// Every way of giving each hart one of `VALUES`.
    fn every_case() -> impl Iterator<Item = [Round; HARTS]> {
        (0..CASES).map(|mut code| {
            let mut numbers = [Round::ZERO; HARTS];
            for number in &mut numbers {
                *number = VALUES[code % VALUES.len()];
                code /= VALUES.len();
            }
            numbers
        })
    }

    /// How many harts hold `round`, counted apart from the module's own count.
    fn count(numbers: &[Round; HARTS], round: Round) -> usize {
        numbers.iter().filter(|n| **n == round).count()
    }

    /// What the four numbers are, by "Round numbers that differ".
    #[derive(Debug, PartialEq)]
    enum Case {
        Alike,
        ThreeAndOne { three: Round },
        TwoAndTwoOneApart { lower: Round },
        Other,
    }

    fn case(numbers: &[Round; HARTS]) -> Case {
        let counts = VALUES.map(|value| count(numbers, value));
        for (value, count) in VALUES.into_iter().zip(counts) {
            if count == HARTS {
                return Case::Alike;
            }
            if count == HARTS - 1 {
                return Case::ThreeAndOne { three: value };
            }
        }
        let halves: [Option<Round>; 2] = {
            let mut found = VALUES
                .into_iter()
                .zip(counts)
                .filter(|(_, count)| *count == HARTS / 2)
                .map(|(value, _)| value);
            [found.next(), found.next()]
        };
        match halves {
            [Some(a), Some(b)] if a.get().checked_add(1) == Some(b.get()) => {
                Case::TwoAndTwoOneApart { lower: a }
            }
            [Some(a), Some(b)] if b.get().checked_add(1) == Some(a.get()) => {
                Case::TwoAndTwoOneApart { lower: b }
            }
            _ => Case::Other,
        }
    }

    /// One hart's turn in the repair phase: what it saw, and the number it then held.
    #[derive(Clone, Copy)]
    struct Turn {
        hart: Hart,
        seen: [Round; HARTS],
        taken: Round,
    }

    /// The number `hart` holds after step 1, seeing `seen`: the round it is told to take,
    /// or its own when it is told to keep it.
    fn held_after(hart: Hart, seen: &[Round; HARTS]) -> Round {
        match settle(hart, seen) {
            NumberRepair::Keep => *hart.pick(seen),
            NumberRepair::Take(round) => round,
        }
    }

    /// The repair phase's step 1: each hart in turn, H0 to H3, settles its number seeing
    /// what the ones before it now hold. Gives back the numbers at the end, and each turn.
    fn repair(start: [Round; HARTS]) -> ([Round; HARTS], [Turn; HARTS]) {
        let mut numbers = start;
        let mut turns = [Turn {
            hart: Hart::H0,
            seen: start,
            taken: Round::ZERO,
        }; HARTS];
        for (hart, turn) in Hart::ALL.into_iter().zip(&mut turns) {
            let seen = numbers;
            let taken = held_after(hart, &seen);
            *turn = Turn { hart, seen, taken };
            *hart.pick_mut(&mut numbers) = taken;
        }
        (numbers, turns)
    }

    #[test]
    fn no_hart_takes_a_number_fewer_than_three_hold_but_the_lower_of_two_and_two() {
        for start in every_case() {
            for Turn { hart, seen, taken } in repair(start).1 {
                let own = *hart.pick(&seen);
                if taken != own {
                    let three = count(&seen, taken) >= HARTS - 1;
                    let lower = case(&seen) == Case::TwoAndTwoOneApart { lower: taken };
                    assert!(
                        three || lower,
                        "{hart:?} took {taken:?} from {own:?}, seeing {seen:?}, from {start:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn each_hart_alone_takes_what_the_rules_say_on_every_case() {
        for start in every_case() {
            for hart in Hart::ALL {
                let own = *hart.pick(&start);
                let held = match case(&start) {
                    Case::ThreeAndOne { three } => three,
                    Case::TwoAndTwoOneApart { lower } => lower,
                    Case::Alike | Case::Other => own,
                };
                let expected = if held == own {
                    NumberRepair::Keep
                } else {
                    NumberRepair::Take(held)
                };
                assert_eq!(
                    settle(hart, &start),
                    expected,
                    "{hart:?} alone on {start:?}"
                );
            }
        }
    }

    #[test]
    fn a_hart_is_told_to_take_a_round_only_when_it_is_not_the_one_it_holds() {
        let mut takes = 0;
        for start in every_case() {
            for hart in Hart::ALL {
                if let NumberRepair::Take(round) = settle(hart, &start) {
                    assert_ne!(round, *hart.pick(&start), "{hart:?} on {start:?}");
                    takes += 1;
                }
            }
        }
        assert!(takes > 0);
    }

    #[test]
    fn three_and_one_all_end_at_the_three_s_number() {
        for start in every_case() {
            if let Case::ThreeAndOne { three } = case(&start) {
                assert_eq!(repair(start).0, [three; HARTS], "{start:?}");
            }
        }
    }

    #[test]
    fn two_and_two_one_apart_all_end_at_the_lower() {
        for start in every_case() {
            if let Case::TwoAndTwoOneApart { lower } = case(&start) {
                assert_eq!(repair(start).0, [lower; HARTS], "{start:?}");
            }
        }
    }

    #[test]
    fn four_alike_and_anything_else_change_nothing() {
        for start in every_case() {
            if matches!(case(&start), Case::Alike | Case::Other) {
                assert_eq!(repair(start).0, start, "{:?}", case(&start));
            }
        }
    }

    #[test]
    fn every_case_is_tried_once() {
        let mut seen = [false; CASES];
        for numbers in every_case() {
            let code = numbers.iter().rev().fold(0, |code, number| {
                code * VALUES.len() + VALUES.iter().position(|v| v == number).unwrap()
            });
            assert!(!seen[code], "{numbers:?} twice");
            seen[code] = true;
        }
        assert!(seen.iter().all(|s| *s));
    }

    #[test]
    fn held_by_all_is_the_number_all_four_hold_and_none_otherwise() {
        let mut alike = 0;
        for numbers in every_case() {
            let expected = VALUES
                .into_iter()
                .find(|value| count(&numbers, *value) == HARTS);
            assert_eq!(held_by_all(&numbers), expected, "{numbers:?}");
            alike += usize::from(expected.is_some());
        }
        assert_eq!(alike, VALUES.len());
    }

    #[test]
    fn held_by_most_is_the_number_three_or_more_hold_and_none_otherwise() {
        for numbers in every_case() {
            let expected = VALUES
                .into_iter()
                .find(|value| count(&numbers, *value) >= HARTS - 1);
            assert_eq!(held_by_most(&numbers), expected, "{numbers:?}");
        }
    }
}
