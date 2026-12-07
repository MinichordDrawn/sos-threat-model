//! A program's keys: the head of its stage. `programs.md`, "Keys": the kernel of the step's
//! hart takes the period's input from the three copies by the one taking, and writes that
//! taking, a count and sixteen bytes, in the head; the step reads the head by the one total
//! function a copy is read by, for which a count above sixteen is no keys.
//!
//! The head is an input copy's form without its period: [`head_of`] writes the first
//! [`HEAD_LEN`] bytes of `InputCopy::encode`, and [`keys_of`] reads them back by
//! `InputCopy::decode` itself, with a period put after them, so the head and a copy are read
//! by one function and cannot be read two ways.

use super::map::HEAD_LEN;
use crate::input::{Input, InputCopy, INPUT_LEN};
use sos_types::Tick;

/// The head that holds `input`: its count as a word, then its sixteen bytes.
pub fn head_of(input: &Input) -> [u8; HEAD_LEN] {
    let copy = InputCopy::new(input.count(), input.bytes(), Tick::BOOT).encode();
    let mut head = [0; HEAD_LEN];
    for (to, from) in head.iter_mut().zip(copy) {
        *to = from;
    }
    head
}

/// The keys a head holds, read by the one function a copy is read by: bytes that are no
/// copy's, a count above sixteen or a byte past the count that is not zero, are no keys.
/// Total: every head gives keys.
pub fn keys_of(head: &[u8; HEAD_LEN]) -> Input {
    let mut copy = [0; INPUT_LEN];
    for (to, from) in copy.iter_mut().zip(head) {
        *to = *from;
    }
    InputCopy::decode(&copy).map_or(Input::NONE, |copy| copy.input())
}
