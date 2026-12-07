//! The pattern the kernel fills a stage with. `protocol.md`, "Slots and labels" and
//! "One period", the work phase.
//!
//! No part's value is the pattern, so a step that says it is done and wrote nothing
//! leaves bytes that do not decode.

/// The byte the kernel fills a stage with, throughout, before a step runs.
pub const PATTERN: u8 = 0xA5;

/// Whether these bytes are the pattern throughout. Zero bytes do not build: with nothing
/// in them they would be the pattern and a value at once.
///
/// ```compile_fail,E0080
/// sos_types::is_pattern::<0>(&[]);
/// ```
///
/// The same with one byte builds and runs:
///
/// ```
/// assert!(sos_types::is_pattern::<1>(&[sos_types::PATTERN]));
/// ```
pub fn is_pattern<const N: usize>(bytes: &[u8; N]) -> bool {
    const { assert!(N > 0, "zero bytes cannot be told from the pattern") };
    bytes.iter().all(|byte| *byte == PATTERN)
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
    fn the_pattern_is_the_byte_a5() {
        assert_eq!(PATTERN, 0xA5);
    }

    #[test]
    fn bytes_that_are_the_pattern_throughout_are_the_pattern() {
        assert!(is_pattern(&[0xA5; 1]));
        assert!(is_pattern(&[0xA5; 4096]));
    }

    #[test]
    fn one_other_byte_anywhere_is_not_the_pattern() {
        for at in 0..64 {
            for value in 0..=255_u8 {
                if value == 0xA5 {
                    continue;
                }
                let mut bytes = [0xA5; 64];
                bytes[at] = value;
                assert!(!is_pattern(&bytes), "{value:02x} at {at}");
            }
        }
        assert!(!is_pattern(&[0; 8]));
        assert!(!is_pattern(&[0xFF; 8]));
    }
}
