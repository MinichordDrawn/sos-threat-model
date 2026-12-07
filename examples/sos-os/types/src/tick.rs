//! The tick: a count of clock periods. `design.md`, "The types"; `protocol.md`, the top.

/// The length of a tick's byte form inside a label, an answer or a vote.
pub const TICK_LEN: usize = 8;

/// A count of clock periods, read from the clock. Boot is period 0. Stored in labels,
/// answers and votes, to say which period they are of.
///
/// It is its own type, so a tick cannot be passed where a round or a bare number is
/// wanted, and it has no arithmetic.
///
/// ```compile_fail,E0308
/// let round: sos_types::Round = sos_types::Tick::new(1);
/// ```
///
/// The same with the right type builds and runs:
///
/// ```
/// let tick: sos_types::Tick = sos_types::Tick::new(1);
/// assert_eq!(tick.get(), 1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tick(u64);

impl Tick {
    /// Period 0, the boot.
    pub const BOOT: Tick = Tick(0);

    /// The tick of this period number.
    pub const fn new(count: u64) -> Tick {
        Tick(count)
    }

    /// This tick's period number.
    pub const fn get(self) -> u64 {
        self.0
    }

    /// This tick's byte form, little-endian, as it sits inside a label, an answer or a
    /// vote.
    pub const fn encode(&self) -> [u8; TICK_LEN] {
        self.0.to_le_bytes()
    }

    /// The tick these bytes are. Never `None`: every word is a tick.
    pub const fn decode(bytes: &[u8; TICK_LEN]) -> Tick {
        Tick(u64::from_le_bytes(*bytes))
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
    use crate::check;

    #[test]
    fn a_tick_is_eight_bytes_little_endian() {
        assert_eq!(TICK_LEN, 8);
        assert_eq!(
            Tick::new(0x0102_0304_0506_0708).encode(),
            [8, 7, 6, 5, 4, 3, 2, 1]
        );
    }

    #[test]
    fn a_tick_has_one_byte_form() {
        let ticks = [
            Tick::BOOT,
            Tick::new(1),
            Tick::new(0x0102_0304_0506_0708),
            Tick::new(u64::MAX),
        ];
        check::byte_form(&ticks, Tick::encode, |b| Some(Tick::decode(b)));
    }

    #[test]
    fn every_word_is_a_tick() {
        check::fills(
            |b| Some(Tick::decode(b)),
            Some(Tick::BOOT),
            Some(Tick::new(u64::MAX)),
            Some(Tick::new(0xA5A5_A5A5_A5A5_A5A5)),
        );
    }

    #[test]
    fn a_tick_gives_back_its_count() {
        assert_eq!(Tick::BOOT.get(), 0);
        assert_eq!(Tick::new(9).get(), 9);
        assert_eq!(Tick::new(u64::MAX).get(), u64::MAX);
    }
}
