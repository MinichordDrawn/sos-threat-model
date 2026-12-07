//! A look about a program is made once in a period, as the kernel's: it begins by reading
//! the last copy it writes of its own answer, and does nothing if that is of this period.
//! `programs.md`, "The bare ring": the OS member's entry for a program "is held to once in a
//! period by the last copy of that answer, as a look is"; `crate::once`, whose [`Once`] this
//! gives.

use crate::once::Once;
use sos_types::program::{About, First, Second};
use sos_types::{Tick, ANSWER_LEN};

/// Whether a first look of a program's ring is to be made in `now`, from the last copy it
/// writes of its own first answer.
pub fn first(now: Tick, last: &[u8; ANSWER_LEN]) -> Once {
    made_in(now, First::decode(last).map(|answer| answer.tick()))
}

/// Whether a second look of a program's ring is to be made in `now`.
pub fn second(now: Tick, last: &[u8; ANSWER_LEN]) -> Once {
    made_in(now, Second::decode(last).map(|answer| answer.tick()))
}

/// Whether an OS member's entry for a program is to be made in `now`.
pub fn about(now: Tick, last: &[u8; ANSWER_LEN]) -> Once {
    made_in(now, About::decode(last).map(|answer| answer.tick()))
}

/// Made, if the last copy was made in `now`.
fn made_in(now: Tick, made: Option<Tick>) -> Once {
    if made == Some(now) {
        Once::Made
    } else {
        Once::Make
    }
}
