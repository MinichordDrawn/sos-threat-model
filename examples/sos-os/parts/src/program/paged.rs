//! Where each name of a program lies in the machine's pages, and how long a program's code,
//! page tables and their references are there. `programs.md`, "Where a program's pages
//! lie"; `records/briefs/133`, decided 3; `spaces.md`, "Pages".
//!
//! [`Name::in_page`] is the one function from a program's name to where it lies, by the
//! rules the kernel's scope's names lie by (`crate::paged`): every name begins on a word; a
//! round number and the stage's period are each one word at the start of a page of their
//! own; an observer's two answers for one hart share a page, the second after the first; an
//! OS member's answer for one hart, a vote, the stage's head and its body each have a page;
//! the value is as many pages as its slots come to, [`VALUE_PAGES`], one as it is, each slot
//! its bytes, the rows that changed and its label, each from a word;
//! and each piece's code and page table is its whole run of pages, in the block of the hart
//! that enters the piece, as is each OS member's reference of one, in the program's block of
//! stored things. Which page is which is `page`'s, from the same names.
//!
//! A program's piece's code and page table are real on the machine, as every one of the
//! kernel's scope's is: a name of one, or of a reference of one, is a large thing, its
//! whole run, [`Name::is_large`]; every other name lies inside one page, as long as in the
//! simulator's packed run.

use super::fixed::{Fixed, Piece};
use super::map::{Name, VALUE_LEN};
use crate::fixed::Kind;
use crate::page::{Page, ProgramStored, PAGE_LEN, PAGE_TABLE_PAGES, USER_CODE_PAGES};
use crate::paged::{in_words, InPage};
use crate::screen::lower::CHANGED_LEN;
use sos_types::program::{FixedId, PIECES};
use sos_types::{SlotId, ANSWER_LEN, CODE_AND_PAGE_TABLE, LABEL_LEN, SLOTS};

/// How many pages each of a program's pieces' code and page table take: as many as a user
/// domain's of the kernel's scope, its code's and its page table's bounds.
pub const PIECE_PAGES: usize = USER_CODE_PAGES + PAGE_TABLE_PAGES;

/// How many pages a program's fixed things take, each its whole run: and so each OS
/// member's run of references of them.
pub const PROGRAM_REAL_PAGES: usize = PIECES * PIECE_PAGES;

/// The room one slot of a program's value takes in the value's pages: its bytes, then the
/// rows that changed, then its label, each from a word (`records/briefs/141`, decided 2).
const VALUE_SLOT_ROOM: usize = in_words(VALUE_LEN) + in_words(CHANGED_LEN) + in_words(LABEL_LEN);

/// How many pages the program's value lies in: as many as its two slots come to, one or two
/// (`records/briefs/141`, decided 4). The block of the value has these pages and no other.
pub const VALUE_PAGES: usize = (SLOTS * VALUE_SLOT_ROOM).div_ceil(PAGE_LEN);

// The value lies in one page or in two, by what its length comes to. Two pages would put
// each slot in a page of its own, which needs a page of the value named by its slot: the
// layout lays one page, so a value of two does not build until it does.
const _: () = assert!(
    VALUE_PAGES == 1 || VALUE_PAGES == 2,
    "a program's value is more than two pages"
);
const _: () = assert!(
    VALUE_PAGES == 1,
    "a program's value of two pages needs each slot named in a page of its own"
);

impl Fixed {
    /// How many pages its run has on the machine: a user domain's code pages for a piece's
    /// code, or a page table's.
    pub const fn pages(self) -> usize {
        match self.kind() {
            Kind::Code => USER_CODE_PAGES,
            Kind::PageTable => PAGE_TABLE_PAGES,
        }
    }

    /// How many bytes its run has: its whole run of pages. It never saturates: every run is
    /// a bound written in `page`.
    pub const fn length(self) -> usize {
        self.pages().saturating_mul(PAGE_LEN)
    }

    /// How many pages the runs of the program's fixed things before it have, in the order of
    /// their ids, each piece's code and then its page table: where its run begins in an OS
    /// member's run of references of them.
    pub const fn before(self) -> usize {
        let within = match self.kind() {
            Kind::Code => 0,
            Kind::PageTable => USER_CODE_PAGES,
        };
        self.piece()
            .index()
            .saturating_mul(PIECE_PAGES)
            .saturating_add(within)
    }

    /// The fixed thing whose run holds page `within` of an OS member's run of references of
    /// the program's things, and which of its pages that is, or `None` past the runs: the
    /// inverse of [`Fixed::before`].
    pub fn at(within: usize) -> Option<(Fixed, usize)> {
        let piece = Piece::from_index(within.checked_div(PIECE_PAGES)?)?;
        let inside = within.checked_rem(PIECE_PAGES)?;
        let (kind, nth) = match inside.checked_sub(USER_CODE_PAGES) {
            None => (0, inside),
            Some(nth) => (1, nth),
        };
        let id = piece
            .index()
            .checked_mul(CODE_AND_PAGE_TABLE)?
            .checked_add(kind)?;
        Some((Fixed::of(FixedId::new(id)?), nth))
    }
}

impl Name {
    /// Where this name lies in the machine's pages: the page of the thing it names, and its
    /// place in that page; for a piece's code or page table, or a reference of one, its
    /// whole run from its first page.
    pub fn in_page(self) -> InPage {
        let (stored, offset) = match self {
            Name::Bytes(slot) => (ProgramStored::Value, value_slot_at(slot)),
            Name::Changed(slot) => (
                ProgramStored::Value,
                value_slot_at(slot).saturating_add(in_words(VALUE_LEN)),
            ),
            Name::Label(slot) => (
                ProgramStored::Value,
                value_slot_at(slot)
                    .saturating_add(in_words(VALUE_LEN))
                    .saturating_add(in_words(CHANGED_LEN)),
            ),
            Name::Round(hart) => (ProgramStored::Round(hart), 0),
            Name::First { by, copy } => (ProgramStored::Answers { by, copy }, 0),
            Name::Second { by, copy } => {
                (ProgramStored::Answers { by, copy }, in_words(ANSWER_LEN))
            }
            Name::About { by, copy } => (ProgramStored::About { by, copy }, 0),
            Name::Vote { by, copy } => (ProgramStored::Vote { by, copy }, 0),
            Name::StagePeriod => (ProgramStored::StagePeriod, 0),
            Name::Head => (ProgramStored::Head, 0),
            Name::Body => (ProgramStored::Body, 0),
            Name::Fixed(fixed) => {
                return InPage::at(Page::of_program_fixed(fixed), 0, fixed.length());
            }
            Name::Reference { member, of } => {
                return InPage::at(Page::of_program_reference(member, of), 0, of.length());
            }
        };
        InPage::at(
            Page::of_program_stored(stored),
            offset,
            self.place().length(),
        )
    }

    /// Whether it is a large thing on the machine: a piece's code or page table, or an OS
    /// member's reference of one, its whole run of pages. Every other name lies inside one
    /// page, and is as long there as in the simulator's packed run.
    pub const fn is_large(self) -> bool {
        matches!(self, Name::Fixed(_) | Name::Reference { .. })
    }
}

/// Where slot `slot` of the value begins in its page: the slots one after another, each its
/// bytes, the rows that changed and its label, each from a word.
const fn value_slot_at(slot: SlotId) -> usize {
    slot.index().saturating_mul(VALUE_SLOT_ROOM)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
