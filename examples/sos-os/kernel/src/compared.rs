//! Each hart's kernel's code and page table compared by the members as real things, over
//! memory as boot leaves it: tests alone, built for the host. `protocol.md`, "Everything that
//! is stored", the rows "A hart's kernel code and page table" (checked at the first look by
//! each member against its reference, put right never from inside) and "A reference" (put
//! right by its member when the other two agree); `harts.md`, step 8 of "How it is built,
//! in order": all twenty named things are real.
//!
//! Nothing here is code of the kernel's: the members' looks and repair are `period`'s, run
//! over `pages`' store, and the kernel's part is boot's, which lays the four kernels, builds
//! their tables and copies all twenty things to the references. The tests are in a file of
//! tests of their own, which alone may run whole periods entry by entry (`runner`).

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
