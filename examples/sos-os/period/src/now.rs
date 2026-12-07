//! A period that runs: any period of the clock but period 0. `protocol.md`, "One period":
//! boot is period 0, and the periods that run are counted from 1; "Slots and labels": at
//! boot every answer, every vote and every stage's period hold period 0.
//!
//! Those zeros are safe only if no piece ever runs in period 0, where they would read as
//! this period's. So a piece that takes a period takes a [`Period`], and a `Period` cannot
//! be made of period 0. Whoever begins pieces makes one from the clock, and where the
//! clock says period 0 it has none, and begins no piece.

use sos_types::Tick;

/// A period that runs: a period of the clock, and never period 0.
///
/// Only [`Period::new`] makes one. Its field is private, so nothing outside this module
/// can write one down, of period 0 or any other:
///
/// ```compile_fail,E0451
/// use sos_period::Period;
/// use sos_types::Tick;
/// let boot = Period { tick: Tick::BOOT };
/// ```
///
/// and its twin, the same but for that one line, builds and runs:
///
/// ```
/// use sos_period::Period;
/// use sos_types::Tick;
/// let boot = Period::new(Tick::BOOT);
/// assert_eq!(boot, None);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Period {
    tick: Tick,
}

impl Period {
    /// The period `tick`, if it is one that runs; `None` for period 0, boot.
    pub const fn new(tick: Tick) -> Option<Period> {
        if tick.get() == Tick::BOOT.get() {
            None
        } else {
            Some(Period { tick })
        }
    }

    /// The period, as the clock counts it.
    pub const fn tick(self) -> Tick {
        self.tick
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
    fn period_0_is_no_period_that_runs() {
        assert_eq!(Period::new(Tick::BOOT), None);
        assert_eq!(Period::new(Tick::new(0)), None);
    }

    #[test]
    fn every_other_period_is_one_that_runs_and_gives_itself_back() {
        for tick in [1, 2, 7, u64::MAX] {
            let period = Period::new(Tick::new(tick)).unwrap();
            assert_eq!(period.tick(), Tick::new(tick));
        }
    }
}
