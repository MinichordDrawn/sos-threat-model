//! The program of stage 6's first step: a counter. `records/briefs/130`, decided 7: its
//! state is two numbers, how many steps it has made and how many keys it has been handed;
//! its step adds one to the first and the head's count to the second. It steps only in a
//! period in which the kernel's value says it is shown (`records/briefs/138`), and so its
//! steps count those periods. `records/briefs/141`, decided 8: it draws its two numbers in
//! the first lower row and spaces in the rest. The machine's program is Bonk; the counter
//! stays in the simulator, for the runs that have it.
//!
//! A bare program has no rule and no `decode` that refuses (`programs.md`, "No rule for
//! the pattern"): every run of [`STATE_LEN`] bytes is a state it goes on from, the pattern
//! among them, and a number at its largest goes round to zero, a glitch of its own.

use super::value::Next;
use crate::input::Input;
use crate::screen::lower::{LowerCells, SPACES};
use crate::screen::row::Cell;
use crate::screen::COLUMNS;

/// The length of one of the counter's two numbers.
const WORD: usize = 8;

/// The length of the counter's state: the two numbers, and nothing else.
pub const STATE_LEN: usize = WORD + WORD;

/// The counter's name, as the menu draws it.
pub const NAME: &[u8] = b"counter";

/// The counter's state: how many steps it has made, and how many keys it has been handed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counter {
    steps: u64,
    keys: u64,
}

impl Counter {
    /// Its state at boot: no steps, no keys.
    pub const START: Counter = Counter::new(0, 0);

    /// The state of `steps` steps and `keys` keys.
    pub const fn new(steps: u64, keys: u64) -> Counter {
        Counter { steps, keys }
    }

    /// How many steps it has made.
    pub const fn steps(&self) -> u64 {
        self.steps
    }

    /// How many keys it has been handed.
    pub const fn keys(&self) -> u64 {
        self.keys
    }

    /// The state after a step handed `keys`: one step more, and the keys' count more.
    pub fn next(&self, keys: &Input) -> Counter {
        let count = u64::try_from(keys.count().get()).unwrap_or(0);
        Counter {
            steps: self.steps.wrapping_add(1),
            keys: self.keys.wrapping_add(count),
        }
    }

    /// The state these bytes are: total, every run of bytes is one.
    pub fn read(bytes: &[u8; STATE_LEN]) -> Counter {
        let [s0, s1, s2, s3, s4, s5, s6, s7, k0, k1, k2, k3, k4, k5, k6, k7] = *bytes;
        Counter {
            steps: u64::from_le_bytes([s0, s1, s2, s3, s4, s5, s6, s7]),
            keys: u64::from_le_bytes([k0, k1, k2, k3, k4, k5, k6, k7]),
        }
    }

    /// Its bytes: the steps, then the keys, each a word, little-endian.
    pub const fn encode(&self) -> [u8; STATE_LEN] {
        let [s0, s1, s2, s3, s4, s5, s6, s7] = self.steps.to_le_bytes();
        let [k0, k1, k2, k3, k4, k5, k6, k7] = self.keys.to_le_bytes();
        [
            s0, s1, s2, s3, s4, s5, s6, s7, k0, k1, k2, k3, k4, k5, k6, k7,
        ]
    }

    /// Its rows: the two numbers in the first lower row, each at twenty digits, and spaces
    /// in every other cell.
    pub fn rows(&self) -> LowerCells {
        let mut rows = SPACES;
        if let Some(first) = rows.first_mut() {
            let mut at = first.iter_mut();
            // Each byte takes the next cell; a byte past the row's end is dropped.
            let mut put = |text: &[u8]| {
                for byte in text {
                    if let Some(cell) = at.next() {
                        *cell = Cell::of(*byte);
                    }
                }
            };
            put(b"counter: steps ");
            put(&digits(self.steps));
            put(b", keys ");
            put(&digits(self.keys));
        }
        rows
    }

    /// Its next value as a program's: its state and its rows.
    pub fn value(&self) -> Next {
        Next::new(&self.encode(), self.rows())
    }
}

/// How many digits a number is drawn at: twenty, the most a 64-bit number has.
const DIGITS: usize = 20;

// The first row holds its words and both numbers.
const _: () = assert!(15 + DIGITS + 7 + DIGITS <= COLUMNS);

/// `number` at [`DIGITS`] digits, the first the highest, zeros before it.
fn digits(number: u64) -> [u8; DIGITS] {
    let mut shown = [b'0'; DIGITS];
    let mut left = number;
    for cell in shown.iter_mut().rev() {
        let digit = left.checked_rem(10).unwrap_or(0);
        *cell = b"0123456789"
            .get(usize::try_from(digit).unwrap_or(0))
            .copied()
            .unwrap_or(b'0');
        left = left.checked_div(10).unwrap_or(0);
    }
    shown
}

/// The counter's step: from its state before and the period's keys, its next state and its
/// rows. It keeps nothing between rounds and reads nothing else.
pub fn step(before: &[u8; super::map::STATE_LEN], keys: &Input) -> Next {
    let mut own = [0; STATE_LEN];
    for (to, from) in own.iter_mut().zip(before) {
        *to = *from;
    }
    Counter::read(&own).next(keys).value()
}

/// The counter's value at boot: its start, and the start's rows.
pub fn start() -> Next {
    Counter::START.value()
}
