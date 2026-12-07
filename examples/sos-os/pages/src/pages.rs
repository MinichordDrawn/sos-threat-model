//! Memory as the pages, and every way a place in it is read, compared and written.
//! `spaces.md`, "Pages" and "A write that is cut part-way"; `harts.md`, "No reference into
//! the pages".
//!
//! [`Pages`] is memory laid out as the pages in one view: on the machine, the memory
//! itself, as the kernel or a user program reaches it; on the host, the tests' own. It lends
//! no memory. A view's pages are its stretches, one for each block that holds places, and
//! whoever has the memory makes `write`'s `Shared` for each from the stretch itself, by
//! [`Stretches::of`], so none can be handed for another. What it gives for a
//! place is a [`Lying`], which only [`Stretches::lying`] makes: the `Shared` of the place's
//! own stretch, and the place. So every offset any `Shared` is asked for is a place's, on a
//! page of the order in that stretch, and never what else lies in the stretch. That is no
//! reference into the pages: the routines of `write` are the only way to their bytes, and
//! every one of them checks the place again.
//! It gives a place to read to anyone, and to write only to [`put`] and [`copy`]: the
//! methods that give one to write take a [`Key`], which only this module makes. So every
//! write of a place is `put`'s or `copy`'s, through `write`, the one routine every write of
//! the machine goes through.
//!
//! A reader is handed copies and answers: [`word`], a thing of one word read once;
//! [`twice`], a small thing copied out twice to memory the reader owns, there or not; and
//! [`equal`], [`equal_to`] and [`starts_with`], comparisons where a large thing lies. Each
//! holds the place to its kind (`Place::thing`) before its length, and refuses a place of
//! the other kind, `Refused::NotItsKind`, before anything is loaded: a large thing is never
//! copied out, and a small one never compared. A place is never compared with itself, nor
//! with one it shares a byte with. Every thing that is compared is large on the machine, a
//! piece of code, a page table or a reference of one (`harts.md`, step 8), so there is no
//! comparison of two small things:
//!
//! ```compile_fail,E0432
//! use sos_pages::pages::equal_words;
//! ```
//!
//! [`copy`] writes one large place from another where both lie, the whole place in one
//! call, a word at a time: so a real thing, a run of pages, is copied back with nothing on a
//! stack. `spaces.md`, "Code and page tables become real". It asks the memory for the two
//! places only as an [`Apart`], which is made only where they share no byte: so no memory is
//! ever asked for two places that meet. A small place, from or to, is refused by its kind:
//! every thing copied is large.

use crate::apart::Apart;
use crate::place::{Each, Place, Stretch};
use sos_write::{Refused, Seen, Shared, Thing, WORD};

/// What only [`put`] and [`copy`] hold: the leave to ask [`Pages`] for a place to write.
/// Made only in this module, and used up by the asking.
pub struct Key(());

/// The pages of one view, as its stretches: `write`'s `Shared` for each block that holds
/// places, each from its block's first page that is not boot's, as [`View::first`] gives
/// it, and [`Stretch::length`] long.
///
/// `Shared`s alone make no `Stretches`, in any order:
///
/// ```compile_fail,E0599
/// use sos_pages::pages::Stretches;
/// use sos_pages::Shared;
///
/// fn the_other_order<'p>(users: Shared<'p>, stored: Shared<'p>) -> Stretches<'p> {
///     Stretches::new(stored, users)
/// }
/// ```
///
/// [`View::first`]: crate::place::View::first
#[derive(Clone, Copy)]
pub struct Stretches<'p>(Each<Shared<'p>>);

impl<'p> Stretches<'p> {
    /// The stretches, each made by `make` from the stretch it is for, in the order of
    /// [`Stretch::ALL`], or `None` where `make` makes any not. The one way to make them:
    /// each `Shared` is tied to its block by the stretch it is made from, and not by the
    /// order of arguments, so no two can be handed in another order.
    pub fn of(make: impl FnMut(Stretch) -> Option<Shared<'p>>) -> Option<Stretches<'p>> {
        Each::of(make).map(Stretches)
    }

    /// The `Shared` of `stretch`.
    const fn shared(&self, stretch: Stretch) -> Shared<'p> {
        *self.0.get(stretch)
    }

    /// Where `place` lies: in the `Shared` of its own stretch, at its span. The one way a
    /// [`Lying`] is made, so every offset a `Shared` is asked for is a place's in its own
    /// stretch. `None` for a place in no stretch, which no place is.
    pub const fn lying(&self, place: Place) -> Option<Lying<'p>> {
        match place.stretch() {
            Some(stretch) => Some(Lying {
                pages: self.shared(stretch),
                place,
            }),
            None => None,
        }
    }
}

