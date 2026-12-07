//! Whether every user program is in its pages, as boot and a begun kernel look: from the
//! pages themselves. `spaces.md`, "Code and page tables become real": the kernel as loaded
//! has every program already in its pages, and boot copies none. `harts.md`, "How it is
//! built, in order", step 5: the link lays the four kernels in their pages the same way,
//! and boot reads each of them whole where it lies, by `as_laid`, before it looks at the
//! programs.
//!
//! A look at a program's code, [`program`], compares its first half-word, where it lies,
//! with zeros the kernel owns: memory no image was put in begins with the half-word of
//! zeros, which is never an instruction. A domain's code is a large thing, its whole run of
//! pages, which is never copied out (`harts.md`, "No reference into the pages"). Nothing
//! here compares code with code: the members' first looks do.
//!
//! Boot looks at the eleven programs, the kernel's scope's six and the program's five
//! (`records/briefs/135`, decided 4), each where it lies in the machine's memory, by
//! [`in_pages`]: boot never turns translation on. The look takes the `as_laid::AsLaid` that
//! only boot's reading of the four kernels gives, which takes in turn what only boot's copy
//! to the references gives, so it comes after every table is built, every reference copied
//! and every kernel read as laid, and before anything after.
//!
//! What a look finds is a value only where all it looks at are there, and otherwise the
//! reason the kernel stops, naming the first that is not: [`InPages`], all four kernels
//! read as designed and all eleven programs in their pages, which boot's next step takes and
//! its lines say, and which only [`in_pages`] makes; and [`Entered`], every program a begun
//! kernel's hart enters, which its line takes, and which only [`entered`] makes. Neither is
//! `Copy` or `Clone`, so each is taken once.

use crate::as_laid::AsLaid;
use crate::images::USER_PROGRAMS;
use crate::mode::User;
use crate::stop::Why;
use core::fmt::{self, Write};
use sos_pages::pages::{starts_with, Pages};
use sos_pages::place::Place;
use sos_parts::domain::HART_KERNELS;
use sos_parts::fixed::{Fixed, Kind};
use sos_parts::map::Name;
use sos_parts::program::Name as ProgramName;
use sos_types::Hart;

/// How many bytes of the start of a code page are looked at: the first half-word, which
/// every instruction begins with, of the machine's or the compressed length alike.
pub const LOOKED: usize = 2;

/// The first half-word of a page no image was put in, which is never an instruction.
const ZEROS: [u8; LOOKED] = [0; LOOKED];

/// Why a program's code is not in its pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Absent {
    /// The memory gives the place no bytes in the view it was looked at in.
    Unread,
    /// Its first half-word is zeros: no image there.
    NoImage,
}

/// That all four harts' kernels are, where they lie, the kernel as designed for the hart
/// whose pages those are, which `as_laid::AsLaid` shows, and all eleven user programs are in
/// their pages: each user domain's code begins with an instruction. Made only by
/// [`in_pages`], and neither `Copy` nor `Clone`: boot's next step, its ask for order, takes it
/// once, and its lines say it.
///
/// None is made anywhere else:
///
/// ```compile_fail,E0423
/// let in_pages = sos_kernel::loaded::InPages(());
/// ```
///
/// and none is copied or cloned:
///
/// ```compile_fail,E0599
/// fn twice(in_pages: sos_kernel::loaded::InPages) -> [sos_kernel::loaded::InPages; 2] {
///     [in_pages.clone(), in_pages]
/// }
/// ```
#[derive(Debug)]
pub struct InPages(());

/// That every program a hart enters is in its pages, as its own kernel looked through its
/// own table. Made only by [`entered`], and neither `Copy` nor `Clone`: the begun kernel's
/// first wait, `order::FirstWait`, takes it once.
///
/// None is made anywhere else:
///
/// ```compile_fail,E0451
/// let entered = sos_kernel::loaded::Entered { hart: sos_types::Hart::H1 };
/// ```
#[derive(Debug)]
pub struct Entered {
    /// The hart whose programs they are.
    hart: Hart,
}

impl Entered {
    /// The hart whose programs they are.
    pub const fn hart(&self) -> Hart {
        self.hart
    }

