//! The pages of one view, as memory another hart or program may change under the reader:
//! the only way in. `harts.md`, "No reference into the pages": the store lends no memory,
//! to read or to write; it hands out copies and answers.
//!
//! A [`Shared`] is made for one stretch of a machine's pages in one view, from where its
//! first byte lies and how long it is, wherever its maker needs the pages: the kernel at
//! boot and at every trap, a program at every piece. Making one is two sums and loads
//! nothing. It checks every place it is asked for: that it
//! begins on a word, lies wholly inside the stretch, and is as long as what it is asked
//! with. A place is an offset from the stretch's first byte and a length; it is never a
//! reference. A view's pages may be more than one stretch, and a stretch may hold memory
//! between its pages that is no page: so whoever makes a `Shared` asks it only for places
//! of its pages, which the length alone does not hold. Two places of a comparison or a copy
//! may lie in one stretch or in two. What it hands out is a copy in memory the reader owns,
//! an answer, or nothing: no method gives a reference into the pages, to read or to write.

use crate::machine::Atomic;
use crate::routine::{self, Seen, Thing};
use crate::way::{self, Way};
use crate::{Refused, WORD};
use core::marker::PhantomData;
use core::ptr::NonNull;

/// The pages of one view, each place checked. `Copy`: it is where the pages lie and how
/// long they are, and a copy of it is the same pages, checked the same way.
#[derive(Clone, Copy)]
pub struct Shared<'m> {
    /// The machine's loads and stores over the pages: in a build for the machine, its own
    /// and no other (`way`).
    machine: Way<'m>,
    /// How many bytes the pages are.
    length: usize,
    /// The memory the pages are, for as long as it lives: on the machine, for ever.
    memory: PhantomData<&'m [u64]>,
}

impl Shared<'static> {
    /// The stretch of pages whose first byte lies at `first` and which is `length` bytes
    /// long, in the view the caller runs in. `None` where `first` is not on a word, or the
    /// stretch would run past the last address.
    ///
    /// # Safety
    ///
    /// For as long as the program runs, every place the `Shared` and every copy of it is
    /// asked for must be:
    ///
    /// - a place of a page, in the `length` bytes from `first` on the machine's pages in
    ///   this view: a named thing, a page of a page table or a hart's kernel's code. A
    ///   stretch may span memory that is no place, a stack, the page below a kernel's stack,
    ///   or the places between its pages; the caller hands the `Shared` only to code that
    ///   asks it for places, which its length alone does not hold;
    /// - stored only through this crate's routines, by the machine's atomic word and atomic
    ///   byte, which reach each byte of a place at one width;
    /// - stored through them only while nothing reads or writes it otherwise. A place may
    ///   also be read otherwise: code is fetched and page tables walked by the machine, and
    ///   a program and the kernel read their own read-only data by plain loads. Those are
    ///   reads beside this crate's loads, and the caller holds that none of them is under
    ///   way while this crate stores to that place, on any hart.
    ///
    /// Where the view is through a page table that does not map a page for a load or a
    /// store, the machine ends whoever made it, so nothing goes on past it. In a view with
    /// translation off, the kernel's at boot, nothing faults: only the caller's asking for
    /// places keeps every load and store to them.
    pub unsafe fn at(first: usize, length: usize) -> Option<Shared<'static>> {
        if !first.is_multiple_of(WORD) {
            return None;
        }
        first.checked_add(length)?;
        let first = NonNull::new(core::ptr::with_exposed_provenance_mut::<u8>(first))?;
        Some(Shared {
            machine: way::machine(Atomic::over(first)),
            length,
            memory: PhantomData,
        })
    }
}

