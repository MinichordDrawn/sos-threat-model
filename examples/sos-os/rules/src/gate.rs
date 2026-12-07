//! The gate: the permit that lets a hart work, made from the four first answers and the
//! hart's round number. `protocol.md`, "One period", step 2; `design.md`, "The types",
//! `Permit`, and "The checks", leave to work.
//!
//! A permit is not kept. Each time the kernel is entered in the work phase it reads its
//! own copies of the four first answers into an array of its own, reads its number, and
//! calls [`permit`]. The answers are taken as the stored bytes, and decoding them is part
//! of the rule. The permit borrows that array, so it dies with it.
//!
//! What a taker of a permit, such as the start of a doing or the copy of a stage into a
//! slot, is held to:
//!
//! - it takes the permit by value, so the permit is gone once it is used;
//! - it spends it with [`Permit::spend`], against the period, the hart and the round it
//!   is itself entered with;
//! - it does its work only on a yes, a [`Spent`], and for the round that gives.
//!
//! The type makes a spent permit gone, since [`Permit::spend`] takes it by value and it
//! cannot be copied, and it makes a permit die with the answers it was read from. A yes is
//! a [`Spent`], which only the spending makes and which cannot be copied either, so what
//! takes one, as the status's gate does for the send, takes a permit spent once. Nothing is
//! read from a permit: its period, hart and round are its spending's alone, so the round a
//! taker works on is the one its `Spent` gives, and there is none before it has spent
//! (`records/briefs/120`, item 2). That a taker's own signature takes a permit by value,
//! spends it against what it is entered with, and works only on a yes is for a reader of
//! the taker to hold it to.

use core::marker::PhantomData;

use sos_types::{Hart, Round, Tick, ANSWER_LEN, OBSERVERS};

use crate::read::{self, AnswerReason};