    /// How many programs that hart enters, every one of them in its pages.
    pub fn programs(&self) -> usize {
        entered_by(self.hart)
    }
}

/// Whether the code at `place` begins with an instruction, its first half-word not zeros,
/// compared where it lies in `pages`.
fn begins(pages: &dyn Pages, place: Place) -> Result<(), Absent> {
    match starts_with(pages, place, &ZEROS) {
        Ok(false) => Ok(()),
        Ok(true) => Err(Absent::NoImage),
        Err(_) => Err(Absent::Unread),
    }
}

/// Whether `user`'s program is in its pages: its code begins with an instruction, compared
/// where it lies in `pages` at the start of its code's place: a user domain of the kernel's
/// scope's, or a piece of the program's, its code a thing of the program's.
pub fn program(pages: &dyn Pages, user: User) -> Result<(), Absent> {
    begins(pages, code_of(user).ok_or(Absent::Unread)?)
}

/// Where `user`'s code lies: its owner's code's place, or the program's piece's.
fn code_of(user: User) -> Option<Place> {
    match user {
        User::Program(piece) => piece
            .fixed()
            .find(|fixed| fixed.kind() == Kind::Code)
            .map(|code| Place::of_program(ProgramName::Fixed(code))),
        User::Observer(_) | User::Step(_) => {
            let code = Fixed::of(user.owner()?, Kind::Code)?;
            Some(Place::of(Name::Fixed(code)))
        }
    }
}

/// Whether all eleven user programs are in their pages, each looked at once in the order of
/// the user domains entered: why boot stops, naming the first that is not, if one is not.
fn programs(pages: &dyn Pages) -> Result<(), Why<'static>> {
    for user in User::all() {
        program(pages, user).map_err(|absent| Why::ProgramNotLaid { user, absent })?;
    }
    Ok(())
}

/// Boot's look at the eleven user programs, each where it lies in `pages`, the machine's own
/// addresses, once every kernel is read as laid, which `_as_laid` shows: an [`InPages`] if
/// all eleven are in their pages, and otherwise why boot stops, naming the first that is not.
///
/// It takes the `AsLaid` that only boot's reading of the four kernels gives, so it cannot
/// come before it, nor without it:
///
/// ```compile_fail,E0061
/// let pages = sos_pages::fake::Fake::filled(0);
/// let _ = sos_kernel::loaded::in_pages(&pages);
/// ```
pub fn in_pages(pages: &dyn Pages, _as_laid: AsLaid) -> Result<InPages, Why<'static>> {
    programs(pages)?;
    Ok(InPages(()))
}

/// Writes the two lines boot says of its looks: that all the user programs are in their
/// pages, and then that all the harts' kernels are, read whole where they lie as designed,
/// which `in_pages` shows.
pub fn lines(out: &mut impl Write, in_pages: &InPages) -> fmt::Result {
    let InPages(()) = in_pages;
    writeln!(
        out,
        "programs: {USER_PROGRAMS} of {USER_PROGRAMS} in their pages"
    )?;
    writeln!(
        out,
        "kernels: {HART_KERNELS} of {HART_KERNELS} in their pages, read whole as designed"
    )
}

/// The user programs `hart` enters: the observer it carries, each step it does, and each
/// piece of the program's it enters (`Domain::entered_by`).
fn of(hart: Hart) -> impl Iterator<Item = User> {
    User::all().filter(move |user| user.domain().entered_by() == Some(hart))
}

/// How many user programs `hart` enters: the observer it carries, each step it does, and
/// each piece of the program's it enters.
pub fn entered_by(hart: Hart) -> usize {
    of(hart).count()
}

/// A begun kernel's look at the programs its hart, `hart`, enters, through its own table:
/// an [`Entered`] if every one is in its pages, each looked at once, and otherwise why its
/// hart stops, naming the first that is not.
pub fn entered(pages: &dyn Pages, hart: Hart) -> Result<Entered, Why<'static>> {
    for user in of(hart) {
        program(pages, user).map_err(|absent| Why::ProgramNotLaid { user, absent })?;
    }
    Ok(Entered { hart })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
