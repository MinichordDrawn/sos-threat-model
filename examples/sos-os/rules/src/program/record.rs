//! The record for a program, by the kernel's scope's rule. `programs.md`, "The vote and the
//! record": a hart sets its round number for the program by the kernel's scope's rule, on
//! the votes for the program.
//!
//! The rule is said once, in `crate::record`, over the kernel's votes. A program's vote is
//! a type of its own with a tag of its own, so [`reading`] hands the rule each of the four
//! as the kernel's vote that says the same: of the same period, a yes for the same number or
//! a no; and bytes that are no program's vote as bytes that are no vote. Its answer comes
//! back as a program's. The rule cannot be said a second way for a program. A round crosses
//! only by `program::Round`'s `as_kernel` and `of_kernel`, as in `numbers`.

use crate::record as rule;
use sos_types::program::{Round, Say, Vote};
use sos_types::{Hart, HARTS, VOTE_LEN};

/// Bytes that are no vote of the kernel's: what a program's vote that is not there is handed
/// to the rule as. All zero is no vote: its tag is none.
const NOT_A_VOTE: [u8; VOTE_LEN] = [0; VOTE_LEN];

/// One program's vote as the kernel's vote that says the same, for the rule.
fn as_kernel(bytes: &[u8; VOTE_LEN]) -> [u8; VOTE_LEN] {
    let Some(vote) = Vote::decode(bytes) else {
        return NOT_A_VOTE;
    };
    let say = match vote.say() {
        Say::Yes { round } => sos_types::Say::Yes {
            round: round.as_kernel(),
        },
        Say::No => sos_types::Say::No,
    };
    sos_types::Vote::new(vote.tick(), say).encode()
}

/// Why four votes for a program name no one round: the rule's reason, its rounds a
/// program's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VotesReason {
    /// This hart's vote is not there.
    NotThere(Hart),
    /// This hart's vote is of another period.
    OtherPeriod(Hart),
    /// This hart's vote is a no.
    No(Hart),
    /// This hart's vote is a yes for `round`, and H0's for another.
    OtherRound {
        /// The hart.
        hart: Hart,
        /// The program's round its yes is for.
        round: Round,
        /// The program's round H0's yes is for.
        h0: Round,
    },
}

/// The record's reading of a hart's four votes for a program in `now`: `record::reading`.
pub fn reading(
    now: sos_types::Tick,
    votes: &[[u8; VOTE_LEN]; HARTS],
) -> Result<Round, VotesReason> {
    let round = Round::of_kernel;
    rule::reading(now, &votes.each_ref().map(as_kernel))
        .map(round)
        .map_err(|reason| match reason {
            rule::VotesReason::NotThere(hart) => VotesReason::NotThere(hart),
            rule::VotesReason::OtherPeriod(hart) => VotesReason::OtherPeriod(hart),
            rule::VotesReason::No(hart) => VotesReason::No(hart),
            rule::VotesReason::OtherRound {
                hart,
                round: yes,
                h0,
            } => VotesReason::OtherRound {
                hart,
                round: round(yes),
                h0: round(h0),
            },
        })
}

/// The program's round the hart is to set from its four votes for it in `now`, or `None`:
/// `record::record`, the next round of the one all four say yes for.
pub fn record(now: sos_types::Tick, votes: &[[u8; VOTE_LEN]; HARTS]) -> Option<Round> {
    rule::record(now, &votes.each_ref().map(as_kernel)).map(Round::of_kernel)
}