/// Leave to work in one period, on one hart, for one round.
///
/// Only [`permit`] makes one, and a taker uses it only through [`Permit::spend`]: the type
/// is public because a taker in another crate is handed one by [`permit`] or
/// [`permit_or_reason`], and `spend` is its one public way. Each
/// test below that must fail to compile has a twin beside it that must build, the same
/// but for one line, so that it cannot pass by failing for another reason.
///
/// Its fields are private, so nothing outside this module can write one down:
///
/// ```compile_fail,E0451
/// use core::marker::PhantomData;
/// use sos_rules::gate::{permit, Permit};
/// use sos_types::{First, Hart, Round, Tick, Verdict, OBSERVERS};
/// let (now, held) = (Tick::new(7), Round::new(12));
/// let first = [First::new(now, Verdict::Clear { round: held }).encode(); OBSERVERS];
/// let given: Permit<'_> = permit(now, Hart::H0, held, &first).unwrap();
/// let made = Permit { tick: now, hart: Hart::H0, round: held, answers: PhantomData };
/// assert!(made.spend(now, Hart::H0, held).is_some());
/// ```
///
/// and its twin, the same but for that one line, builds and runs:
///
/// ```
/// use core::marker::PhantomData;
/// use sos_rules::gate::{permit, Permit};
/// use sos_types::{First, Hart, Round, Tick, Verdict, OBSERVERS};
/// let (now, held) = (Tick::new(7), Round::new(12));
/// let first = [First::new(now, Verdict::Clear { round: held }).encode(); OBSERVERS];
/// let given: Permit<'_> = permit(now, Hart::H0, held, &first).unwrap();
/// let made = given;
/// assert!(made.spend(now, Hart::H0, held).is_some());
/// ```
///
/// It is not `Copy`, so one permit is not two. A second is asked for again:
///
/// ```compile_fail,E0382
/// use core::marker::PhantomData;
/// use sos_rules::gate::{permit, Permit};
/// use sos_types::{First, Hart, Round, Tick, Verdict, OBSERVERS};
/// let (now, held) = (Tick::new(7), Round::new(12));
/// let first = [First::new(now, Verdict::Clear { round: held }).encode(); OBSERVERS];
/// let given: Permit<'_> = permit(now, Hart::H0, held, &first).unwrap();
/// let (one, two) = (given, given);
/// assert!(one.spend(now, Hart::H0, held).is_some() && two.spend(now, Hart::H0, held).is_some());
/// ```
///
/// and its twin, the same but for that one line, builds and runs:
///
/// ```
/// use core::marker::PhantomData;
/// use sos_rules::gate::{permit, Permit};
/// use sos_types::{First, Hart, Round, Tick, Verdict, OBSERVERS};
/// let (now, held) = (Tick::new(7), Round::new(12));
/// let first = [First::new(now, Verdict::Clear { round: held }).encode(); OBSERVERS];
/// let given: Permit<'_> = permit(now, Hart::H0, held, &first).unwrap();
/// let (one, two) = (given, permit(now, Hart::H0, held, &first).unwrap());
/// assert!(one.spend(now, Hart::H0, held).is_some() && two.spend(now, Hart::H0, held).is_some());
/// ```
///
/// It is not `Clone`:
///
/// ```compile_fail,E0599
/// use core::marker::PhantomData;
/// use sos_rules::gate::{permit, Permit};
/// use sos_types::{First, Hart, Round, Tick, Verdict, OBSERVERS};
/// let (now, held) = (Tick::new(7), Round::new(12));
/// let first = [First::new(now, Verdict::Clear { round: held }).encode(); OBSERVERS];
/// let given: Permit<'_> = permit(now, Hart::H0, held, &first).unwrap();
/// let again = given.clone();
/// assert!(again.spend(now, Hart::H0, held).is_some());
/// ```
///
/// and its twin, the same but for that one line, builds and runs:
///
/// ```
/// use core::marker::PhantomData;
/// use sos_rules::gate::{permit, Permit};
/// use sos_types::{First, Hart, Round, Tick, Verdict, OBSERVERS};
/// let (now, held) = (Tick::new(7), Round::new(12));
/// let first = [First::new(now, Verdict::Clear { round: held }).encode(); OBSERVERS];
/// let given: Permit<'_> = permit(now, Hart::H0, held, &first).unwrap();
/// let again = given;
/// assert!(again.spend(now, Hart::H0, held).is_some());
/// ```
///
/// Nothing can be read from it: its period, hart and round are for [`Permit::spend`] alone,
/// so a taker has no round to work on but the one a [`Spent`] gives, and nothing to work
/// from before it has spent the permit (`records/briefs/116-handback.md`, trials b2 and b3).
/// A round read from the permit does not build:
///
/// ```compile_fail,E0599
/// use sos_rules::gate::{permit, Permit};
/// use sos_types::{First, Hart, Round, Tick, Verdict, OBSERVERS};
/// let (now, held) = (Tick::new(7), Round::new(12));
/// let first = [First::new(now, Verdict::Clear { round: held }).encode(); OBSERVERS];
/// let given: Permit<'_> = permit(now, Hart::H0, held, &first).unwrap();
/// let round = given.round();
/// assert_eq!(round, held);
/// ```
///
/// and its twin, the round read from the permit spent, builds and runs:
///
/// ```
/// use sos_rules::gate::{permit, Permit};
/// use sos_types::{First, Hart, Round, Tick, Verdict, OBSERVERS};
/// let (now, held) = (Tick::new(7), Round::new(12));
/// let first = [First::new(now, Verdict::Clear { round: held }).encode(); OBSERVERS];
/// let given: Permit<'_> = permit(now, Hart::H0, held, &first).unwrap();
/// let round = given.spend(now, Hart::H0, held).unwrap().round();
/// assert_eq!(round, held);
/// ```
///
/// It borrows the four first answers it was made from, so it cannot be kept past them:
///
/// ```compile_fail,E0597
/// use sos_rules::gate::{permit, Permit};
/// use sos_types::{First, Hart, Round, Tick, Verdict, OBSERVERS};
/// let (now, held) = (Tick::new(7), Round::new(12));
/// let kept: Option<Permit<'_>>;
/// {
///     let first = [First::new(now, Verdict::Clear { round: held }).encode(); OBSERVERS];
///     kept = permit(now, Hart::H0, held, &first);
/// }
/// assert!(kept.is_some_and(|given| given.spend(now, Hart::H0, held).is_some()));
/// ```
///
/// and its twin, with the answers read before the block and so still there, builds and
/// runs:
///
/// ```
/// use sos_rules::gate::{permit, Permit};
/// use sos_types::{First, Hart, Round, Tick, Verdict, OBSERVERS};
/// let (now, held) = (Tick::new(7), Round::new(12));
/// let kept: Option<Permit<'_>>;
/// let first = [First::new(now, Verdict::Clear { round: held }).encode(); OBSERVERS];
/// {
///     kept = permit(now, Hart::H0, held, &first);
/// }
/// assert!(kept.is_some_and(|given| given.spend(now, Hart::H0, held).is_some()));
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Permit<'a> {
    tick: Tick,
    hart: Hart,
    round: Round,
    /// The borrow of the four first answers the permit was made from. It holds no bytes:
    /// it is there so the permit cannot outlive them.
    answers: PhantomData<&'a [[u8; ANSWER_LEN]; OBSERVERS]>,
}

