//! Memory laid out as the pages, for the tests on the host. Built for the tests alone: this
//! crate's, and other crates' through the feature `fake`, which only their
//! `[dev-dependencies]` turn on.
//!
//! It keeps every stretch a view's places lie in, one for each block that holds places,
//! each every byte from its block's first page that is not boot's to the end of its last,
//! as the machine's memory has them, as the machine's atomic words: so a place on a run of
//! pages, a real thing's or a member's reference of one, is one run of bytes here as there,
//! and the crate's own routines reach it through `write`'s `Shared`, made over these words
//! for each stretch, exactly as they reach the machine's memory. That is some megabytes, more than a
//! test's stack holds, so it is kept on the heap of the test's process, which only a build
//! for the tests on the host has: the crate itself has no heap, and the machine's build
//! never has this module.
//!
//! A test reads and changes a name by hand through [`Kept::name`] and [`Kept::edit`], which
//! copy it out and put it back through the same `Shared`: so no test holds a reference into
//! these pages either.
//!
//! [`Fake`] and [`Tables`] are one type, named twice for the tests that use each: every
//! domain's page table is kept whole, as everything else is.

extern crate alloc;

use crate::apart::Apart;
use crate::pages::{Key, Lying, Pages, Stretches};
use crate::place::{Each, Place, Stretch};
use alloc::vec::Vec;
use core::fmt;
use core::sync::atomic::{AtomicU64, Ordering};
use sos_parts::map::Name;
use sos_parts::page::{Page, PAGE_LEN};
use sos_parts::paged::WORD_LEN;
#[cfg(test)]
use sos_parts::program::Fixed as ProgramFixed;
use sos_parts::program::Name as ProgramName;
use sos_write::{Shared, Thing};

/// Memory laid out as the pages, every byte of each stretch, as atomic words.
pub struct Kept {
    /// Each stretch's words.
    words: Each<Vec<AtomicU64>>,
}

/// Memory laid out as the pages: the name the tests of the store use.
pub type Fake = Kept;

/// Memory laid out as the pages: the name the tests of building page tables use.
pub type Tables = Kept;

/// `stretch`'s words, every byte `byte`.
fn words_of(stretch: Stretch, byte: u8) -> Vec<AtomicU64> {
    let word = u64::from_ne_bytes([byte; WORD_LEN]);
    let words = stretch.length().div_ceil(WORD_LEN);
    (0..words).map(|_| AtomicU64::new(word)).collect()
}

/// The bytes from `start` to `end` of `words`, copied out from the words that hold them, or
/// none past them.
fn span_of(words: &[AtomicU64], start: usize, end: usize) -> Vec<u8> {
    let first = start / WORD_LEN;
    let words = words.get(first..end.div_ceil(WORD_LEN)).unwrap_or(&[]);
    let bytes: Vec<u8> = words
        .iter()
        .flat_map(|word| word.load(Ordering::Relaxed).to_ne_bytes())
        .collect();
    let skip = start % WORD_LEN;
    bytes
        .get(skip..skip.saturating_add(end.saturating_sub(start)))
        .map(<[u8]>::to_vec)
        .unwrap_or_default()
}

impl Kept {
    /// Memory with every byte `byte`.
    pub fn filled(byte: u8) -> Kept {
        Kept {
            words: Each::from_fn(|stretch| words_of(stretch, byte)),
        }
    }

    /// The words of `stretch`.
    fn words(&self, stretch: Stretch) -> &[AtomicU64] {
        self.words.get(stretch)
    }

