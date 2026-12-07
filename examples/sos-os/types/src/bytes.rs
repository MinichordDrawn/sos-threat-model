//! Joining and splitting fixed-size byte arrays, for the byte forms. `design.md`, "The
//! types": nothing is sized at run time.
//!
//! The lengths are checked when the crate is compiled, so a byte form whose pieces do not
//! add up to its length does not build. That removes every bounds check and every
//! fallible conversion from encoding and decoding.

/// The `A` bytes of `head` followed by the `B` bytes of `tail`. `A + B` must be `N`.
pub(crate) fn join<const A: usize, const B: usize, const N: usize>(
    head: [u8; A],
    tail: [u8; B],
) -> [u8; N] {
    const { assert!(A + B == N, "the pieces do not add up to the whole") };
    let mut whole = [0; N];
    for (to, from) in whole.iter_mut().zip(head.into_iter().chain(tail)) {
        *to = from;
    }
    whole
}

/// The first `A` bytes of `whole`, and the `B` bytes after them. `A + B` must be `N`.
pub(crate) fn split<const A: usize, const B: usize, const N: usize>(
    whole: [u8; N],
) -> ([u8; A], [u8; B]) {
    const { assert!(A + B == N, "the pieces do not add up to the whole") };
    let mut head = [0; A];
    let mut tail = [0; B];
    for (to, from) in head.iter_mut().chain(tail.iter_mut()).zip(whole) {
        *to = from;
    }
    (head, tail)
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
    fn join_puts_the_first_array_before_the_second() {
        let joined: [u8; 5] = join([1, 2], [3, 4, 5]);
        assert_eq!(joined, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn split_takes_the_first_bytes_then_the_rest() {
        let (head, tail): ([u8; 2], [u8; 3]) = split([1, 2, 3, 4, 5]);
        assert_eq!(head, [1, 2]);
        assert_eq!(tail, [3, 4, 5]);
    }

    #[test]
    fn split_undoes_join() {
        let joined: [u8; 9] = join([9], [1, 2, 3, 4, 5, 6, 7, 8]);
        let (head, tail): ([u8; 1], [u8; 8]) = split(joined);
        assert_eq!(head, [9]);
        assert_eq!(tail, [1, 2, 3, 4, 5, 6, 7, 8]);
    }
}
