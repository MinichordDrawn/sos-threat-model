//! A label of a program's slot. `programs.md`, "Everything stored for a program": the
//! program's value is one instance of two slots, each bytes and a label.

use super::bytes::{join, split};
use super::Round;
use crate::{Tick, LABEL_LEN, ROUND_LEN, TICK_LEN};

/// What follows the tag.
const BODY_LEN: usize = ROUND_LEN + TICK_LEN;

/// The tag of `Empty`: zero, as the kernel's, since a slot never written is all zero.
const EMPTY: u8 = 0x00;

/// The tag of a program's label for a round. At least four bits from every first byte of
/// either scope, from zero, `0xFF` and the pattern.
pub(crate) const LABEL: u8 = 0xCC;

/// What a program's slot is for: nothing yet, or a program's round and the period its
/// value was made in. Of the kernel's label's length, with a tag of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    /// The slot holds no value. Its bytes are all zero.
    Empty,
    /// The slot holds the program's value for a round.
    For {
        /// The program's round the value is for.
        round: Round,
        /// The period the value was made in.
        made: Tick,
    },
}

impl Label {
    /// Whether this label names `round`, whatever period it names: "labelled for the
    /// round". `Empty` names no round.
    pub const fn names(&self, round: Round) -> bool {
        match *self {
            Label::Empty => false,
            Label::For { round: own, .. } => own.get() == round.get(),
        }
    }

    /// This label's byte form. `Empty` is all zero bytes.
    pub fn encode(&self) -> [u8; LABEL_LEN] {
        match *self {
            Label::Empty => [EMPTY; LABEL_LEN],
            Label::For { round, made } => {
                let body: [u8; BODY_LEN] = join(round.encode(), made.encode());
                join([LABEL], body)
            }
        }
    }

    /// The label these bytes are, or `None` if they are not exactly one form of a
    /// program's label. All zero bytes are `Empty`, and nothing else is.
    pub fn decode(bytes: &[u8; LABEL_LEN]) -> Option<Label> {
        let (tag, body): ([u8; 1], [u8; BODY_LEN]) = split(*bytes);
        match tag {
            [EMPTY] => (body == [EMPTY; BODY_LEN]).then_some(Label::Empty),
            [LABEL] => {
                let (round, made) = split(body);
                Some(Label::For {
                    round: Round::decode(&round),
                    made: Tick::decode(&made),
                })
            }
            _ => None,
        }
    }
}
