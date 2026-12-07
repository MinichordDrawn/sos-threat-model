//! A vote for a program: what one hart read for it. `programs.md`, "The bare ring", the
//! vote and the record.

use super::bytes::{join, split};
use super::Round;
use crate::{Tick, ROUND_LEN, SAY_LEN, TICK_LEN, VOTE_LEN};

/// What follows a vote's tag.
const BODY_LEN: usize = SAY_LEN + TICK_LEN;

/// The tag of a program's vote. At least four bits from every first byte of either scope.
pub(crate) const VOTE: u8 = 0x33;

/// The tag of a yes, inside a vote: the kernel's.
const YES: u8 = 0x69;

/// The tag of a no, inside a vote: the kernel's.
const NO: u8 = 0x96;

/// What a hart's vote for a program says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Say {
    /// Every answer read was clear, and the program is the one shown: yes for this round
    /// of the program.
    Yes {
        /// The program's round its answers were clear for.
        round: Round,
    },
    /// Something read was not clear, or the program is not shown.
    No,
}

impl Say {
    /// This say's byte form. A no's word is zero.
    pub fn encode(&self) -> [u8; SAY_LEN] {
        match *self {
            Say::Yes { round } => join([YES], round.encode()),
            Say::No => join([NO], [0; ROUND_LEN]),
        }
    }

    /// The say these bytes are, or `None` if they are not exactly one say's form.
    pub fn decode(bytes: &[u8; SAY_LEN]) -> Option<Say> {
        let ([tag], word): ([u8; 1], [u8; ROUND_LEN]) = split(*bytes);
        match tag {
            YES => Some(Say::Yes {
                round: Round::decode(&word),
            }),
            NO => (word == [0; ROUND_LEN]).then_some(Say::No),
            _ => None,
        }
    }
}

/// One hart's vote for a program, in one period. Of the kernel's vote's length and shape,
/// its period last, with a tag of its own.
///
/// The kernel's vote cannot be handed where a program's is taken:
///
/// ```compile_fail,E0308
/// use sos_types::{program, Say, Tick, Vote};
/// fn wants(_: program::Vote) {}
/// wants(Vote::new(Tick::BOOT, Say::No));
/// ```
///
/// The same with the right type builds and runs:
///
/// ```
/// use sos_types::{program, Tick};
/// fn wants(_: program::Vote) {}
/// wants(program::Vote::new(Tick::BOOT, program::Say::No));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vote {
    say: Say,
    tick: Tick,
}

impl Vote {
    /// The vote made in period `tick`, saying `say`.
    pub const fn new(tick: Tick, say: Say) -> Vote {
        Vote { say, tick }
    }

    /// The period the vote was made in.
    pub const fn tick(&self) -> Tick {
        self.tick
    }

    /// What the vote says.
    pub const fn say(&self) -> Say {
        self.say
    }

    /// This vote's byte form.
    pub fn encode(&self) -> [u8; VOTE_LEN] {
        let body: [u8; BODY_LEN] = join(self.say.encode(), self.tick.encode());
        join([VOTE], body)
    }

    /// The vote these bytes are, or `None` if they are not exactly one form of a
    /// program's vote.
    pub fn decode(bytes: &[u8; VOTE_LEN]) -> Option<Vote> {
        let ([tag], body): ([u8; 1], [u8; BODY_LEN]) = split(*bytes);
        if tag != VOTE {
            return None;
        }
        let (say, tick) = split(body);
        Some(Vote::new(Tick::decode(&tick), Say::decode(&say)?))
    }
}
