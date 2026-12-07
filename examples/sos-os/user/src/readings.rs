//! Readings of the counter for the crate's tests: where a slice of a period begins, and its
//! first and last reading, by this build's clock. Built for the tests alone.

use sos_clock::{start_of, Slice, THIS_BUILD};
use sos_types::Tick;

/// The slice at `place` of a period.
fn nth(place: usize) -> Slice {
    Slice::every().nth(place).unwrap()
}

/// The first reading of the slice at `place` in `period`.
pub fn first(period: u64, place: usize) -> u64 {
    start_of(Tick::new(period)) + THIS_BUILD.start(nth(place))
}

/// The first and last reading of each slice of `period`, each with the slice's place.
pub fn edges(period: u64) -> impl Iterator<Item = (usize, u64)> {
    let start = start_of(Tick::new(period));
    Slice::every().zip(0..).flat_map(move |(slice, place)| {
        [
            (place, start + THIS_BUILD.start(slice)),
            (place, start + THIS_BUILD.end(slice) - 1),
        ]
    })
}
