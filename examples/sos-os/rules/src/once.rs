//! A look is made once in a period. `protocol.md`, "One period", steps 1 and 4;
//! `spaces.md`, "A piece runs in one domain": on the machine an entry can be begun again
//! inside its slice.
//!
//! A look begun again after it ended whole would make its writes a second time over what
//! has changed since. A member's second look, begun again after one byte of side A's other
//! slot changed, would copy that byte into its own slot and might be cut before it
//! answers: the first try's clear answers stand, the round is recorded, and two instances
//! of five are wrong alike, which repair cannot put right. So a look begins by reading the
//! last copy it writes of its own answer for that look, the one for the last hart its
//! answers go to. If that copy decodes and is of this period, the look was made whole in
//! this period, and does nothing: no copy, no check, no answer. Otherwise it is made whole,
//! from its start. A look cut before its last answer leaves that copy of a period before,
//! so it is made again.

use sos_types::{First, Second, Tick, ANSWER_LEN};

/// Whether a look is to be made, or was made whole in this period already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum Once {
    /// Make the look, whole, from its start.
    Make,
    /// The look was made whole in this period: do nothing.
    Made,
}

/// Whether a first look is to be made in period `now`, from `last`, the last copy it
/// writes of its own first answer, as stored.
pub fn first(now: Tick, last: &[u8; ANSWER_LEN]) -> Once {
    made_in(now, First::decode(last).map(|answer| answer.tick()))
}

/// Whether a second look is to be made in period `now`, from `last`, the last copy it
/// writes of its own second answer, as stored.
pub fn second(now: Tick, last: &[u8; ANSWER_LEN]) -> Once {
    made_in(now, Second::decode(last).map(|answer| answer.tick()))
}

/// Made if an answer decoded and was made in `now`; to make otherwise.
fn made_in(now: Tick, made: Option<Tick>) -> Once {
    if made == Some(now) {
        Once::Made
    } else {
        Once::Make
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
    use sos_types::{Finding, Round, Verdict};

    fn verdicts() -> [Verdict; 3] {
        [
            Verdict::Clear {
                round: Round::new(4),
            },
            Verdict::Clear {
                round: Round::new(5),
            },
            Verdict::Found(Finding::RoundsDiffer),
        ]
    }

    #[test]
    fn an_answer_of_this_period_says_the_look_was_made() {
        let now = Tick::new(9);
        for verdict in verdicts() {
            assert_eq!(first(now, &First::new(now, verdict).encode()), Once::Made);
            assert_eq!(second(now, &Second::new(now, verdict).encode()), Once::Made);
        }
    }

    #[test]
    fn an_answer_of_any_other_period_says_make_it() {
        let now = Tick::new(9);
        for made in [Tick::BOOT, Tick::new(8), Tick::new(10)] {
            for verdict in verdicts() {
                assert_eq!(first(now, &First::new(made, verdict).encode()), Once::Make);
                assert_eq!(
                    second(now, &Second::new(made, verdict).encode()),
                    Once::Make
                );
            }
        }
    }

    #[test]
    fn bytes_that_are_no_answer_of_that_look_say_make_it() {
        let now = Tick::new(9);
        let clear = Verdict::Clear {
            round: Round::new(4),
        };
        assert_eq!(first(now, &[0; ANSWER_LEN]), Once::Make);
        assert_eq!(second(now, &[0xFF; ANSWER_LEN]), Once::Make);
        // A second answer of this period in a first answer's place, and the other way.
        assert_eq!(first(now, &Second::new(now, clear).encode()), Once::Make);
        assert_eq!(second(now, &First::new(now, clear).encode()), Once::Make);
    }
}
