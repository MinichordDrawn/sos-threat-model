//! An array of its count from a run of reads, with no heap. `design.md`, "What the system
//! controls", where state lives: a fixed table, no allocator. The counts in `types` and
//! the tables in `parts` give every run its count, and the array's type holds it.
//!
//! The array is first made whole of the run's first item, then each place is written over
//! from the run in order, so no place keeps the first item but the first. A run that is
//! short or long is `Count`, which the counts and tables never give. This removes the list
//! that collecting into an array went through, at the cost of the items being `Copy`.

use crate::Fault;

/// Every item, or the first stop among them, as an array of its count: `Count` if the run
/// has more or fewer than `N`.
pub(crate) fn every<T: Copy, E: From<Fault>, const N: usize>(
    items: impl IntoIterator<Item = Result<T, E>>,
) -> Result<[T; N], E> {
    let mut items = items.into_iter();
    let first = items.next().ok_or(Fault::Count)??;
    let mut all = [first; N];
    for place in all.iter_mut().skip(1) {
        *place = items.next().ok_or(Fault::Count)??;
    }
    match items.next() {
        Some(_) => Err(Fault::Count.into()),
        None => Ok(all),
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

    fn ok(items: &[u8]) -> impl Iterator<Item = Result<u8, Fault>> + '_ {
        items.iter().map(|item| Ok(*item))
    }

    #[test]
    fn a_run_of_its_count_is_the_array_in_order() {
        assert_eq!(every::<u8, Fault, 4>(ok(&[1, 2, 3, 4])), Ok([1, 2, 3, 4]));
        assert_eq!(every::<u8, Fault, 1>(ok(&[9])), Ok([9]));
    }

    #[test]
    fn a_run_short_or_long_is_count() {
        assert_eq!(every::<u8, Fault, 4>(ok(&[1, 2, 3])), Err(Fault::Count));
        assert_eq!(every::<u8, Fault, 4>(ok(&[])), Err(Fault::Count));
        assert_eq!(
            every::<u8, Fault, 4>(ok(&[1, 2, 3, 4, 5])),
            Err(Fault::Count)
        );
    }

    #[test]
    fn the_first_stop_in_the_run_is_given_back() {
        let run = [Ok(1), Err(Fault::NoFixed), Err(Fault::Count), Ok(4)];
        assert_eq!(every::<u8, Fault, 4>(run), Err(Fault::NoFixed));
        let run = [Err(Fault::NoFixed), Ok(2), Ok(3), Ok(4)];
        assert_eq!(every::<u8, Fault, 4>(run), Err(Fault::NoFixed));
    }
}
