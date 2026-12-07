//! The answers about a program: its ring's first and second, and the OS members' about it.
//! `programs.md`, "The bare ring": each answers in the program's scope, clear for the
//! program's round or what it found.
//!
//! Each has the kernel's answer's length and shape, a tag, a verdict, then the period, low
//! byte first, so a write cut part-way names the new period only once the rest is whole.
//! Each tag is its own, so no answer's bytes, of either scope, decode as another kind.

use super::bytes::{join, split};
use super::{Finding, Round};
use crate::{Tick, ANSWER_LEN, FINDING_LEN, ROUND_LEN, TICK_LEN, VERDICT_LEN};

/// What follows an answer's tag.
const BODY_LEN: usize = VERDICT_LEN + TICK_LEN;

/// What is left of a verdict's word after a finding.
const FINDING_PAD: usize = ROUND_LEN - FINDING_LEN;

/// The tag of a clear verdict, inside an answer: the kernel's.
const CLEAR: u8 = 0x69;

/// The tag of a verdict that found something, inside an answer: the kernel's.
const FOUND: u8 = 0x96;

/// The tag of a program's first answer.
pub(crate) const FIRST: u8 = 0x5A;

/// The tag of a program's second answer.
pub(crate) const SECOND: u8 = 0x66;

/// The tag of an OS member's answer about a program.
pub(crate) const ABOUT: u8 = 0x99;

/// What a look in a program's scope says: clear for a program's round, or what it found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Nothing was found, for this round of the program.
    Clear {
        /// The program's round the look was made for.
        round: Round,
    },
    /// Something was found.
    Found(Finding),
}

impl Verdict {
    /// This verdict's byte form: a tag and a word, the round or the finding and zeros.
    pub fn encode(&self) -> [u8; VERDICT_LEN] {
        match *self {
            Verdict::Clear { round } => join([CLEAR], round.encode()),
            Verdict::Found(finding) => {
                let word: [u8; ROUND_LEN] = join(finding.encode(), [0; FINDING_PAD]);
                join([FOUND], word)
            }
        }
    }

    /// The verdict these bytes are, or `None` if they are not exactly one verdict's form.
    pub fn decode(bytes: &[u8; VERDICT_LEN]) -> Option<Verdict> {
        let ([tag], word): ([u8; 1], [u8; ROUND_LEN]) = split(*bytes);
        match tag {
            CLEAR => Some(Verdict::Clear {
                round: Round::decode(&word),
            }),
            FOUND => {
                let (finding, pad): ([u8; FINDING_LEN], [u8; FINDING_PAD]) = split(word);
                if pad == [0; FINDING_PAD] {
                    Finding::decode(&finding).map(Verdict::Found)
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}

/// Writes out one answer type about a program. The three have one shape and are three
/// types, so one cannot be passed where another is wanted, and each tag is its own.
macro_rules! answer {
    ($(#[$doc:meta])* $name:ident, $tag:expr) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $name {
            verdict: Verdict,
            tick: Tick,
        }

        impl $name {
            /// The answer made in period `tick`, saying `verdict`.
            pub const fn new(tick: Tick, verdict: Verdict) -> $name {
                $name { verdict, tick }
            }

            /// The period the answer was made in.
            pub const fn tick(&self) -> Tick {
                self.tick
            }

            /// What the answer says.
            pub const fn verdict(&self) -> Verdict {
                self.verdict
            }

            /// This answer's byte form.
            pub fn encode(&self) -> [u8; ANSWER_LEN] {
                let body: [u8; BODY_LEN] = join(self.verdict.encode(), self.tick.encode());
                join([$tag], body)
            }

            /// The answer these bytes are, or `None` if they are not exactly one form of
            /// this kind of answer.
            pub fn decode(bytes: &[u8; ANSWER_LEN]) -> Option<$name> {
                let ([tag], body): ([u8; 1], [u8; BODY_LEN]) = split(*bytes);
                if tag != $tag {
                    return None;
                }
                let (verdict, tick) = split(body);
                Some($name::new(Tick::decode(&tick), Verdict::decode(&verdict)?))
            }
        }
    };
}

answer!(
    /// The first answer of an observer of a program's ring, for one period: the program's
    /// round numbers and the label of the slot for the round.
    ///
    /// The kernel's first answer cannot be handed where a program's is taken:
    ///
    /// ```compile_fail,E0308
    /// use sos_types::{program, Round, Tick, Verdict};
    /// fn wants(_: program::First) {}
    /// wants(sos_types::First::new(Tick::BOOT, Verdict::Clear { round: Round::ZERO }));
    /// ```
    ///
    /// The same with the right type builds and runs:
    ///
    /// ```
    /// use sos_types::{program, Tick};
    /// fn wants(_: program::First) {}
    /// let clear = program::Verdict::Clear { round: program::Round::ZERO };
    /// wants(program::First::new(Tick::BOOT, clear));
    /// ```
    First,
    FIRST
);

answer!(
    /// The second answer of an observer of a program's ring, for one period: the
    /// program's round numbers again and the label of the other slot.
    Second,
    SECOND
);

answer!(
    /// An OS member's answer about a program, for one period: the program's code and page
    /// tables against the member's references, and its references against those of the
    /// member it checks. It is of the program's scope and names the round the member's
    /// own hart holds for the program (`programs.md`, "The bare ring").
    About,
    ABOUT
);
