//! The gate for a program: the permit that lets a hart do a program's work. `programs.md`,
//! "The bare ring", the gate: a permit for a program is a type of its own, made at that
//! entry from what the hart reads for itself, the kernel's permit for the kernel's round,
//! and the four first answers of the program's ring and the three of the OS's members about
//! it, each of this period, clear, and for the round the hart holds for that program.
//!
//! The kernel's permit is taken by value and spent here, against the period, the hart and
//! the kernel's round the hart holds, so a program's permit is made only of a kernel's
//! permit that said yes. A program's permit is held to what a kernel's is: not `Copy`, not
//! `Clone`, nothing read from it but by spending it, and it borrows the answers it was made
//! from. A yes is a [`Spent`], which only spending makes.

use core::marker::PhantomData;

use super::read::{self, AnswerReason};
use crate::gate as kernel;
use sos_types::program::Round;
use sos_types::{Hart, Tick, ANSWER_LEN, MEMBERS, OBSERVERS};

/// Leave to do a program's work in one period, on one hart, for one round of the program.
///
/// Only [`permit_or_reason`] makes one. Its fields are private:
///
/// ```compile_fail,E0451
/// use core::marker::PhantomData;
/// use sos_rules::program::gate::Permit;
/// use sos_types::{program, Hart, Tick};
/// let made = Permit { tick: Tick::new(7), hart: Hart::H2, round: program::Round::new(1), answers: PhantomData };
/// ```
///
/// It is not `Clone`, so one permit is not two:
///
/// ```compile_fail,E0599
/// use sos_rules::program::gate::Permit;
/// fn twice(permit: &Permit<'_>) -> Permit<'static> {
///     permit.clone()
/// }
/// ```
///
/// A kernel's permit cannot be handed where a program's is taken:
///
/// ```compile_fail,E0308
/// use sos_rules::{gate, program};
/// use sos_types::{First, Hart, Round, Tick, Verdict, OBSERVERS};
/// fn takes(_: program::gate::Permit<'_>) {}
/// let (now, held) = (Tick::new(7), Round::new(12));
/// let first = [First::new(now, Verdict::Clear { round: held }).encode(); OBSERVERS];
/// takes(gate::permit(now, Hart::H0, held, &first).unwrap());
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Permit<'a> {
    tick: Tick,
    hart: Hart,
    round: Round,
    /// The borrow of the answers the permit was made from. It holds no bytes.
    answers: PhantomData<Answers<'a>>,
}

/// The answers a program's permit is made from and borrows: its ring's four first answers
/// and the OS members' three.
type Answers<'a> = (
    &'a [[u8; ANSWER_LEN]; OBSERVERS],
    &'a [[u8; ANSWER_LEN]; MEMBERS],
);

impl Permit<'_> {
    /// Spends the permit against the period, hart and program's round its taker is entered
    /// with: a [`Spent`] if and only if it is for exactly those. Taken by value, so a
    /// permit is spent once.
    pub fn spend(self, now: Tick, hart: Hart, round: Round) -> Option<Spent> {
        (self.tick == now && self.hart == hart && self.round == round)
            .then_some(Spent { round: self.round })
    }
}

/// A program's permit spent with a yes: the leave a taker works under, for the program's
/// round. Only [`Permit::spend`] makes one, and it is neither `Copy` nor `Clone`.
#[derive(Debug, PartialEq, Eq)]
pub struct Spent {
    round: Round,
}

impl Spent {
    /// The program's round the permit spent was for.
    pub const fn round(&self) -> Round {
        self.round
    }
}

/// Why a hart has no permit for a program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The kernel's permit, spent against this period, this hart and the kernel's round it
    /// holds, said no.
    Kernel,
    /// The seven answers about the program name no one round, for this reason.
    Answer(AnswerReason),
    /// All seven are clear for `round`, which the hart does not hold for the program.
    NotHeld {
        /// The program's round the seven are clear for.
        round: Round,
        /// The program's round the hart holds.
        held: Round,
    },
}

/// A permit for `hart` to do a program's work in `now` on the program's round `held`, made
/// of the kernel's permit `kernel`, spent here against `now`, `hart` and the kernel's round
/// the hart holds, `kernel_held`; and of the hart's own copies of the four first answers of
/// the program's ring, `first`, and the three of the OS's members, `about`. Or the reason
/// there is none.
pub fn permit_or_reason<'a>(
    kernel: kernel::Permit<'_>,
    now: Tick,
    hart: Hart,
    kernel_held: sos_types::Round,
    held: Round,
    first: &'a [[u8; ANSWER_LEN]; OBSERVERS],
    about: &'a [[u8; ANSWER_LEN]; MEMBERS],
) -> Result<Permit<'a>, Reason> {
    kernel.spend(now, hart, kernel_held).ok_or(Reason::Kernel)?;
    let round = read::seven(now, first, about).map_err(Reason::Answer)?;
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

/// [`permit_or_reason`]'s permit, and nothing else.
pub fn permit<'a>(
    kernel: kernel::Permit<'_>,
    now: Tick,
    hart: Hart,
    kernel_held: sos_types::Round,
    held: Round,
    first: &'a [[u8; ANSWER_LEN]; OBSERVERS],
    about: &'a [[u8; ANSWER_LEN]; MEMBERS],
) -> Option<Permit<'a>> {
    permit_or_reason(kernel, now, hart, kernel_held, held, first, about).ok()
}
