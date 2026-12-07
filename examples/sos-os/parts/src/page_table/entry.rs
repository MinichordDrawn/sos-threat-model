//! An entry of a page table: how its bits are made, from the privileged specification's
//! Sv39 page-table entry. `spaces.md`, "Addresses" and "Code and page tables become real".
//!
//! An entry is a pointer to a lower table, or a leaf that maps one page; either names a
//! page of the machine's memory by its number. Every leaf has its accessed and dirty bits
//! set, so the machine never writes a table, and no entry is global. This module alone
//! knows where a bit lies.
//!
//! Every page an entry names is a page of the order, from where the kernel's code begins:
//! a [`Start`]. A start is held, when it is made, to give every page of the order a number
//! an entry holds, so making an entry from one refuses nothing.

use super::mapping::{Access, Mapping, Mode};
use super::Unfit;
use crate::address::{KERNEL_AT, PAGES_END};
use crate::page::{Page, PAGE_LEN, PAGE_SHIFT};

// An entry's bits, from the privileged specification's Sv39 page-table entry: valid; read,
// write and run, which make an entry a leaf; for user mode; accessed and dirty. The global
// bit is never set, so it has no name here.
const VALID: u64 = 1 << 0;
const READ: u64 = 1 << 1;
const WRITE: u64 = 1 << 2;
const RUN: u64 = 1 << 3;
const USER: u64 = 1 << 4;
const ACCESSED: u64 = 1 << 6;
const DIRTY: u64 = 1 << 7;

/// How far up an entry its page number lies: above the ten bits of flags.
const NUMBER_AT: u32 = 10;

/// How many page numbers an entry can hold: forty-four bits of them, up to the reserved
/// bits.
const NUMBERS: usize = 1 << 44;

/// Where the kernel's code begins in the machine's memory, held to be on a page and to
/// give every page of the order a page number an entry holds. Made only by [`Start::new`],
/// and [`Start::KERNEL`], which the build holds the same: so an entry is made from any start
/// and any page, and nothing there is checked again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Start(usize);

// The kernel's start is on a page, and the last page of the order from it has a number an
// entry holds. A start that breaks this does not build.
const _: () = assert!(
    KERNEL_AT.is_multiple_of(PAGE_LEN) && (KERNEL_AT + PAGES_END) >> PAGE_SHIFT <= NUMBERS,
    "a page from the kernel's start has a number no entry holds"
);

impl Start {
    /// The start every table the kernel builds is from: [`KERNEL_AT`].
    pub(super) const KERNEL: Start = Start(KERNEL_AT);

    /// `at` as where the kernel's code begins, or refused: not on a page, or with a page of
    /// the order whose number no entry holds. Every page lies below the end of the last, so
    /// if the last page's number fits, every page's does.
    pub(super) fn new(at: usize) -> Result<Start, Unfit> {
        if !at.is_multiple_of(PAGE_LEN) {
            return Err(Unfit::NotOnAPage);
        }
        let end = at.checked_add(PAGES_END).ok_or(Unfit::Overflow)?;
        if end.wrapping_shr(PAGE_SHIFT) > NUMBERS {
            return Err(Unfit::Overflow);
        }
        Ok(Start(at))
    }

    /// Where `page` lies in the machine's memory, with the kernel's code from here.
    pub(super) const fn address(self, page: Page) -> usize {
        page.machine_address_from(self.0)
    }

    /// Where `page` is mapped in the kernel's region, with the kernel's code from here: for
    /// a page of a hart's kernel's own code or stack, where boot's page of the same lies
    /// (`address`, `Page::kernel_address`). `None` for every other page.
    pub(super) fn kernel_address(self, page: Page) -> Option<usize> {
        page.kernel_address_from(self.0)
    }

    /// `page`'s number in the machine's memory, in its place in an entry. Shifted by
    /// constants below a word's width, which only drop bits; none is dropped, since the
    /// start leaves the number inside forty-four bits.
    fn number(self, page: Page) -> u64 {
        word(self.address(page).wrapping_shr(PAGE_SHIFT)).wrapping_shl(NUMBER_AT)
    }
}

/// `n` as a word of the machine. A `usize` is eight bytes on the machine and on the host,
/// so the two hold the same bytes; where it is not, this does not build.
fn word(n: usize) -> u64 {
    u64::from_ne_bytes(n.to_ne_bytes())
}

/// How far apart two pages of the machine are, for one changed byte of a last-level entry
/// that names one of them. `harts.md`, "A stray write, on four harts".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Distance {
    /// The same page.
    Same,
    /// One byte apart: the two numbers differ in one byte of an entry alone, so one changed
    /// byte of an entry that names the one can make it name the other.
    OneByteApart,
    /// Two apart: the two numbers differ in two bytes of an entry or more, so no one changed
    /// byte of an entry that names the one makes it name the other.
    TwoApart,
}

/// How far apart the pages of the machine numbered `a` and `b` are, by the bytes of an
/// entry that hold their numbers: worked out from where an entry holds a page's number, and
/// from nothing else. `None` for a number no entry holds.
pub fn distance(a: usize, b: usize) -> Option<Distance> {
    let held = |number: usize| (number < NUMBERS).then(|| word(number).wrapping_shl(NUMBER_AT));
    // The bits an entry naming the one holds differently from an entry naming the other,
    // in the entry's eight bytes: the bytes one changed byte would have to change.
    let differ = (held(a)? ^ held(b)?).to_le_bytes();
    Some(match differ.iter().filter(|byte| **byte != 0).count() {
        0 => Distance::Same,
        1 => Distance::OneByteApart,
        _ => Distance::TwoApart,
    })
}

/// The pointer to the lower table at `page`: its number, and valid alone of the flags.
pub(super) fn pointer(start: Start, page: Page) -> u64 {
    start.number(page) | VALID
}

/// The leaf that maps `page` for `mapping`: its number, the access and the mode, accessed
/// and dirty, and valid.
pub(super) fn leaf(start: Start, page: Page, mapping: Mapping) -> u64 {
    let access = match mapping.access() {
        Access::Read => READ,
        Access::ReadWrite => READ | WRITE,
        Access::Run => READ | RUN,
    };
    let mode = match mapping.mode() {
        Mode::Supervisor => 0,
        Mode::User => USER,
    };
    start.number(page) | access | mode | ACCESSED | DIRTY | VALID
}