#[cfg(any(test, feature = "host"))]
impl<'m> Shared<'m> {
    /// Memory the host owns, for the tests on the host, as pages: `words`, every byte of
    /// them. Built only for tests, through the feature `host`, which only a
    /// `[dev-dependencies]` entry turns on: no build for the machine has it.
    pub fn over(words: &'m [core::sync::atomic::AtomicU64]) -> Shared<'m> {
        let first = NonNull::from(words).cast::<u8>();
        Shared {
            machine: way::machine(Atomic::over(first)),
            length: core::mem::size_of_val(words),
            memory: PhantomData,
        }
    }

    /// The tests' double of the machine, as pages: every byte of it, every load, store and
    /// request for order of the routines kept in it, and another writer's stores landed
    /// where it says. Built only for tests, as [`Shared::over`] is.
    pub fn recorded(double: &'m crate::double::Double) -> Shared<'m> {
        Shared {
            machine: Way::Double(double),
            length: double.length(),
            memory: PhantomData,
        }
    }
}

impl Shared<'_> {
    /// How many bytes the pages are.
    pub const fn length(&self) -> usize {
        self.length
    }

    /// The place of `length` bytes at `at`, checked: on a word, and inside the pages.
    fn check(&self, at: usize, length: usize) -> Result<usize, Refused> {
        if !at.is_multiple_of(WORD) {
            return Err(Refused::NotOnAWord);
        }
        match at.checked_add(length) {
            Some(end) if end <= self.length => Ok(at),
            _ => Err(Refused::Outside),
        }
    }

    /// The word at `at`, a thing of one word, loaded once.
    pub fn word(&self, at: usize) -> Result<[u8; WORD], Refused> {
        let at = self.check(at, WORD)?;
        Ok(routine::word(&self.machine, at))
    }

    /// Copies the small thing at `at`, as long as `into`, out into `into` twice, in order,
    /// and says whether the two agree. `into` holds the thing only where they do. A thing of
    /// one word is read once, by [`Shared::word`], and refused here.
    pub fn twice(&self, at: usize, into: &mut [u8]) -> Result<Seen, Refused> {
        if into.len() == WORD {
            return Err(Refused::OneWord);
        }
        let at = self.check(at, into.len())?;
        Ok(routine::twice(&self.machine, at, into))
    }

    /// The places of `length` bytes at `a` of these pages and at `b` of `other`, which may
    /// be these, each checked, and held apart: `Meet` where they share a byte, by where each
    /// lies in the view, so that two places of two stretches are held apart as two of one
    /// are. Both are inside their pages, which `at` held below the last address, so no sum
    /// overflows.
    fn apart(
        &self,
        a: usize,
        other: &Shared<'_>,
        b: usize,
        length: usize,
    ) -> Result<(usize, usize), Refused> {
        let a = self.check(a, length)?;
        let b = other.check(b, length)?;
        let (one, two) = (self.machine.address(a), other.machine.address(b));
        if one < two.saturating_add(length) && two < one.saturating_add(length) {
            return Err(Refused::Meet);
        }
        Ok((a, b))
    }

    /// Whether the place of `length` bytes at `a` of these pages and the one at `b` of
    /// `other`, which may be these, are equal, compared where they lie. A place is not
    /// compared with itself, nor with one it shares a byte with: those are refused, and
    /// nothing is loaded.
    pub fn equal(
        &self,
        a: usize,
        other: &Shared<'_>,
        b: usize,
        length: usize,
    ) -> Result<bool, Refused> {
        let (a, b) = self.apart(a, other, b, length)?;
        Ok(routine::equal(&self.machine, a, &other.machine, b, length))
    }

    /// Whether the place at `at`, as long as `bytes`, equals `bytes`, which the reader owns.
    pub fn equal_to(&self, at: usize, bytes: &[u8]) -> Result<bool, Refused> {
        let at = self.check(at, bytes.len())?;
        Ok(routine::equal_to(&self.machine, at, bytes))
    }

    /// Whether the large thing of `length` bytes at `at` begins with `start`, which the
    /// reader owns and which is no longer than a word nor than the thing.
    pub fn starts_with(&self, at: usize, length: usize, start: &[u8]) -> Result<bool, Refused> {
        if start.len() > WORD || length < WORD {
            return Err(Refused::NotItsLength);
        }
        let at = self.check(at, length)?;
        Ok(routine::starts_with(&self.machine, at, start))
    }

    /// Writes `bytes` at the place at `at`, which is their length, through the one write
    /// routine, asking for order as `thing` says. A refused write stores nothing.
    pub fn write(&self, at: usize, bytes: &[u8], thing: Thing) -> Result<(), Refused> {
        let at = self.check(at, bytes.len())?;
        routine::write(&self.machine, at, bytes, thing);
        Ok(())
    }

    /// Writes the thing of one word at `at`, `word`: one store of the whole word, and order
    /// asked after it, which a small thing and a large one alike ask of one store. It takes
    /// no [`Thing`], so a caller writing one word has no choice to make. A refused write
    /// stores nothing.
    pub fn write_word(&self, at: usize, word: [u8; WORD]) -> Result<(), Refused> {
        let at = self.check(at, WORD)?;
        routine::write_word(&self.machine, at, word);
        Ok(())
    }

    /// Copies the large thing of `length` bytes at `from` of these pages to the place at
    /// `to` of `target`, which may be these, where both lie, asking for order once when it
    /// is whole. Two places that share a byte are refused, and nothing is stored.
    pub fn copy(
        &self,
        from: usize,
        target: &Shared<'_>,
        to: usize,
        length: usize,
    ) -> Result<(), Refused> {
        let (from, to) = self.apart(from, target, to, length)?;
        routine::copy(&self.machine, from, &target.machine, to, length);
        Ok(())
    }
}
