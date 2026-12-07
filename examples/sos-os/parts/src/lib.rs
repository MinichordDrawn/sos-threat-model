//! The first scope: its one part, the kernel's part, the scope's tables, and the memory map;
//! and the data of stage 3 that page tables are built from: domains, pages, leave and
//! addresses. `design.md`, "What the system controls" and "The types"; `protocol.md`,
//! "Everything that is stored"; `simulator.md`, "The system for the run"; `spaces.md`, "Domains", "What
//! each domain can touch", "Pages" and "Addresses".
//!
//! - [`kernel_part`]: the kernel's part, the one part of this scope, its byte form, its rule,
//!   what a round's value is, and its step (`edge.md`, "Taking it").
//! - [`counter`]: the counter the kernel's part counts its rounds by.
//! - [`input`]: a period's input, an input copy, its byte form, which of the three it is,
//!   the end key, and the device's hart, the copies' one writer (`edge.md`, "Input").
//! - [`take`]: the taking, which input of the three copies the step of the kernel's part
//!   takes, and what it is handed to take it (`edge.md`, "Taking it").
//! - [`tables`]: the part table and the step table, and who does each doing.
//! - [`fixed`]: every piece of code and page table, with its id and its writer in repair,
//!   and what a member's first look is handed of them.
//! - [`map`]: a name, a place and a writer in each phase for every stored thing, and from a
//!   byte of the map back to its name.
//! - [`layout`]: how long a name is, in the simulator's packed run and on the machine's
//!   pages.
//! - [`domain`]: where a piece runs: each hart's own kernel, for its hart's kernel pieces,
//!   each observer and each doing's step. Boot is no domain.
//! - [`page`]: every page of the table, in the one order that is their order in memory.
//! - [`paged`]: where each name of the map lies in the pages.
//! - [`real`]: which fixed things are real on the machine: all twenty.
//! - [`one_page`]: a name that lies inside one page on the machine, never a real thing's
//!   nor a reference of one: what boot fills there.
//! - [`leave`]: what each domain may do with each page.
//! - [`block`]: the blocks of memory each run of the order lies in, so that a stray write
//!   by one changed byte of an entry is kept from what it must never reach.
//! - [`address`]: the three regions, and where each page lies in them and in memory.
//! - [`routine`]: where the places of the routine a hart begins at lie in every kernel's
//!   image, each a distance written once.
//! - [`page_table`]: every place a domain's table maps a page, and from that alone every
//!   entry of every page of a domain's page table, as words; and how far apart two pages
//!   are by one changed byte of an entry.
//! - [`screen`]: the screen as data, its columns, its rows and the terminal's two codes; a
//!   row of it as a value and its bytes; and where the send's rows lie (`edge.md`,
//!   "Output").
//! - `stray`, for the tests alone: the test of the layout, that a stray write by one changed
//!   byte of an entry lands nowhere another runs or that no one may write, and that no hart's
//!   kernel's code page is one of boot's.
#![no_std]

pub mod address;
pub mod block;
pub mod counter;
pub mod domain;
pub mod fixed;
pub mod input;
pub mod kernel_part;
pub mod layout;
pub mod leave;
pub mod map;
pub mod menu;
pub mod one_page;
pub mod page;
pub mod page_table;
pub mod paged;
pub mod real;
pub mod routine;
pub mod screen;
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod stray;
pub mod tables;
pub mod take;

// A program's things, built for the host and the machine alike: the machine's system has a
// program (`records/briefs/133`, decided 1).
pub mod program;
