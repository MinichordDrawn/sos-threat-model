//! The machine's own loads and stores of the pages, and its request for order: the crate's
//! only `unsafe` built for the machine. `harts.md`, "No reference into the pages":
//! everything in the pages is loaded and stored as memory that may change under the reader,
//! a word at a time by the machine's atomic word, and the bytes past a thing's last whole
//! word a byte at a time the same way, never through a reference to the pages that lives
//! past the one load or store, and on the machine a word's load through none at all; and
//! "Order is asked of the machine", which on the machine is its one instruction for it,
//! written out.
//!
//! [`Machine`] is what the routines are written over: a load and a store of a word and of a
//! byte, at an offset into the pages, and a request for order. [`Atomic`] is the machine's.
//! The tests' double is another, which can change memory between any two of them and keeps
//! their order. An `Atomic` is made only by [`Shared`], over pages it was made for, and is
//! handed only offsets `Shared` has checked: inside the pages, a word's on a word.
//!
//! A word is handed about as a `u64` in memory's own order, so a word's comparison is one
//! comparison of two numbers. Each of these is inlined into its routine even in the
//! unoptimised build, where a call for each word made comparing a large thing several times
//! slower than its slice.
//!
//! [`Shared`]: crate::Shared

use core::ptr::NonNull;
use core::sync::atomic::{AtomicU64, AtomicU8, Ordering};

/// The loads, stores and request for order the routines are written over. Every offset
/// is from the first byte of the pages, and is one [`Shared`] has checked: a word's lies on
/// a word, and every byte of it is inside the pages.
///
/// [`Shared`]: crate::Shared
pub(crate) trait Machine {
    /// The word at `at`, loaded once, whole, its bytes in memory's order.
    fn load(&self, at: usize) -> u64;
    /// The byte at `at`, loaded once.
    fn load_byte(&self, at: usize) -> u8;
    /// Stores the word `value`, its bytes in memory's order, at `at`, whole.
    fn store(&self, at: usize, value: u64);
    /// Stores the byte `value` at `at`.
    fn store_byte(&self, at: usize, value: u8);
    /// Asks the machine that every load and store before this one be made, and seen by
    /// every hart, before any after it.
    fn order(&self);
}

/// The machine's loads and stores, over the pages that begin at `first`.
#[derive(Clone, Copy)]
pub(crate) struct Atomic {
    first: NonNull<u8>,
}

impl Atomic {
    /// The machine's loads and stores over the pages that begin at `first`. Made only by
    /// `Shared`, which holds the pages' length and checks every offset against it.
    pub(crate) const fn over(first: NonNull<u8>) -> Atomic {
        Atomic { first }
    }

    /// The address of the byte `at` from the first, as a number: where it lies in the view,
    /// to compare with another, and never to reach it by.
    pub(crate) fn address(&self, at: usize) -> usize {
        self.first.as_ptr().addr().wrapping_add(at)
    }

    /// Where the byte `at` from the first lies. `Shared` has held `at` inside the pages,
    /// so this is inside the one run of memory it was made over, and `wrapping_add` never
    /// wraps.
    #[inline(always)]
    fn at(&self, at: usize) -> *mut u8 {
        self.first.as_ptr().wrapping_add(at)
    }

    /// The word at `at`, as the machine's atomic word: a store's, and on the host a load's.
    #[inline(always)]
    fn word(&self, at: usize) -> &AtomicU64 {
        let at = self.at(at).cast::<AtomicU64>();
        // SAFETY: a reference to the machine's atomic word at `at`, for one load or store.
        // - Where: `at` is inside the stretch `Shared` was made over and on a word. `Shared`
        //   was made only where its first byte is on a word, and checked that this offset is
        //   on one and that its eight bytes are inside the stretch. An `AtomicU64` has a
        //   `u64`'s size and alignment.
        // - What: by `Shared::at`'s contract, a word of a place: a named thing or a page of
        //   a page table. A stretch spans more than places, a stack and the page below the
        //   kernel's stack among them, and none of that is ever asked for: `pages` hands a
        //   `Shared` only a place's own offset.
        // - One width: every routine here cuts a thing alike, its whole words as words and
        //   the bytes past its last whole word as bytes; a thing begins on a word, and two
        //   things share no word. So every access of this crate that meets this word is an
        //   atomic access of this whole word, on one hart or on four.
        // - Other readers: a place's bytes are also read otherwise. The machine fetches code
        //   and walks page tables, and a program and the kernel read their own read-only
        //   data by plain loads. Those are reads, and no read races a load. A store of this
        //   type is made to a place only where nothing reads it otherwise at that time,
        //   which the maker of the `Shared` holds to (`Shared::at`).
        // - Not mapped: where the running domain's page table does not map the word, the
        //   reference names memory that cannot be read, which the language does not allow
        //   for. The one load or store it is made for faults at once, and the machine ends
        //   whoever made it before anything goes on past it.
        // The reference lives only as long as the borrow of this `Atomic`, inside one load
        // or one store.
        unsafe { &*at }
    }

