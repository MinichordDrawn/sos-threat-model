//! The counter: the number the kernel's part counts its rounds by. `simulator.md`, "The
//! system for the run"; `edge.md`, "Taking it": "the counter and its
//! complement as now".
//!
//! At stages 1 to 4 the counter was the kernel's part, whole. It is now one field of the
//! grown part, `kernel_part`, which stores it as its value and the value's complement, so
//! that neither the pattern, nor all zero, nor all `0xFF`, nor any value with one byte of the
//! counter changed, is a value.

/// The counter: a number that the step of the kernel's part makes one larger each round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counter(u64);

impl Counter {
    /// The counter holding `value`.
    pub const fn new(value: u64) -> Counter {
        Counter(value)
    }

    /// The counter's value.
    pub const fn get(self) -> u64 {
        self.0
    }

    /// The counter one larger, or `None` for the largest: refused, never wrapped.
    pub const fn next(self) -> Option<Counter> {
        match self.0.checked_add(1) {
            Some(value) => Some(Counter(value)),
            None => None,
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    #[test]
    fn the_counter_holds_its_value_and_its_next_is_one_larger_but_at_the_largest() {
        for value in [0, 1, 2, 0xA5A5_A5A5_A5A5_A5A5, u64::MAX - 1] {
            assert_eq!(Counter::new(value).get(), value);
            assert_eq!(Counter::new(value).next(), Some(Counter::new(value + 1)));
        }
        assert_eq!(Counter::new(u64::MAX).next(), None, "never wraps");
    }
}
