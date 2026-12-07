//! Joining and splitting fixed-size byte arrays, for a program's byte forms: the crate's
//! `bytes`, said again for a program's types alone.
//!
//! Why again: a second user of the crate's two functions changes how the compiler builds
//! the kernel's types that use them, and the kernel's images with them (`records/briefs/130`,
//! decided 2). Said here, the kernel's are compiled as they were, now that a program is in
//! the machine's images too (`records/briefs/133`). The lengths are checked when compiled.

/// The `A` bytes of `head` followed by the `B` bytes of `tail`. `A + B` must be `N`.
pub(super) fn join<const A: usize, const B: usize, const N: usize>(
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
pub(super) fn split<const A: usize, const B: usize, const N: usize>(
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
