//! Every laid image held to its built file. `records/briefs/69`, decided 1 to 4: boot copies
//! every real thing to its references only once it has held every image it was laid with to
//! the file its build laid. `harts.md`, "Boot", step 3, which this comes before.
//!
//! Boot is linked with fifteen images in its file, each in its domain's code pages, `images`:
//! the eleven user programs' code, each in its 16 pages, and the four harts' kernels, each in its
//! 128, instructions, read-only data and the zeros to the end among them. Boot's build works
//! out the [`number`] of each from the bytes it lays, the built file and zeros to the end of
//! the pages, and gives boot the fifteen as symbols of its link. [`hold`], a link of boot's chain
//! of types, works each out again from the pages as they lie in the machine's memory, which
//! boot lends it whole, by [`Lent`], and gives a [`Held`] only where all fifteen agree;
//! otherwise boot stops with a line that names the image and both numbers.
//!
//! It takes the `table::Built` that only building every page table gives, and only the copy
//! to the references takes what it gives, `references::copy`: so no reference is made of an
//! image boot has not held, and the hold cannot be left out. It says nothing of what an image
//! is, only that it is the one that was built: what a kernel is, its first code page as
//! designed and nothing past it that changes the machine, is `as_laid`'s reading, later in the
//! chain.
//!
//! A number is no defence against a change chosen to keep it; [`number`] says why. The types
//! hold the order of safe code alone: boot's own assembly and `unsafe`, which lend the pages
//! and give the fifteen numbers, are outside what they hold.

pub mod number;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
pub(crate) mod double;

use crate::images::{Image, Laid, IMAGES, LAID};
use crate::loaded::InPages;
use crate::stop::Why;
use crate::table::Built;
use core::fmt::{self, Write};

/// The images as they lie in the machine's memory, lent whole to be read in bulk: on the
/// machine, boot's own view of its pages, with translation off; on the host, the tests'.
pub trait Lent {
    /// Hands `work` every byte of `image`'s pages, from the first byte of its first page to
    /// the last of its last, as they lie, in order and all at once, and gives back what
    /// `work` gives; or `None` where they cannot be lent.
    fn with<R>(&self, image: &Image, work: impl FnOnce(&[u8]) -> R) -> Option<R>;
}

/// That every image boot was laid with is, where it lies, the one its build laid: its
/// number, worked out again from its pages, is the build's. What the copy to the references
/// takes. Made only by [`hold`], and neither `Copy` nor `Clone`.
///
/// None is made anywhere else:
///
/// ```compile_fail,E0423
/// let _ = sos_kernel::held::Held(());
/// ```
///
/// and none is copied or cloned:
///
/// ```compile_fail,E0599
/// fn twice(held: sos_kernel::held::Held) -> [sos_kernel::held::Held; 2] {
///     [held.clone(), held]
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Held(());

/// Boot's hold of every laid image, once every page table is built, which `_built` shows:
/// each image of `images::LAID`, in its order, its pages lent whole by `laid`, its
/// [`number`] worked out again and held to the number its build worked out, `numbers`, in
/// the same order. A [`Held`] where all fifteen agree, and otherwise why boot stops, naming the first
/// image that does not, the build's number and the one its pages give, or that they could not
/// be lent.
///
/// It takes the `Built` that only building every table gives, so it cannot come before it,
/// nor without it:
///
/// ```compile_fail,E0061
/// struct Nothing;
/// impl sos_kernel::held::Lent for Nothing {
///     fn with<R>(&self, _: &sos_kernel::images::Image, _: impl FnOnce(&[u8]) -> R) -> Option<R> {
///         None
///     }
/// }
/// let _ = sos_kernel::held::hold(&Nothing, &[0; sos_kernel::images::IMAGES]);
/// ```
pub fn hold(
    laid: &impl Lent,
    numbers: &[u64; IMAGES],
    _built: Built,
) -> Result<Held, Why<'static>> {
    for (image, built) in LAID.into_iter().zip(numbers) {
        let found = image
            .image()
            .and_then(|lying| laid.with(&lying, number::of));
        if found != Some(*built) {
            return Err(Why::ImageNotAsBuilt {
                image,
                built: *built,
                found,
            });
        }
    }
    Ok(Held(()))
}

/// The hold's value as where every image is as built: what the tests of boot's later steps
/// hand the copy to the references, where they lay no image. Built for the tests alone. The
/// hold is tested here, where it is made.
#[cfg(test)]
pub(crate) fn as_built(_built: Built) -> Held {
    Held(())
}

/// Writes the words of the line boot says of its hold, after the line that says the kernels
/// were read: that the fifteen images are as built. `in_pages` shows it: only the look at the
/// programs makes one, after boot's reading of the kernels, which takes what the copy to the
/// references gives, which takes what [`hold`] gives. It is boot's last line, and its
/// writer ends it: with the code that clears the screen, in place of a newline.
pub fn line(out: &mut impl Write, in_pages: &InPages) -> fmt::Result {
    let _: &InPages = in_pages;
    write!(
        out,
        "images: {IMAGES} of {IMAGES} as built, each held whole to its build's number"
    )
}

/// How boot's stop names `image`: its program's name and whose it is, a user domain's by its
/// number or a hart's kernel; or, for a program's place past the user domains, which there
/// is not, its number in the link.
pub fn name(out: &mut impl Write, image: Laid) -> fmt::Result {
    match (image, image.image()) {
        (Laid::Program(place), Some(Image { program, .. })) => {
            write!(out, "{program}, user domain {place}'s program")
        }
        (Laid::Kernel(hart), Some(Image { program, .. })) => {
            write!(out, "{program}, {hart:?}'s kernel")
        }
        (_, None) => write!(out, "image {}", image.number()),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
