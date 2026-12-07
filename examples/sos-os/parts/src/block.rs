//! Blocks: where the runs of the order lie, so that two pages that must never be mistaken
//! for each other differ in two or more of the groups of bits one byte of an entry holds.
//! `harts.md`, "A stray write, on four harts".
//!
//! A block is the pages of the machine whose numbers agree above bit 13: [`BLOCK_PAGES`]
//! pages, 64 MiB. Every run of the order has a block, a [`Block`], which `page` gives each
//! run in one table. The order begins [`ORDER_AT`] pages into a block, where the kernel's
//! start is in block 0, and at that same place in every block: a page lies at its number in
//! the order past that beginning, in its run's block. No two pages share a number, so no two
//! share a place, in one block or in two; and two pages in different blocks differ in the
//! group of bits 14 to 21 of their numbers and, their places differing, in a lower group
//! too. The first [`ORDER_AT`] places of block 0 are the firmware's, and no page has one of
//! those places in any block.
//!
//! - Block 0 holds boot's pages, its code, the page below its stack and its stack, with the
//!   firmware's places: boot lies where the firmware enters (`records/briefs/73`, decided
//!   2). Just after them it holds each hart's kernel's page table, in the order of the harts
//!   (`records/briefs/83`, decided 1). Nothing writes any page of it once boot is over.
//! - Block 1 holds every stored thing and every reference.
//! - Blocks 2 to 7 hold one user domain's stack each, in the order of the user domains.
//! - Blocks 8 to 11 are one hart's block each, in the order of the harts: its kernel's code,
//!   the page below its kernel's stack and that stack (`records/briefs/73`, decided 1), and
//!   the code and page table of each user domain that hart enters, which its kernel writes
//!   in repair, and nothing else (`records/briefs/80`, decided 1).
//!
//! So every page a hart's kernel may write lies in block 1, in its own hart's block, or in a
//! program's block of stored things, and the step's hart's in that program's value's block
//! too; every page of a hart's block that anything may write is written by that hart's
//! kernel alone, and no domain may write any page of block 0. One changed byte of a kernel's
//! own last-level entry names no page of another hart's block, nor any page another domain
//! may write, nor any page of block 0, its own page table among them: where a kernel's entry
//! for a page it writes comes to name another page, that page is one of block 1 or of the
//! program's block of stored things, which hold stored things and references, or one of its
//! own block. So a kernel's stack is never laid on its own page table, which a table
//! rewritten by its own kernel could make map anything (`records/briefs/75-handback.md`,
//! part 2).
//!
//! What this layout does not close, and no layout of one block can: inside a hart's block,
//! one changed byte of that kernel's entry for a page it writes, its stack or the code or
//! page table of a user domain it enters, can still make the entry name another page of the
//! same block: a page of its own kernel's code, or of the code or page table of a user
//! domain it enters. Inside a block two pages are one byte apart when they share their low
//! six bits or all but those, and every run of 64 pages holds every value of the low six; a
//! kernel's code is 128 pages, longer than a block has columns, so no layout of one block
//! holds a stack two apart from it. That is one hart doing wrong alone, as the entry for its
//! own stack already can: its own kernel, and the user domains only it enters, and no other
//! hart's. A kernel's code is compared by the members in their first look, and a user
//! domain's code and table are compared before every entry into it.
//!
//! A program's blocks come after the twelve, and none of the twelve moves
//! (`records/briefs/133`, decided 3; `programs.md`, "Where a program's pages lie"):
//!
//! - Block 12 holds the program's stored things: its stage, its round numbers, the answers
//!   and votes about it, and the OS members' references of its code and page tables.
//! - Block 13 holds its value, the two slots and their labels, and nothing else.
//! - Blocks 14 to 18 hold the stack of one of its five pieces each, in the order of its
//!   pieces, and nothing else.
//!
//! The code and page table of each of its pieces lie in the block of the hart that enters
//! it, as the kernel's scope's user domains' do. So every page a program's piece may write
//! lies in the program's block of stored things or on its own stack, and its value lies two
//! apart from every page another block holds.
//!
//! How many blocks hold pages, [`BLOCKS`], is worked out from the lists of domains and of
//! programs, and [`Block::ALL`] names each once, in the order of their numbers: a second
//! program would be its seven blocks more, and no new arithmetic.

