//! Bonk as a program of the system's table: its name, its step and its value at boot.
//! `records/briefs/141`, decided 8: Bonk's step is the state read, the keys of the head
//! taken, the state and its rows written; its value at boot is its start and the start's
//! rows. Nothing of how it plays is here: that is [`Bonk::next`] and [`Bonk::rows`].

use super::state::{Bonk, STATE_LEN};
use crate::input::Input;
use crate::program::map::STATE_LEN as ROOM;
use crate::program::value::Next;

/// Bonk's name, as the menu draws it.
pub const NAME: &[u8] = b"bonk";

/// Bonk's step: its state read from the first of the room's bytes, the period's keys taken
/// in their order, and its next state and rows given.
pub fn step(before: &[u8; ROOM], keys: &Input) -> Next {
    let mut own = [0; STATE_LEN];
    for (to, from) in own.iter_mut().zip(before) {
        *to = *from;
    }
    value(&Bonk::read(&own).next(keys))
}

/// Bonk's value at boot: its start, and the start's rows.
pub fn start() -> Next {
    value(&Bonk::START)
}

/// A state's value: its bytes and its rows.
fn value(bonk: &Bonk) -> Next {
    Next::new(&bonk.encode(), bonk.rows())
}