    /// The byte at `at`, as the machine's atomic byte.
    #[inline(always)]
    fn byte(&self, at: usize) -> &AtomicU8 {
        let at = self.at(at).cast::<AtomicU8>();
        // SAFETY: as for `word`, for one byte, which needs no alignment: `Shared` checked
        // that it is inside the stretch, and only a byte past a thing's last whole word is
        // loaded or stored as a byte, by every routine alike. No byte of code or of a page
        // table is reached so: both are whole pages, all whole words.
        unsafe { &*at }
    }
}

impl Machine for Atomic {
    #[cfg(not(target_arch = "riscv64"))]
    #[inline(always)]
    fn load(&self, at: usize) -> u64 {
        self.word(at).load(Ordering::Relaxed)
    }

    /// On the machine, the one instruction the atomic word's load is, `ld`, written out, so
    /// that the unoptimised build makes no call for each word. It is handed where the word
    /// lies, and no reference to it is made.
    #[cfg(target_arch = "riscv64")]
    #[inline(always)]
    fn load(&self, at: usize) -> u64 {
        let at = self.at(at);
        let word: u64;
        // SAFETY: `at` is the word at a checked offset, on a word and inside the stretch,
        // and is a word of a place, as `word` says. An aligned `ld` is one load of the whole
        // word, old or new, as the atomic word's relaxed load is, and is what that load is on
        // this machine; so racing any store of this crate, which are atomic, it is no data
        // race, and racing a fetch, a walk or a plain load it is a read beside a read. It
        // reads those eight bytes and nothing else, writes no memory, and touches no stack.
        // Where the running domain's page table does not map the word, it faults, and the
        // machine ends whoever made it before anything goes on past it.
        unsafe {
            core::arch::asm!("ld {word}, 0({at})", word = out(reg) word, at = in(reg) at, options(nostack, readonly, preserves_flags));
        }
        word
    }

    #[inline(always)]
    fn load_byte(&self, at: usize) -> u8 {
        self.byte(at).load(Ordering::Relaxed)
    }

    #[inline(always)]
    fn store(&self, at: usize, value: u64) {
        self.word(at).store(value, Ordering::Relaxed);
    }

    #[inline(always)]
    fn store_byte(&self, at: usize, value: u8) {
        self.byte(at).store(value, Ordering::Relaxed);
    }

    /// On the host, a fence over every load and store. In the language it orders the loads
    /// and stores on either side for the fences of other threads, and the compiler may not
    /// move a load or store across it, nor make two loads one across it.
    #[cfg(not(target_arch = "riscv64"))]
    #[inline(always)]
    fn order(&self) {
        core::sync::atomic::fence(Ordering::SeqCst);
    }

    /// On the machine, the one instruction a request for order must be, `fence rw, rw`,
    /// written out, as the word's load is. The language's fence of another ordering is
    /// another instruction here, `fence r, rw` for an acquiring one, which does not order a
    /// store before it with one after; written out, the request cannot be weakened without
    /// its text naming the weaker instruction, and the image holds what is written.
    #[cfg(target_arch = "riscv64")]
    #[inline(always)]
    fn order(&self) {
        // SAFETY: `fence rw, rw` loads and stores nothing, touches no stack and changes no
        // flag. It is given neither `nomem` nor `readonly`, so the compiler takes it to read
        // and write any memory: it moves no load or store across it, and makes no one load
        // of two on either side of it, as for the language's fence. The machine makes every
        // load and store of this hart before it, and has them seen by every hart, before any
        // after it.
        unsafe {
            core::arch::asm!("fence rw, rw", options(nostack, preserves_flags));
        }
    }
}