    /// The pages, as `write` reaches them: each stretch's words, by the stretch.
    fn stretches(&self) -> Option<Stretches<'_>> {
        Stretches::of(|stretch| Some(Shared::over(self.words(stretch))))
    }

    /// Every byte of the pages, in order: each stretch's in the order of `Stretch::ALL`.
    fn all(&self) -> Vec<u8> {
        Stretch::ALL
            .into_iter()
            .flat_map(|stretch| self.words(stretch))
            .flat_map(|word| word.load(Ordering::Relaxed).to_ne_bytes())
            .collect()
    }

    /// Every byte of `page`, copied out, or none for a page no stretch spans: a user
    /// domain's stack, and boot's pages, which lie in block 0 before its stretch begins.
    pub fn kept_of(&self, page: Page) -> Vec<u8> {
        let Some(stretch) = Stretch::of(page.block()) else {
            return Vec::new();
        };
        let Some(start) = page
            .number()
            .saturating_mul(PAGE_LEN)
            .checked_sub(stretch.start())
        else {
            return Vec::new();
        };
        span_of(self.words(stretch), start, start.saturating_add(PAGE_LEN))
    }

    /// The bytes at `name`'s place, copied out.
    pub fn name(&self, name: Name) -> Vec<u8> {
        let place = Place::of(name);
        let (start, end) = place.span();
        place
            .stretch()
            .map(|stretch| span_of(self.words(stretch), start, end))
            .unwrap_or_default()
    }

    /// Changes the bytes at `name`'s place by hand, as `change` says: they are copied out,
    /// changed, and put back whole. Nothing else of the pages changes.
    pub fn edit(&mut self, name: Name, change: impl FnOnce(&mut [u8])) {
        let place = Place::of(name);
        let mut bytes = self.name(name);
        change(&mut bytes);
        let stretch = place
            .stretch()
            .map(|stretch| Shared::over(self.words(stretch)));
        let written = stretch.map(|pages| pages.write(place.span().0, &bytes, Thing::Large));
        assert!(matches!(written, Some(Ok(()))), "{name:?}: {written:?}");
    }
}

#[cfg(test)]
impl Kept {
    /// Every byte of `stretch`, copied out: what this crate's tests hand the double of the
    /// machine to begin from.
    pub(crate) fn stretch(&self, stretch: Stretch) -> Vec<u8> {
        self.words(stretch)
            .iter()
            .flat_map(|word| word.load(Ordering::Relaxed).to_ne_bytes())
            .collect()
    }

    /// Memory as the kernel's boot leaves it, for this crate's tests: every name boot fills
    /// as `period` fills it, every real thing's run filled with a byte of its own, as the
    /// link and boot's building of the tables would, and each reference a copy of its
    /// thing.
    pub(crate) fn booted() -> Kept {
        use crate::pages::{copy, put};
        use sos_parts::one_page::OnePage;
        use sos_parts::real::Real;
        use sos_types::Third;

        let mut pages = Kept::filled(0);
        for each in OnePage::all() {
            let place = Place::of(each.name());
            let mut bytes = [0; 128];
            let bytes = bytes.get_mut(..place.length()).unwrap_or_default();
            let filled = sos_period::at_boot(each, bytes);
            assert!(filled.is_ok(), "{each:?}");
            assert_eq!(put(&mut pages, place, bytes), Ok(()), "{each:?}");
        }
        for (k, real) in Real::all().enumerate() {
            let byte = u8::try_from(k.saturating_add(1)).unwrap_or(u8::MAX);
            pages.edit(Name::Fixed(real.fixed()), |bytes| bytes.fill(byte));
            for member in Third::ALL {
                let reference = Place::of(Name::Reference {
                    member,
                    of: real.fixed(),
                });
                let copied = copy(&mut pages, Place::of(Name::Fixed(real.fixed())), reference);
                assert_eq!(copied, Ok(()), "{real:?}");
            }
        }
        // The program of the machine's system, as boot leaves it too: every name of it in
        // one page as `period::program` fills it, each piece's code and page table a byte of
        // its own, and each OS member's reference a copy of it.
        let row = sos_parts::program::MACHINE.program();
        assert!(row.is_some());
        for name in ProgramName::all().filter(|name| !name.is_large()) {
            let place = Place::of_program(name);
            let mut bytes = alloc::vec![0; place.length()];
            let filled = row.map(|row| sos_period::program::program_at_boot(row, name, &mut bytes));
            assert_eq!(filled, Some(Ok(())), "{name:?}");
            assert_eq!(put(&mut pages, place, &bytes), Ok(()), "{name:?}");
        }
        for (k, fixed) in ProgramFixed::all().enumerate() {
            let byte = u8::try_from(k.saturating_add(0x41)).unwrap_or(u8::MAX);
            pages.program_edit(ProgramName::Fixed(fixed), |bytes| bytes.fill(byte));
            for member in Third::ALL {
                let reference = Place::of_program(ProgramName::Reference { member, of: fixed });
                let thing = Place::of_program(ProgramName::Fixed(fixed));
                assert_eq!(copy(&mut pages, thing, reference), Ok(()), "{fixed:?}");
            }
        }
        pages
    }
}

impl Kept {
    /// The bytes at a program's `name`'s place, copied out.
    pub fn program_name(&self, name: ProgramName) -> Vec<u8> {
        let place = Place::of_program(name);
        let (start, end) = place.span();
        place
            .stretch()
            .map(|stretch| span_of(self.words(stretch), start, end))
            .unwrap_or_default()
    }