/// Where a place lies: the stretch of one view it lies in, and the place. Made only by
/// [`Stretches::lying`]. Holds no reference into the pages: only the routines of `write`
/// reach their bytes.
#[derive(Clone, Copy)]
pub struct Lying<'p> {
    pages: Shared<'p>,
    place: Place,
}

impl Lying<'_> {
    /// The place's first byte, from where its stretch begins.
    const fn at(&self) -> usize {
        self.place.span().0
    }
}

/// Memory laid out as the pages, in one view.
pub trait Pages {
    /// Where `place` lies, to read, or `None` where the memory has no place for it.
    fn read(&self, place: Place) -> Option<Lying<'_>>;

    /// Where `place` lies, to write, or `None` where the memory has no place for it to
    /// write. It takes a [`Key`], so only [`put`] can ask for it.
    fn place(&mut self, place: Place, key: Key) -> Option<Lying<'_>>;

    /// Where the place `apart` reads from lies, to read, and where the place it writes lies,
    /// to write, or `None` where the memory has either not. The two share no byte: an
    /// [`Apart`] is made only for two places that do not meet. It takes a [`Key`], so only
    /// [`copy`] can ask for them.
    fn pair(&mut self, apart: Apart, key: Key) -> Option<(Lying<'_>, Lying<'_>)>;
}

/// Why [`put`] or [`copy`] wrote nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unput {
    /// The memory has no bytes at the place.
    NoPlace(Place),
    /// The routines of `write` refused the write.
    Refused(Place, Refused),
    /// The memory has no bytes at one of the two places of a copy to this place.
    NoPair(Place),
    /// The two places of a copy to this place meet: no memory was asked for them.
    Meet(Place),
}

/// Why a read or a comparison was not made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unread {
    /// The memory has no bytes at the place.
    NoPlace(Place),
    /// The routines of `write` refused it.
    Refused(Place, Refused),
}

/// Writes `bytes` at `place`, through `write`, the one routine every write goes through:
/// a word at a time, then a byte at a time, in rising order of address, asking the machine
/// for their order as the place is small or large. A write it refuses stores nothing, and
/// so do bytes not of the place's length.
pub fn put(pages: &mut dyn Pages, place: Place, bytes: &[u8]) -> Result<(), Unput> {
    if bytes.len() != place.length() {
        return Err(Unput::Refused(place, Refused::NotItsLength));
    }
    let to = pages.place(place, Key(())).ok_or(Unput::NoPlace(place))?;
    to.pages
        .write(to.at(), bytes, place.thing())
        .map_err(|refused| Unput::Refused(place, refused))
}

/// Writes the large place `from` at `to`, where both lie, both of one length: whole, a word
/// at a time, asking for order once when it is whole. Nothing holds its bytes between: one
/// word at a time is in a register. Every place that is copied is large: a piece of code, a
/// page table or a reference of one (`harts.md`, step 8: every one of them is real). A copy
/// whose places meet writes nothing, and the memory is not asked for them; so does one of a
/// small place, from or to, which is refused by its kind before its length is looked at,
/// one of two lengths, one whose places the memory does not both have, and one the routines
/// refuse.
pub fn copy(pages: &mut dyn Pages, from: Place, to: Place) -> Result<(), Unput> {
    let apart = Apart::of(from, to).ok_or(Unput::Meet(to))?;
    let length = to.length();
    if from.thing() != Thing::Large || to.thing() != Thing::Large {
        return Err(Unput::Refused(to, Refused::NotItsKind));
    }
    if from.length() != length {
        return Err(Unput::Refused(to, Refused::NotItsLength));
    }
    let (source, target) = pages.pair(apart, Key(())).ok_or(Unput::NoPair(to))?;
    source
        .pages
        .copy(source.at(), &target.pages, target.at(), length)
        .map_err(|refused| Unput::Refused(to, refused))
}

/// `NotItsKind` for `place` unless it is a `thing`.
fn of_kind(place: Place, thing: Thing) -> Result<(), Unread> {
    if place.thing() == thing {
        Ok(())
    } else {
        Err(Unread::Refused(place, Refused::NotItsKind))
    }
}

