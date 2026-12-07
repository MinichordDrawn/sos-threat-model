//! Stopping the machine at a quiet time in a slice: in the second half of the slice, or of
//! its second half where a hart begins an entry at its middle, with
//! every hart in its kernel's wait for the edge, or stopped for good (`stopped`). `harts.md`, "One period, on four harts":
//! the harts of a phase run their entries at once, a trap is taken some time after its
//! edge, a third of a slice at the most seen; and `records/briefs/79`, decided 1 and 4.
//!
//! At such a time every entry of the slice has begun and ended, and none of the next has
//! begun, so the machine's memory is the simulator's between the two. That is the one rule
//! by which the program finds a moment of the simulator's run on the machine. The machine
//! is let go on in steps of the host's time and stopped again, from below, until it is so;
//! the counter stops with the machine, so a stop costs the machine no time. A slice that
//! passes before the machine is found quiet in it is a failure, never passed over.

use crate::emulator::Emulator;
use crate::failure::Failure;
use crate::stopped::still;
use sos_clock::{Clock, Reading, Slice, SLICES};
use sos_period::Runs;
use sos_types::{Hart, Tick};

/// How far into a slice the machine is read, as a part of the slice's length: its second
/// half, from a half on.
const HALF: u64 = 2;

/// The step the machine is let go on by while a slice's entries have not ended, and past
/// the half when it is first let go on to a slice, as a part of the slice's length: a
/// twentieth.
const STEP: u64 = 20;

/// How many stops the program makes at most before it says the slice was missed: more than
/// a slice has steps, so only a machine whose counter does not move reaches it.
const TRIES: usize = 1000;

/// How far into `slice`, `long` counts long, the machine is read from: the second half of
/// the last part of the slice in which a hart begins an entry. That is the slice itself,
/// but where a hart runs two entries in its two halves, the program's first look on a
/// member's hart (`records/briefs/135`), it is the second half, begun at the slice's middle,
/// the first count past its first half; so a hart still waiting for the middle's trap is
/// given as long to take it as a hart is given to take an edge's.
fn from(slice: Slice, long: u64) -> u64 {
    let half = long.checked_div(HALF).unwrap_or(0);
    let halves = Hart::ALL
        .into_iter()
        .any(|hart| matches!(slice.runs(hart), Runs::Halves(..)));
    if !halves {
        return half;
    }
    let middle = long.div_ceil(HALF);
    let second = long.saturating_sub(middle);
    middle.saturating_add(second.checked_div(HALF).unwrap_or(0))
}