use crate::address::{KERNEL_AT, MEMORY_AT};
use crate::domain::{Domain, HART_KERNELS, USER_DOMAINS};
use crate::page::PAGE_LEN;
use crate::program::{Piece, PROGRAMS};
use sos_types::program::PIECES;
use sos_types::Hart;

/// How many pages a block has: those whose numbers in the machine agree above bit 13.
pub const BLOCK_PAGES: usize = 1 << 14;

/// How many bytes a block has: 64 MiB.
pub const BLOCK_LEN: usize = BLOCK_PAGES * PAGE_LEN;

/// How many pages into a block the order begins: where the kernel's start is in block 0,
/// past the firmware's memory. Worked out from the kernel's start, the one place it is
/// written.
pub const ORDER_AT: usize = (KERNEL_AT - MEMORY_AT) / PAGE_LEN;

/// How many places a block has for the order, past where it begins: 15,872. The build holds
/// the order to them (`page`).
pub const ORDER_PLACES: usize = BLOCK_PAGES - ORDER_AT;

/// The number of the first block of the user domains' stacks: past boot's and the stored
/// things'.
const STACKS_AT: usize = 2;

/// The number of the first hart's block: past every user domain's stack.
const KERNELS_AT: usize = STACKS_AT + USER_DOMAINS;

/// The number of the first of the programs' blocks: past every hart's.
const PROGRAMS_AT: usize = KERNELS_AT + HART_KERNELS;

/// How many blocks a program has: one for its stored things, one for its value, and one for
/// the stack of each of its pieces (`records/briefs/133`, decided 3).
pub const PROGRAM_BLOCKS: usize = 2 + PIECES;

/// The number of a program's block of its value: past its block of stored things.
const VALUE_AT: usize = PROGRAMS_AT + 1;

/// The number of the first of a program's blocks of its pieces' stacks: past its value's.
const PIECE_STACKS_AT: usize = VALUE_AT + 1;

/// How many blocks hold pages: boot's, the stored things', one for each user domain's
/// stack, one for each hart, its kernel's and the code and page tables of the user domains
/// it enters, and a program's seven for each program of the machine's system. Worked out
/// from the lists of domains and programs, and written nowhere else.
pub const BLOCKS: usize = PROGRAMS_AT + PROGRAMS * PROGRAM_BLOCKS;

// The blocks are laid for the one program the machine's system has: a second would be its
// seven blocks after these, with a variant of its own, and the build stops here until it is.
const _: () = assert!(
    PROGRAMS == 1,
    "the blocks are laid for one program beside the kernel's scope"
);

/// Where block 0 begins in the machine's memory: [`ORDER_AT`] pages below the kernel's
/// start.
pub const BLOCKS_AT: usize = KERNEL_AT - ORDER_AT * PAGE_LEN;

/// Just past the last block that holds pages, in the machine's memory.
pub const BLOCKS_END: usize = BLOCKS_AT + BLOCKS * BLOCK_LEN;

// The machine's memory begins on a block, and the kernel's start is inside its first block
// on a page: so a block's first page is one whose number has its low fourteen bits zero,
// and the order begins at the same place in every block. A start that breaks this does not
// build.
const _: () = assert!(
    MEMORY_AT.is_multiple_of(BLOCK_LEN),
    "the machine's memory does not begin on a block"
);
const _: () = assert!(
    KERNEL_AT >= MEMORY_AT && KERNEL_AT - MEMORY_AT < BLOCK_LEN,
    "the kernel's start is not inside the first block"
);
const _: () = assert!(
    KERNEL_AT.is_multiple_of(PAGE_LEN),
    "the kernel's start is not on a page"
);

/// The stack of one user domain, by the domain's place among the user domains: the block it
/// lies in alone. Made only in this crate, below [`USER_DOMAINS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UserStack(usize);

impl UserStack {
    /// The stack of the user domain at place `nth` of `Domain::users`. Only `page` calls it,
    /// for each place below [`USER_DOMAINS`] once, when compiled.
    pub(crate) const fn nth(nth: usize) -> UserStack {
        UserStack(nth)
    }

    /// The stack of `domain`, or `None` for a kernel, whose stack lies in its own block.
    pub fn of(domain: Domain) -> Option<UserStack> {
        domain.user_number().map(UserStack)
    }

