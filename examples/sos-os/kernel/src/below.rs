//! The page below boot's stack, laid with a pattern as boot's first act on its stack and held
//! to it as boot's last act before it leaves. `harts.md`, "The harts": boot runs with
//! translation off from its first instruction to its last, so no page below its stack can
//! stop a stack that outgrows its pages, as a kernel's does under its own table; this is how
//! boot notices one that has written there (`records/briefs/95`).
//!
//! Boot reaches the page through [`Below`], at the machine's own address. `lay` writes the
//! pattern to every byte of it; `held` reads every byte back and gives the first that is
//! not the pattern, where and what it is, as the reason boot stops. Where each comes in boot
//! is held by the chain of types boot's steps are, `started`: `started::lay_below` takes the
//! one value the firmware hands boot, so it is boot's first step and comes once; and only
//! `started::held_below`, which holds the page, gives what boot's leaving takes.
//!
//! A stack that outgrows its pages and writes the page below shows here. One that moves past
//! the page in one frame and writes nothing on it does not: boot's stack is long enough that
//! its deepest run, in either build, leaves most of it unused (`parts`' `BOOT_STACK_PAGES`).

use crate::stop::Why;
use sos_parts::page::PAGE_LEN;

/// The byte every byte of the page is laid with: half its bits set, alternating, so neither
/// zero, which memory holds before boot, nor all ones.
pub const PATTERN: u8 = 0xA5;

/// The page below boot's stack, as boot reaches it, a byte at a time: the machine's memory
/// in boot, an array in the tests.
pub trait Below {
    /// Writes `byte` at place `at` of the page. A place at or past the page's length is
    /// written nowhere.
    fn put(&mut self, at: usize, byte: u8);

    /// The byte at place `at` of the page. A place at or past the page's length is read
    /// nowhere, and gives `None`.
    fn get(&self, at: usize) -> Option<u8>;
}

/// Writes the pattern to every byte of the page.
pub(crate) fn lay(below: &mut impl Below) {
    for at in 0..PAGE_LEN {
        below.put(at, PATTERN);
    }
}

/// Whether every byte of the page is still the pattern; and otherwise the reason boot stops:
/// the first place that is not, and what it holds.
pub(crate) fn held(below: &impl Below) -> Result<(), Why<'static>> {
    for at in 0..PAGE_LEN {
        match below.get(at) {
            Some(PATTERN) => {}
            found => return Err(Why::StackPastItsPages { at, found }),
        }
    }
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
pub(crate) mod tests;