impl Permit<'_> {
    /// Spends the permit against the period, hart and round its taker is entered with: the
    /// leave it gives, a [`Spent`], if and only if the permit is for exactly those, and
    /// otherwise none. It takes the permit by value, so a permit is spent once.
    pub fn spend(self, now: Tick, hart: Hart, round: Round) -> Option<Spent> {
        (self.tick == now && self.hart == hart && self.round == round)
            .then_some(Spent { round: self.round })
    }
}

/// A permit spent with a yes: the leave a taker works under, for the round the permit was
/// for. A taker that hands its leave on, as the send hands it to the status
/// (`status::Gate::permitted`), hands this, so what it hands was spent, and spent against
/// what the taker was entered with (`records/briefs/107`).
///
/// Only [`Permit::spend`] makes one:
///
/// ```compile_fail,E0451
/// use sos_rules::gate::Spent;
/// use sos_types::Round;
/// let made = Spent { round: Round::new(12) };
/// ```
///
/// and it is neither `Copy` nor `Clone`, so one permit spent is handed on once:
///
/// ```compile_fail,E0382
/// use sos_rules::gate::Spent;
///
/// fn twice(spent: Spent) -> (Spent, Spent) {
///     (spent, spent)
/// }
/// ```
///
/// ```compile_fail,E0599
/// use sos_rules::gate::Spent;
///
/// fn kept(spent: &Spent) -> Spent {
///     spent.clone()
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Spent {
    round: Round,
}

impl Spent {
    /// The round the permit spent was for: the one its taker holds.
    pub const fn round(&self) -> Round {
        self.round
    }
}

/// Why a hart has no permit: the reason the four first answers name no one round, or that
/// the round all four are clear for is not the one the hart holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The four first answers name no one round, for this reason.
    Answer(AnswerReason),
    /// All four are clear for `round`, which the hart does not hold.
    NotHeld {
        /// The round the four first answers are clear for.
        round: Round,
        /// The round the hart holds.
        held: Round,
    },
}

/// A permit for `hart` to work in period `now` on round `held`, read from the hart's own
/// copies of the four first answers.
///
/// There is one if and only if all four decode as first answers, are for `now`, are clear
/// for one same round, and that round is `held`. Anything else is no permit. It is
/// [`permit_or_reason`]'s permit, and nothing else.
pub fn permit(
    now: Tick,
    hart: Hart,
    held: Round,
    first: &[[u8; ANSWER_LEN]; OBSERVERS],
) -> Option<Permit<'_>> {
    permit_or_reason(now, hart, held, first).ok()
}