    /// Changes the bytes at a program's `name`'s place by hand, as `change` says: they are
    /// copied out, changed, and put back whole. Nothing else of the pages changes.
    pub fn program_edit(&mut self, name: ProgramName, change: impl FnOnce(&mut [u8])) {
        let place = Place::of_program(name);
        let mut bytes = self.program_name(name);
        change(&mut bytes);
        let stretch = place
            .stretch()
            .map(|stretch| Shared::over(self.words(stretch)));
        let written = stretch.map(|pages| pages.write(place.span().0, &bytes, Thing::Large));
        assert!(matches!(written, Some(Ok(()))), "{name:?}: {written:?}");
    }
}

impl Kept {
    /// Whether this memory and `other` hold the same bytes, every one: the comparison of
    /// `PartialEq`, made in one go, where the test holds both alone.
    pub fn same(&mut self, other: &mut Kept) -> bool {
        Stretch::ALL.into_iter().all(|stretch| {
            sos_write::host::words_mut(self.words.get_mut(stretch))
                == sos_write::host::words_mut(other.words.get_mut(stretch))
        })
    }
}

/// A second copy of `words`.
fn copied(words: &[AtomicU64]) -> Vec<AtomicU64> {
    words
        .iter()
        .map(|word| AtomicU64::new(word.load(Ordering::Relaxed)))
        .collect()
}

impl Clone for Kept {
    /// A second memory with the same bytes.
    fn clone(&self) -> Kept {
        Kept {
            words: Each::from_fn(|stretch| copied(self.words(stretch))),
        }
    }
}

impl PartialEq for Kept {
    fn eq(&self, other: &Kept) -> bool {
        let same = |one: &[AtomicU64], two: &[AtomicU64]| {
            one.len() == two.len()
                && one
                    .iter()
                    .zip(two)
                    .all(|(a, b)| a.load(Ordering::Relaxed) == b.load(Ordering::Relaxed))
        };
        Stretch::ALL
            .into_iter()
            .all(|stretch| same(self.words(stretch), other.words(stretch)))
    }
}

impl Eq for Kept {}

impl fmt::Debug for Kept {
    /// Says how many bytes differ from zero, and not the megabytes themselves.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let all = self.all();
        let set = all.iter().filter(|byte| **byte != 0).count();
        write!(out, "Kept {{ {} bytes, {set} not zero }}", all.len())
    }
}

impl Pages for Kept {
    fn read(&self, place: Place) -> Option<Lying<'_>> {
        self.stretches()?.lying(place)
    }

    fn place(&mut self, place: Place, _: Key) -> Option<Lying<'_>> {
        self.stretches()?.lying(place)
    }

    fn pair(&mut self, apart: Apart, _: Key) -> Option<(Lying<'_>, Lying<'_>)> {
        let pages = self.stretches()?;
        Some((pages.lying(apart.from())?, pages.lying(apart.to())?))
    }
}

/// Memory of `words` words, too short for most places, the same words for every stretch:
/// the pages refuse a place past them. Built for the tests alone.
pub struct Short {
    words: Vec<AtomicU64>,
}

impl Short {
    /// Memory of `words` words, every byte `byte`.
    pub fn of(words: usize, byte: u8) -> Short {
        let word = u64::from_ne_bytes([byte; WORD_LEN]);
        Short {
            words: (0..words).map(|_| AtomicU64::new(word)).collect(),
        }
    }

    /// Every byte, in order.
    pub fn all(&self) -> Vec<u8> {
        self.words
            .iter()
            .flat_map(|word| word.load(Ordering::Relaxed).to_ne_bytes())
            .collect()
    }

    /// The pages, as `write` reaches them: the same words for every stretch, whichever
    /// stretch they are made for.
    fn stretches(&self) -> Option<Stretches<'_>> {
        Stretches::of(|_| Some(Shared::over(&self.words)))
    }
}

impl Pages for Short {
    fn read(&self, place: Place) -> Option<Lying<'_>> {
        self.stretches()?.lying(place)
    }

    fn place(&mut self, place: Place, _: Key) -> Option<Lying<'_>> {
        self.stretches()?.lying(place)
    }

    fn pair(&mut self, apart: Apart, _: Key) -> Option<(Lying<'_>, Lying<'_>)> {
        let pages = self.stretches()?;
        Some((pages.lying(apart.from())?, pages.lying(apart.to())?))
    }
}