    /// The user domain whose stack it is.
    pub fn domain(self) -> Option<Domain> {
        Domain::user(self.0)
    }

    /// Its domain's place among the user domains.
    pub const fn place(self) -> usize {
        self.0
    }
}

/// A block of the machine's memory that holds pages of the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    /// Block 0: boot's code, the page below its stack and its stack, with the firmware's
    /// places below them; then each hart's kernel's page table. Nothing writes it once boot
    /// is over.
    Boot,
    /// Block 1: every stored thing and every reference.
    Stored,
    /// Blocks 2 to 7: one user domain's stack, and nothing else.
    Stack(UserStack),
    /// Blocks 8 to 11: one hart's block. Its kernel's code, the page below its kernel's
    /// stack and that stack; the code and page table of each user domain that hart enters,
    /// and of each of the program's pieces it enters; and nothing else. Inside it one changed
    /// byte of the kernel's entry for a page it writes can name another page of it, its own
    /// kernel's code or a user domain's code or table, which no layout of one block closes:
    /// one hart doing wrong alone (the module's comment).
    Kernel(Hart),
    /// Block 12: the program's stored things, its stage, its round numbers, the answers and
    /// votes about it and the OS members' references of its code and page tables, and
    /// nothing else.
    ProgramStored,
    /// Block 13: the program's value, its two slots and their labels, and nothing else. Only
    /// the kernel of the step's hart writes it.
    ProgramValue,
    /// Blocks 14 to 18: the stack of one of the program's pieces, in the order of its
    /// pieces, and nothing else.
    ProgramStack(Piece),
}

impl Block {
    /// Every block that holds pages, in the order of their numbers: each at its number.
    pub const ALL: [Block; BLOCKS] = {
        let mut all = [Block::Boot; BLOCKS];
        let mut left: &mut [Block] = &mut all;
        let mut number = 0;
        let mut harts: &[Hart] = &Hart::ALL;
        let mut pieces: &[Piece] = &Piece::ALL;
        while let [slot, rest @ ..] = left {
            *slot = if number == 0 {
                Block::Boot
            } else if number == 1 {
                Block::Stored
            } else if number >= STACKS_AT && number < KERNELS_AT {
                Block::Stack(UserStack(number - STACKS_AT))
            } else if let [hart, more @ ..] = harts {
                harts = more;
                Block::Kernel(*hart)
            } else if number == PROGRAMS_AT {
                Block::ProgramStored
            } else if number == VALUE_AT {
                Block::ProgramValue
            } else if let [piece, more @ ..] = pieces {
                pieces = more;
                Block::ProgramStack(*piece)
            } else {
                Block::Boot
            };
            number += 1;
            left = rest;
        }
        all
    };

    /// Its number among the blocks of the machine's memory, from the first: 0 for boot's, 1
    /// for the stored things, 2 on for the user domains' stacks in their order, then each
    /// hart's block in the order of the harts, then the program's: its stored things', its
    /// value's, and its pieces' stacks in the order of its pieces. It never saturates: every
    /// number is below [`BLOCKS`].
    pub const fn number(self) -> usize {
        match self {
            Block::Boot => 0,
            Block::Stored => 1,
            Block::Stack(stack) => STACKS_AT.saturating_add(stack.0),
            Block::Kernel(hart) => KERNELS_AT.saturating_add(hart.index()),
            Block::ProgramStored => PROGRAMS_AT,
            Block::ProgramValue => VALUE_AT,
            Block::ProgramStack(piece) => PIECE_STACKS_AT.saturating_add(piece.index()),
        }
    }

    /// Whether it holds stacks alone, a user domain's or a program's piece's: no page of it
    /// is in any table's region, and no place lies in it.
    pub const fn is_a_stack_s(self) -> bool {
        matches!(self, Block::Stack(_) | Block::ProgramStack(_))
    }

    /// The block numbered `number`, or `None` for a block that holds no page.
    pub fn at(number: usize) -> Option<Block> {
        Block::ALL.get(number).copied()
    }

    /// How many bytes it lies above block 0: its number of blocks. It never saturates: the
    /// build holds every block inside the kernel's region (`address`).
    pub const fn offset(self) -> usize {
        self.number().saturating_mul(BLOCK_LEN)
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
