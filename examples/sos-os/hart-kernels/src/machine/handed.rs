//! Which hart this kernel is, and every number it uses, worked out as it is compiled, in one
//! place. `harts.md`, "The harts": the four kernels differ in one thing, which hart, and
//! everything else in which they differ follows from that, through `parts` and the data of
//! which hart carries which; how a hart begins: every number the routine uses is in its
//! instructions. `records/briefs/65`, decided 1: the machine a kernel hands the library
//! says which hart it is and carries that hart's numbers, made in one place from the one
//! constant.
//!
//! [`OWN`] is the library's `routine::Own::of`, said of the hart the kernel is built for,
//! `crate::HART`: which hart it is, its routine's numbers, where its own middle table lies
//! among them, and the words of the first tables of the user domains its hart enters and of
//! no other. [`HANDED`] is its numbers, and [`LAYOUT`] the library's
//! `hart_layout::HartLayout::of_hart` of its hart. Each is a `const fn`'s, so the compiler
//! works them out from the one thing this kernel's source says, which hart it is: no build
//! writes them, a kernel cannot be built with another hart's, and a hart whose numbers
//! cannot be worked out does not compile. Boot's build works the same numbers out on the
//! host and reads each built kernel's first code page against them, by the library's
//! `built`.
//!
//! And each machine this kernel hands the library, its acts' and its stop's, says which
//! hart it is here, by the library's `routine::Whose`: so the machine's own, `OWN`, is
//! named in this file alone, and no other file of the machine half names an `Own`.
//!
//! This is the one file of the machine half that names the hart, an `Own` or a `Handed`
//! (`records/briefs/71`, decided 2). That is held by a rule of spellings, the kernels'
//! build's `hart` rule: the language gives no structure that lets the library's makers of
//! the two be reached from this file alone, since the library is a package of its own,
//! whose public items every file of this package can name. The rule refuses, in every other
//! file, any path into another of the project's packages but those it lists, none of which
//! is or gives a hart, its number, an `Own` or a `Handed`, and the names themselves.

use super::acts::Machine;
use super::stopping::Stopping;
use sos_kernel::hart_layout::HartLayout;
use sos_kernel::routine::{Handed, Own, Whose};

/// This kernel's own: which hart it is and its numbers, from the one constant.
pub const OWN: Own = match Own::of(crate::HART) {
    Some(own) => own,
    None => panic!("the numbers of this hart's routine cannot be worked out"),
};

/// Every number this kernel's routine uses: its own hart's, [`OWN`]'s.
pub const HANDED: Handed = *OWN.handed();

/// Where this kernel is linked, and its places as linked: its own hart's, the same for all
/// four.
pub const LAYOUT: HartLayout = match HartLayout::of_hart(OWN.hart()) {
    Some(layout) => layout,
    None => panic!("where this hart's kernel is linked cannot be worked out"),
};

/// The machine of the library's order of acts is this kernel's.
impl Whose for Machine<'_> {
    fn own(&self) -> &Own {
        &OWN
    }
}

/// The machine of the library's stop is this kernel's.
impl Whose for Stopping {
    fn own(&self) -> &Own {
        &OWN
    }
}
