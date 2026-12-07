//! A hart's vote for a program. `programs.md`, "The vote and the record": a hart votes yes
//! for the program only if every answer its gate reads was clear, the program's four second
//! answers were, the kernel's eight were, and its own side's slot of the kernel's value
//! says that this program is shown: the slot for the round the kernel's eight answers are
//! clear for, its label naming that round.
//!
//! The kernel's eight are read by the kernel's one reading, `crate::vote::reading`, and the
//! seven of the gate by the gate's, `read::seven`, so no copy is read two ways. What is shown
//! is read by the caller, from the slot of its side for the round the kernel's eight are
//! clear for, by `parts`' one function, and handed in as a [`Shown`].

use super::read::{self, AnswerReason};
use crate::vote as kernel;
use sos_types::program::{Round, Say, Vote};
use sos_types::{Tick, ANSWER_LEN, MEMBERS, OBSERVERS};

/// What a hart read of what is shown, from its own side's slot of the kernel's value for
/// the round the kernel's eight answers are clear for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    /// The slot is labelled for that round, its bytes are a value, and the value says this
    /// program is shown.
    This,
    /// Anything else: the kernel's eight are not clear, or the slot is not labelled for the
    /// round, or is not a value, or says another is shown.
    Not,
}

/// Why a hart's vote for a program is a no.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoteReason {
    /// The kernel's eight answers are not a yes, for this reason.
    Kernel(kernel::VoteReason),
    /// The seven answers of the gate name no one round, for this reason.
    Seven(AnswerReason),
    /// The program's four second answers name no one round, for this reason.
    Second(AnswerReason),
    /// The seven are clear for `first`, and the second answers for `second`.
    TwoRounds {
        /// The program's round of the gate's seven.
        first: Round,
        /// The program's round of the second answers.
        second: Round,
    },
    /// The program is not the one shown.
    NotShown,
}

/// The kernel's eight answers a hart holds: its four first answers and its four second.
pub type KernelEight<'a> = (
    &'a [[u8; ANSWER_LEN]; OBSERVERS],
    &'a [[u8; ANSWER_LEN]; OBSERVERS],
);

/// The eleven answers about a program a hart holds: its ring's four first answers, the OS
/// members' three and its ring's four second answers.
pub type Eleven<'a> = (
    &'a [[u8; ANSWER_LEN]; OBSERVERS],
    &'a [[u8; ANSWER_LEN]; MEMBERS],
    &'a [[u8; ANSWER_LEN]; OBSERVERS],
);

/// A hart's vote for a program in `now`: yes for the program's round all its answers are
/// clear for, by [`reading`], or no. Either way the vote is for `now`.
pub fn vote(now: Tick, kernel: KernelEight<'_>, program: Eleven<'_>, shown: Shown) -> Vote {
    let say = match reading(now, kernel, program, shown) {
        Ok(round) => Say::Yes { round },
        Err(_) => Say::No,
    };
    Vote::new(now, say)
}

/// The vote's reading: the kernel's eight, then the gate's seven, then the program's four
/// second answers, then that the seven and the four are clear for one round, then what is
/// shown. The program's round, or the first reason there is none.
pub fn reading(
    now: Tick,
    (kernel_first, kernel_second): KernelEight<'_>,
    (first, about, second): Eleven<'_>,
    shown: Shown,
) -> Result<Round, VoteReason> {
    kernel::reading(now, kernel_first, kernel_second).map_err(VoteReason::Kernel)?;
    let seven = read::seven(now, first, about).map_err(VoteReason::Seven)?;
    let four = read::seconds(now, second).map_err(VoteReason::Second)?;
    if seven != four {
        return Err(VoteReason::TwoRounds {
            first: seven,
            second: four,
        });
    }
    match shown {
        Shown::This => Ok(seven),
        Shown::Not => Err(VoteReason::NotShown),
    }
}
