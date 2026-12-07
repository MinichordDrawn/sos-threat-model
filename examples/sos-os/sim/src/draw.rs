//! A draw of faults from a kind's list by index, for a kind too large to run whole in the
//! time given. The draw is a small counter-based generator: the `n`th index drawn from a
//! seed is a function of the seed and `n` alone, so the same seed gives the same faults in
//! the same order whatever threads run them, and any fault drawn can be run again alone
//! from its index.

/// The `n`th number drawn from `seed`: the seed moved on `n` steps of the golden ratio's
/// word, then mixed, as SplitMix64 does.
pub fn number(seed: u64, n: u64) -> u64 {
    let mut z = seed.wrapping_add(n.wrapping_mul(GOLDEN));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The step of SplitMix64's state: the golden ratio as a word.
const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

/// The `n`th index drawn from `seed`, below `count`: the drawn number scaled to the count
/// by taking the high word of their product. `None` for a count of zero.
///
/// The high word of a 64-bit number times the count leans to some indexes by at most one
/// part in `2^64 / count`, which for the largest list here is less than one in a hundred
/// thousand. Nothing is left out for it.
pub fn index(seed: u64, n: u64, count: u64) -> Option<u64> {
    if count == 0 {
        return None;
    }
    let wide = u128::from(number(seed, n)).checked_mul(u128::from(count))?;
    u64::try_from(wide >> 64).ok()
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn the_same_seed_draws_the_same_numbers_and_another_seed_others() {
        let first: Vec<u64> = (0..1000).map(|n| number(7, n)).collect();
        let again: Vec<u64> = (0..1000).map(|n| number(7, n)).collect();
        let other: Vec<u64> = (0..1000).map(|n| number(8, n)).collect();
        assert_eq!(first, again);
        assert_ne!(first, other);
        let distinct: HashSet<u64> = first.iter().copied().collect();
        assert_eq!(distinct.len(), 1000);
    }

    #[test]
    fn an_index_drawn_is_below_its_count_and_reaches_every_one_of_a_small_count() {
        for count in [1, 2, 7, 198, 1 << 40] {
            for n in 0..2000 {
                assert!(index(3, n, count).unwrap() < count, "{count} {n}");
            }
        }
        let seen: HashSet<u64> = (0..2000).map(|n| index(3, n, 7).unwrap()).collect();
        assert_eq!(seen.len(), 7);
        assert_eq!(index(3, 0, 0), None);
    }

    #[test]
    fn the_generator_s_first_numbers_from_seed_zero_are_splitmix64_s() {
        // SplitMix64 from state 0: the first outputs, as its reference gives them.
        assert_eq!(number(0, 1), 0xE220_A839_7B1D_CDAF);
        assert_eq!(number(0, 2), 0x6E78_9E6A_A1B9_65F4);
    }
}