/// The thing of one word at `place`, read once. A large place is refused by its kind.
pub fn word(pages: &dyn Pages, place: Place) -> Result<[u8; WORD], Unread> {
    let at = pages.read(place).ok_or(Unread::NoPlace(place))?;
    of_kind(place, Thing::Small)?;
    if place.length() != WORD {
        return Err(Unread::Refused(place, Refused::NotItsLength));
    }
    at.pages
        .word(at.at())
        .map_err(|refused| Unread::Refused(place, refused))
}

/// The small thing at `place` copied out into `into`, as long as the place, twice: there,
/// or not there where the two copies differ.
pub fn twice(pages: &dyn Pages, place: Place, into: &mut [u8]) -> Result<Seen, Unread> {
    let at = pages.read(place).ok_or(Unread::NoPlace(place))?;
    of_kind(place, Thing::Small)?;
    if place.length() != into.len() {
        return Err(Unread::Refused(place, Refused::NotItsLength));
    }
    at.pages
        .twice(at.at(), into)
        .map_err(|refused| Unread::Refused(place, refused))
}

/// Whether the large places `a` and `b`, of one length, are equal, compared where they lie.
/// A small place is refused by its kind, and a place compared with itself, or with one it
/// shares a byte with, by the routines: nothing is loaded.
pub fn equal(pages: &dyn Pages, a: Place, b: Place) -> Result<bool, Unread> {
    let at_a = pages.read(a).ok_or(Unread::NoPlace(a))?;
    let at_b = pages.read(b).ok_or(Unread::NoPlace(b))?;
    of_kind(a, Thing::Large)?;
    of_kind(b, Thing::Large)?;
    if a.length() != b.length() {
        return Err(Unread::Refused(b, Refused::NotItsLength));
    }
    at_a.pages
        .equal(at_a.at(), &at_b.pages, at_b.at(), a.length())
        .map_err(|refused| Unread::Refused(b, refused))
}

/// Whether the large thing at `place` equals `bytes`, which the reader owns, compared where
/// the place lies. A small place is refused by its kind, and nothing is loaded.
pub fn equal_to(pages: &dyn Pages, place: Place, bytes: &[u8]) -> Result<bool, Unread> {
    let at = pages.read(place).ok_or(Unread::NoPlace(place))?;
    of_kind(place, Thing::Large)?;
    if place.length() != bytes.len() {
        return Err(Unread::Refused(place, Refused::NotItsLength));
    }
    at.pages
        .equal_to(at.at(), bytes)
        .map_err(|refused| Unread::Refused(place, refused))
}

/// Whether the large thing at `place` begins with `start`, which the reader owns and which
/// is no longer than a word. A small place is refused by its kind, and nothing is loaded.
pub fn starts_with(pages: &dyn Pages, place: Place, start: &[u8]) -> Result<bool, Unread> {
    let at = pages.read(place).ok_or(Unread::NoPlace(place))?;
    of_kind(place, Thing::Large)?;
    at.pages
        .starts_with(at.at(), place.length(), start)
        .map_err(|refused| Unread::Refused(place, refused))
}

/// The words of a hart's kernel's instructions, each read once, in order, from its first:
/// what [`words`] gives. Each is a copy, the word as it lies when read; a word refused ends
/// it, and nothing after it is read.
pub struct Words<'p> {
    /// Where the instructions lie.
    lying: Lying<'p>,
    /// Which place it is, to name in a refusal.
    place: Place,
    /// How many bytes into the instructions the next word lies.
    next: usize,
    /// Whether a word was refused, after which it gives none.
    ended: bool,
}

impl Iterator for Words<'_> {
    type Item = Result<[u8; WORD], Unread>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.ended || self.next >= self.place.length() {
            return None;
        }
        let at = self.lying.at().checked_add(self.next)?;
        self.next = self.next.saturating_add(WORD);
        let word = self.lying.pages.word(at).map_err(|refused| {
            self.ended = true;
            Unread::Refused(self.place, refused)
        });
        Some(word)
    }
}

/// The words of `place`, a hart's kernel's instructions, each read once, in order, from the
/// first, by `write`'s one read of a word: what the reader of a kernel as laid is handed
/// (`records/briefs/63`, decided 4). A kernel's code is written by nothing once boot is
/// loaded, so its words are read once each and not twice. Any other place is refused by its
/// kind, and nothing is loaded: no other large thing is read but where it lies.
pub fn words(pages: &dyn Pages, place: Place) -> Result<Words<'_>, Unread> {
    let lying = pages.read(place).ok_or(Unread::NoPlace(place))?;
    if !place.is_instructions() {
        return Err(Unread::Refused(place, Refused::NotItsKind));
    }
    Ok(Words {
        lying,
        place,
        next: 0,
        ended: false,
    })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