/// Stops `emulator`, which is stopped when it is handed over, at a quiet time in slice
/// `wanted`, counted as the clock counts slices from the counter's reset, by `clock`, the
/// one the kernel runs by, and gives the counter there.
pub fn quiet(emulator: &mut impl Emulator, clock: &Clock, wanted: u64) -> Result<u64, Failure> {
    let period = Tick::new(wanted.checked_div(SLICES).unwrap_or(0));
    let number = wanted.checked_rem(SLICES).unwrap_or(0);
    let Some(slice) = Slice::every().find(|slice| slice.get() == number) else {
        let counter = emulator.counter()?;
        return Err(Failure::Missed { wanted, counter });
    };
    let long = clock.end(slice).saturating_sub(clock.start(slice));
    let half = from(slice, long);
    let step = long.checked_div(STEP).unwrap_or(0);
    let aim = clock
        .start_of(period)
        .saturating_add(clock.start(slice))
        .saturating_add(half)
        .saturating_add(step);
    for _ in 0..TRIES {
        let counter = emulator.counter()?;
        let reading = Reading::from_counter(counter);
        let here = clock.at(reading).slices_before();
        if here > wanted {
            return Err(Failure::Missed { wanted, counter });
        }
        if here == wanted && clock.past_start(reading) >= half && still(&emulator.harts()?) {
            return Ok(counter);
        }
        let counts = if here < wanted {
            aim.saturating_sub(counter)
        } else {
            half.saturating_sub(clock.past_start(reading)).max(step)
        };
        emulator.go_on()?;
        emulator.pass(counts)?;
        emulator.stop()?;
    }
    let counter = emulator.counter()?;
    Err(Failure::Missed { wanted, counter })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::double::{slice_start, Double};
    use sos_clock::{SLICES, THIS_BUILD};

    /// How many counts slice `slice` of a period lasts, by this build's clock.
    fn long(slice: u64) -> u64 {
        slice_start(1, slice + 1) - slice_start(1, slice)
    }

    #[test]
    fn the_machine_is_stopped_in_the_second_half_of_the_slice_wanted_with_every_hart_waiting() {
        for (period, slice) in [(1, 0), (1, 4), (2, 7), (3, 9)] {
            let mut double = Double::new(1, None);
            let wanted = period * SLICES + slice;
            let counter = quiet(&mut double, &THIS_BUILD, wanted).unwrap();
            let start = slice_start(period, slice);
            assert!(
                counter >= start + long(slice) / 2,
                "{period} {slice}: {counter}"
            );
            assert!(counter < start + long(slice), "{period} {slice}: {counter}");
            assert!(still(&double.harts().unwrap()));
        }
    }

    /// `records/briefs/135`: in the program's first look a member's hart begins its second
    /// entry at the slice's middle, so the machine is read in the second half of that half,
    /// as it is read in the second half of a slice whose entries all begin at its edge: a
    /// hart still waiting for the middle's trap is not taken for one whose entries ended.
    #[test]
    fn a_slice_of_two_halves_is_read_in_the_second_half_of_its_second_half() {
        let halves = Slice::every()
            .filter(|slice| {
                sos_types::Hart::ALL
                    .into_iter()
                    .any(|hart| matches!(slice.runs(hart), sos_period::Runs::Halves(..)))
            })
            .map(Slice::get)
            .collect::<Vec<u64>>();
        assert_eq!(halves, [2]);
        for period in 1..4 {
            let mut double = Double::new(1, None);
            let counter = quiet(&mut double, &THIS_BUILD, period * SLICES + 2).unwrap();
            let start = slice_start(period, 2);
            assert!(counter >= start + long(2) * 3 / 4, "{period}: {counter}");
            assert!(counter < start + long(2), "{period}: {counter}");
        }
    }

    /// `records/briefs/141`, "What to build", 4: a machine handed over in the slice wanted
    /// before the part it is read from, every hart already waiting, is not quiet: it is let
    /// go on to the second half of the slice, and of the second half of a slice of two
    /// halves, before it is taken.
    #[test]
    fn a_machine_stopped_before_the_half_with_every_hart_waiting_is_not_quiet() {
        for (slice, from) in [(4, long(4) / 4), (2, long(2) * 5 / 8)] {
            let mut double = Double::new(1, None).done_after(0);
            let start = slice_start(1, slice);
            double.go_on().unwrap();
            double.pass(start + from).unwrap();
            double.stop().unwrap();
            assert_eq!(double.counter().unwrap(), start + from);
            assert!(still(&double.harts().unwrap()), "{slice}");
            let counter = quiet(&mut double, &THIS_BUILD, SLICES + slice).unwrap();
            let read_from = if slice == 2 {
                long(2) * 3 / 4
            } else {
                long(slice) / 2
            };
            assert!(counter >= start + read_from, "{slice}: {counter}");
            assert!(counter < start + long(slice), "{slice}: {counter}");
        }
    }

    #[test]
    fn a_slice_whose_entries_take_long_is_waited_out_in_steps_until_every_hart_waits() {
        let mut double = Double::new(1, None).done_after(9);
        let counter = quiet(&mut double, &THIS_BUILD, SLICES + 2).unwrap();
        assert!(counter >= slice_start(1, 2) + long(2) * 9 / 10, "{counter}");
        assert!(counter < slice_start(1, 3), "{counter}");
    }

    #[test]
    fn a_slice_already_past_is_missed_and_said() {
        let mut double = Double::new(1, None);
        quiet(&mut double, &THIS_BUILD, SLICES + 5).unwrap();
        assert!(matches!(
            quiet(&mut double, &THIS_BUILD, SLICES + 4),
            Err(Failure::Missed { wanted, counter })
                if wanted == SLICES + 4 && counter >= slice_start(1, 5)
        ));
    }

    #[test]
    fn a_slice_whose_entries_never_end_is_missed_and_said() {
        let mut double = Double::new(1, None).done_after(10);
        assert!(matches!(
            quiet(&mut double, &THIS_BUILD, SLICES + 1),
            Err(Failure::Missed { .. })
        ));
    }
}
