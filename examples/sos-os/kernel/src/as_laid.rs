//! A hart's kernel read whole, as boot's build reads the built file and as boot reads it
//! where it lies in the machine's memory: one look at a kernel, the same two functions for
//! both. `records/briefs/63`, decided 4 and 5; `harts.md`, "The harts", how a hart begins;
//! "How it is built, in order", step 6.
//!
//! [`kernel`] is handed the words of a kernel's first run of code pages, its instructions,
//! in order from its first, as the machine reads them, and that hart's numbers. It reads its
//! first code page whole, by `built`'s reader, against the page as designed with those
//! numbers; then the rest of the run, by `past`'s look, for any instruction that changes
//! what the machine does under it. It reads each word once, and no word past the run: the
//! read-only data after it is never looked at, since no table maps it to run.
//!
//! Boot's build hands it the built file, with zeros past its end to the end of the run, as
//! boot's link lays it; boot hands it each kernel where it lies, by [`read`], a step of
//! boot's chain of types: it takes the `references::Referenced` that only boot's copy to the
//! references gives, and gives an [`AsLaid`], which the look at the programs takes, so that
//! it comes before boot asks for order and before any hart is started, and cannot be left
//! out. It takes the place of boot's look at a kernel's first half-word and at the word
//! that says its number and its complement: those are read here, with every other byte of
//! the page.
//!
//! Boot lends [`read`] each kernel's pages whole, by `held::Lent`, as it lends them to its
//! hold of every laid image, and the words of the run are taken from them in bulk, eight
//! bytes at a time, in order: the same words, read once each, as a word at a time through
//! `pages`' one read of a word, which made a call of `write`'s routines for every word
//! (`records/briefs/69`, decided 4).

use crate::built::{self, Unlike, READ};
use crate::harts::Carriers;
use crate::held::Lent;
use crate::hypervisor::Hypervisor;
use crate::images::Image;
use crate::past::{self, Past};
use crate::references::Referenced;
use crate::routine::Handed;
use crate::stop::Why;
use core::fmt;
use sos_pages::pages::Unread;
use sos_parts::domain::Domain;
use sos_parts::paged::WORD_LEN;
use sos_types::Hart;
use sos_write::Refused;

/// Why a kernel is not the kernel as designed, with `E` why a word of it could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrong<E> {
    /// Its first code page is not the page as designed with its hart's numbers: the first
    /// step that is not there.
    Page(Unlike),
    /// A word of its instructions was not there or not read, or past its first code page
    /// lies an instruction that changes what the machine does.
    Run(Past<E>),
}

/// Whether the kernel whose instructions `words` hands, from the first word of its image, is
/// the kernel as designed for the hart whose numbers are `handed`, on a machine that has
/// the hypervisor's registers or not: its first code page the page as designed, and nothing
/// past it in the run that changes what the machine does. Otherwise, why not.
pub fn kernel<E>(
    mut words: impl Iterator<Item = Result<[u8; WORD_LEN], E>>,
    handed: &Handed,
    hypervisor: Hypervisor,
) -> Result<(), Wrong<E>> {
    let mut page = [0; READ];
    let (page_words, _) = page.as_chunks_mut::<WORD_LEN>();
    for (k, into) in page_words.iter_mut().enumerate() {
        let at = k.saturating_mul(WORD_LEN);
        match words.next() {
            Some(Ok(word)) => *into = word,
            Some(Err(why)) => return Err(Wrong::Run(Past::Unread { at, why })),
            None => return Err(Wrong::Run(Past::Short { at })),
        }
    }
    built::read(&page, handed, hypervisor).map_err(Wrong::Page)?;
    past::look(words).map_err(Wrong::Run)
}

/// That all four harts' kernels are, where they lie in the machine's memory, the kernel as
/// designed for the hart whose pages those are. Made only by [`read`], and neither `Copy`
/// nor `Clone`: the look at the programs takes it once.
///
/// None is made anywhere else:
///
/// ```compile_fail,E0423
/// let as_laid = sos_kernel::as_laid::AsLaid(());
/// ```
#[derive(Debug)]
pub struct AsLaid(());