/// The one function that gives the permit or the reason (`edge.md`, "The send"): the four
/// first answers read in observer order by `read::firsts`, and failing a reason there, a
/// permit for `hart` in `now` if the round they are clear for is `held`, and otherwise that
/// they are clear for a round the hart does not hold, with both rounds.
pub fn permit_or_reason(
    now: Tick,
    hart: Hart,
    held: Round,
    first: &[[u8; ANSWER_LEN]; OBSERVERS],
) -> Result<Permit<'_>, Reason> {
    let round = read::firsts(now, first).map_err(Reason::Answer)?;
    if round != held {
        return Err(Reason::NotHeld { round, held });
    }
    Ok(Permit {
        tick: now,
        hart,
        round,
        answers: PhantomData,
    })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::read::refused::{
        made, one_place, periods_one_bit_off, rounds_one_bit_off, Kind, GRANTED,
    };
    use crate::read::tests::{bytes, every_four, said};
    use crate::vote::vote;
    use sos_types::{Say, Vote};

    /// Four first answers made in `now`, clear for `round`.
    fn granted(now: Tick, round: Round) -> [[u8; ANSWER_LEN]; OBSERVERS] {
        [made(Kind::First, now, Some(round)); OBSERVERS]
    }

    /// Every set of four first answers the tests try from one granted case: the granted
    /// four, each with one answer changed in each way of the list, and all four alike
    /// for a period or a round one bit off.
    fn tried(now: Tick, round: Round, mut each: impl FnMut(&str, [[u8; ANSWER_LEN]; OBSERVERS])) {
        each("granted", granted(now, round));
        for at in 0..OBSERVERS {
            for way in one_place(Kind::First, now, round) {
                let mut first = granted(now, round);
                first[at] = way.bytes;
                each(way.what, first);
            }
        }
        for tick in periods_one_bit_off(now) {
            each("all four in a period one bit off", granted(tick, round));
        }
        for other in rounds_one_bit_off(round) {
            each(
                "all four clear for a round one bit off",
                granted(now, other),
            );
        }
    }

    #[test]
    fn four_first_answers_clear_for_the_held_round_in_this_period_give_a_permit() {
        for (now, held) in GRANTED {
            let first = granted(now, held);
            for hart in Hart::ALL {
                let permit = permit(now, hart, held, &first).unwrap();
                assert_eq!((permit.tick, permit.hart, permit.round), (now, hart, held));
            }
        }
    }

    #[test]
    fn any_one_first_answer_that_is_not_clear_for_the_held_round_now_gives_no_permit() {
        for (now, held) in GRANTED {
            for at in 0..OBSERVERS {
                for way in one_place(Kind::First, now, held) {
                    let mut first = granted(now, held);
                    first[at] = way.bytes;
                    for hart in Hart::ALL {
                        assert_eq!(
                            permit(now, hart, held, &first),
                            None,
                            "{} (bit {:?}) at {at}, {hart:?}, from {now:?} {held:?}",
                            way.what,
                            way.bit
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn four_answers_alike_for_another_period_give_no_permit() {
        for (now, held) in GRANTED {
            for (bit, tick) in periods_one_bit_off(now).into_iter().enumerate() {
                let first = granted(tick, held);
                for hart in Hart::ALL {
                    assert_eq!(permit(now, hart, held, &first), None, "bit {bit}, {hart:?}");
                }
            }
        }
    }

    #[test]
    fn four_answers_clear_for_a_round_the_hart_does_not_hold_give_no_permit() {
        for (now, held) in GRANTED {
            let ends = [Round::ZERO, Round::new(u64::MAX)];
            let others = rounds_one_bit_off(held).into_iter().chain(ends);
            for other in others.filter(|other| *other != held) {
                let first = granted(now, other);
                for hart in Hart::ALL {
                    assert_eq!(permit(now, hart, held, &first), None, "{other:?}, {hart:?}");
                }
            }
        }
    }

    #[test]
    fn the_gate_and_the_vote_read_the_same_four_first_answers_alike() {
        for (now, round) in GRANTED {
            let second = [made(Kind::Second, now, Some(round)); OBSERVERS];
            let yes = Vote::new(now, Say::Yes { round });
            tried(now, round, |what, first| {
                let permitted = permit(now, Hart::H0, round, &first).is_some();
                let voted_yes = vote(now, &first, &second) == yes;
                assert_eq!(permitted, voted_yes, "{what}, from {now:?} {round:?}");
            });
        }
    }

    #[test]
    fn a_permit_spent_against_its_own_period_hart_and_round_says_yes() {
        for (now, held) in GRANTED {
            let first = granted(now, held);
            for hart in Hart::ALL {
                let given = permit(now, hart, held, &first).unwrap();
                let spent = given.spend(now, hart, held).unwrap();
                assert_eq!(spent.round(), held, "{hart:?}");
            }
        }
    }

    #[test]
    fn a_permit_spent_against_any_other_period_hart_or_round_says_no() {
        for (now, held) in GRANTED {
            let first = granted(now, held);
            for hart in Hart::ALL {
                for other in Hart::ALL.into_iter().filter(|other| *other != hart) {
                    let given = permit(now, hart, held, &first).unwrap();
                    assert_eq!(given.spend(now, other, held), None, "{hart:?} as {other:?}");
                }
                for (bit, tick) in periods_one_bit_off(now).into_iter().enumerate() {
                    let given = permit(now, hart, held, &first).unwrap();
                    let spent = given.spend(tick, hart, held);
                    assert_eq!(spent, None, "{hart:?}, period bit {bit}");
                }
                for (bit, round) in rounds_one_bit_off(held).into_iter().enumerate() {
                    let given = permit(now, hart, held, &first).unwrap();
                    let spent = given.spend(now, hart, round);
                    assert_eq!(spent, None, "{hart:?}, round bit {bit}");
                }
            }
        }
    }

    #[test]
    fn every_set_of_four_first_answers_and_a_held_round_give_one_permit_or_one_reason() {
        for (now, r) in GRANTED {
            let s = crate::read::tests::other(r);
            for states in every_four() {
                let first = states.map(|state| bytes(Kind::First, state, now, r));
                for held in [r, s] {
                    let want = said(states, r).map_err(Reason::Answer).and_then(|round| {
                        if round == held {
                            Ok(round)
                        } else {
                            Err(Reason::NotHeld { round, held })
                        }
                    });
                    for hart in Hart::ALL {
                        let got = permit_or_reason(now, hart, held, &first);
                        let got = got.map(|permit| {
                            assert_eq!((permit.tick, permit.hart), (now, hart));
                            permit.round
                        });
                        assert_eq!(got, want, "{states:?} held {held:?}, {hart:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_gate_s_permit_is_the_one_function_s_permit() {
        for (now, r) in GRANTED {
            for states in every_four() {
                let first = states.map(|state| bytes(Kind::First, state, now, r));
                let given = permit(now, Hart::H0, r, &first);
                let one = permit_or_reason(now, Hart::H0, r, &first).ok();
                assert_eq!(given, one, "{states:?}");
            }
        }
    }
}
