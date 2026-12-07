//! Where a program of the kernel's names `period`'s ways to run a piece: nowhere.
//! `spaces.md`, "Domains": the kernel runs nothing but its own pieces, by `run::Run`, the
//! library's, which names the one way in the one place, `runner`.
//!
//! The programs for the machine that use the library, boot and the four harts' kernels, and
//! the library for the machine, are packages of their own. So the one place is the library's alone, and each
//! program's build hands [`check`] every source file of its own, by its path from `src/`,
//! and refuses to build a program whose code names any of `period`'s four ways, in any
//! file, one called `run.rs` among them. A file of tests may name any, as in the library.
//! What counts as naming one is `runner`'s, written once there.
//!
//! It is a module of its own, and not a second function in `runner`, because the library's
//! build takes `runner.rs` in by its path, and a function of it that build does not call
//! would not build there.

use crate::runner::{is_tests, named, Misnamed, WAYS};

/// Holds `files`, every source file of one of the kernel's programs as its path from
/// `src/`, with `/` between folders, and its text, to naming none of `period`'s ways to run
/// a piece: the first file, not a file of tests, that names one is refused.
pub fn check<'a>(files: impl IntoIterator<Item = (&'a str, &'a str)>) -> Result<(), Misnamed<'a>> {
    for (file, text) in files {
        if is_tests(file) {
            continue;
        }
        if let Some(way) = WAYS.into_iter().find(|way| named(text, way) > 0) {
            return Err(Misnamed::Elsewhere { file, way });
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
mod tests;