/// Boot's reading of the four harts' kernels, each where it lies, its code pages lent whole
/// by `laid`, at the machine's own addresses, by [`kernel`], with the numbers of the hart
/// whose pages those are, from `carriers`, the data of which hart carries which, on the
/// machine boot runs on, `hypervisor`; once every real thing is copied to its references,
/// which `_referenced` shows. An [`AsLaid`] if all four are as designed, and otherwise why
/// boot stops, naming the first kernel that is not, where, and what was found: a kernel whose
/// pages cannot be lent, at its first byte.
///
/// It takes the `Referenced` that only boot's copy gives, so it cannot come before every
/// table is built and every reference copied, nor without them:
///
/// ```compile_fail,E0061
/// struct Nothing;
/// impl sos_kernel::held::Lent for Nothing {
///     fn with<R>(&self, _: &sos_kernel::images::Image, _: impl FnOnce(&[u8]) -> R) -> Option<R> {
///         None
///     }
/// }
/// let carriers = sos_kernel::harts::CARRIERS;
/// let _ = sos_kernel::as_laid::read(&Nothing, &carriers, sos_kernel::hypervisor::MACHINE);
/// ```
pub fn read(
    laid: &impl Lent,
    carriers: &Carriers,
    hypervisor: Hypervisor,
    _referenced: Referenced,
) -> Result<AsLaid, Why<'static>> {
    for hart in Hart::ALL {
        let handed = Handed::of(carriers, hart).ok_or(Why::NoRoutine(hart))?;
        let not = |wrong| Why::KernelNotAsDesigned { hart, wrong };
        let unlent = not(Wrong::Run(Past::Unread {
            at: 0,
            why: Unreadable::NoPlace,
        }));
        let image = Image::of(Domain::HartKernel(hart)).ok_or(unlent)?;
        laid.with(&image, |pages| {
            // The first run of the code pages, its instructions: the look reads no word past
            // it, and a run lent short is found where it ends.
            let run = pages.get(..past::TO).unwrap_or(pages);
            let words = run.as_chunks::<WORD_LEN>().0.iter();
            kernel(words.map(|word| Ok(*word)), &handed, hypervisor)
        })
        .ok_or(unlent)?
        .map_err(not)?;
    }
    Ok(AsLaid(()))
}

/// The reading's value as where all four kernels are as designed: what the tests of boot's
/// later steps hand the look at the programs, where they run with a board's data, for whose
/// numbers no test keeps a kernel as designed. Built for the tests alone. The reading is
/// tested here, where it is made.
#[cfg(test)]
pub(crate) fn as_designed() -> AsLaid {
    AsLaid(())
}

impl<E: fmt::Debug> fmt::Display for Wrong<E> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Wrong::Page(unlike) => write!(out, "{unlike}"),
            Wrong::Run(past) => write!(out, "{past}"),
        }
    }
}

/// Why a word of a kernel where it lies could not be read, as boot reads it: the memory has
/// no bytes at the kernel's instructions, or `write`'s routines refused the read, for this
/// reason. The place is not kept: it is that kernel's instructions, which the hart and the
/// place in them beside it say, so the stop that holds this stays small.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unreadable {
    /// The memory has no bytes there.
    NoPlace,
    /// The routines of `write` refused the read, for this reason.
    Refused(Refused),
}

impl Unreadable {
    /// What `unread` says, less its place.
    pub fn of(unread: Unread) -> Unreadable {
        match unread {
            Unread::NoPlace(_) => Unreadable::NoPlace,
            Unread::Refused(_, refused) => Unreadable::Refused(refused),
        }
    }
}

/// Why a kernel is not as designed where it lies, as boot reads it.
pub type WrongAsLaid = Wrong<Unreadable>;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
