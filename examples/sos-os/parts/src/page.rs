//! The pages of the table: every page the machine will protect apart, in one fixed order,
//! each numbered in it, and the block each run lies in. `spaces.md`, "Pages"; `protocol.md`,
//! "Everything that is stored"; `harts.md`, "A stray write, on four harts".
//!
//! Boot's pages come first: its code, where the firmware enters the machine and where every
//! kernel is linked to run from, the page below its stack and its stack. They are boot's, in
//! no domain ([`Boot`]): boot is a program of its own, with translation off throughout, and
//! no page table maps them. Just after them comes each hart's kernel's page table, of the
//! bound's length, in the order of the harts: boot builds each, and nothing writes one once
//! boot is over (`records/briefs/83`, decided 1).
//!
//! A page holds things of one writer and of one instance. Each hart's round number has a
//! page. An observer's two answers for one hart have a page, and so does a hart's vote for
//! one hart. Each instance of each part is one page. Each stage's period has a page, and
//! so do its bytes. Each member's reference of a real thing, which every fixed thing is
//! (`real`), is a run of pages as long as the thing. Then each user domain's stack. A real
//! thing is its domain's code or page table, the whole run.
//!
//! Last come the harts' blocks, in the order of the harts, each its kernel's code and stack,
//! `harts.md`, step 4 of "How it is built, in order", and the code and page tables of the
//! user domains its hart enters (`records/briefs/80`, decided 1): its kernel's code, as long
//! as boot's; then each user domain it enters, in the order of the user domains, its code
//! and just after it its page table; then the page below its kernel's stack, and its stack,
//! which runs where boot's stack's lowest pages lie. A kernel's code, its page table, the
//! page below its stack and its stack are each a run of its own, and the user domains' code
//! and page tables one run, each
//! hart's block a block of its own (`records/briefs/73`, decided 1). Boot's link lays each
//! image in its domain's code pages, boot builds each table, and each hart begins in its own
//! kernel under its own table. Every code and page table is a real thing, each member's
//! references of them in block 1 with the others.
//!
//! The order is the runs below, one after another, each run's start worked out from the
//! one before when compiled: every page has one number, and no two share one. Boot's code
//! comes first, where boot's build puts its image. `spaces.md` fixes only that, and the page
//! below the stack; the order of the other runs, and of the pages inside a run, is this
//! module's choice, and boot's link and the page tables rest on it, so a test writes it out
//! whole. Each user domain's stack is a run of its own.
//!
//! Each run lies in a block (`block`), by `Run::block`, the one table of where each run
//! lies: a page lies at its number past where the order begins, in its run's block. So the
//! order is no longer one stretch of memory: block 0 holds boot's pages and each hart's
//! kernel's page table, which nothing writes once boot is over (`records/briefs/83`, decided
//! 1); block 1 the stored things and references; each user domain's stack a block of its
//! own; and each hart's kernel's code and stack, with the code and page tables of the user
//! domains that hart enters, a block of its own. Every block's pages are one run of numbers,
//! with no page of another block between, and the page below a kernel's stack and its stack
//! are its block's last.
//! The last page of the order, the stack of the program's member 2, is also the farthest from boot's start, in the
//! last block: [`PAGES`] counts the order and [`PAGES_END`] is where it ends. The build
//! holds the order to the places a block has. A [`Page`] carries its number in the order and
//! its block, so where it lies is two field reads and a sum of products. Only this module
//! makes a `Page`, so every one is a page of the order, in its run's block.

use crate::block::{Block, UserStack, BLOCKS, ORDER_PLACES};
use crate::domain::{among_at, users_entered, Domain, HART_KERNELS, USER_DOMAINS};
use crate::fixed::{Kind, Owner};
use crate::input::{CopyId, COPIES};
use crate::map::{cell, grid};
use crate::program::paged::PROGRAM_REAL_PAGES;
use crate::program::{Fixed as ProgramFixed, Piece};
use crate::real::Real;
use crate::tables::{Doing, Row, PARTS, STEPS};
use core::ops::Range;
use sos_types::program::PIECES;
use sos_types::{Hart, Instance, Seat, Side, Third, HARTS, INSTANCES, MEMBERS, OBSERVERS, SIDES};

/// How many bytes a page has: the machine protects memory a page at a time.
pub const PAGE_LEN: usize = 4096;

/// How far down an address its page number lies: the bits of its place in a page. An
/// address shifted down by it is its page number, and a page number shifted up by it is
/// the page's first address.
pub const PAGE_SHIFT: u32 = PAGE_LEN.trailing_zeros();

// A page is a power of two in length, or an address does not split into a page number and
// a place in the page.
const _: () = assert!(
    PAGE_LEN.is_power_of_two(),
    "a page is not a power of two long"
);

/// How many pages of code each hart's kernel has, and boot: every kernel runs at the
/// addresses where boot's code lies, a page of its own for each of boot's. A bound, chosen
/// and not measured: each link fails if its image, its code and read-only data, does not fit
/// these pages.
pub const KERNEL_CODE_PAGES: usize = 128;

/// How many of a hart's kernel's code pages, from its first, are the first of the two runs
/// they are: its instructions, mapped to read and to run (`records/briefs/63`, decided 1).
/// The rest, [`KERNEL_READ_ONLY_PAGES`], are the second run: its read-only data, mapped to
/// read and not to run. Each kernel's link holds its instructions inside the first run and
/// begins its read-only data at the start of the second, and refuses an image that does not
/// fit either. Chosen from what the two builds need, with room: as measured for
/// `records/briefs/74`, the unoptimised build's instructions took 75 pages and its
/// read-only data 9, the optimised build's 34 and 4; with the program's pieces run by the
/// kernels (`records/briefs/135`) the unoptimised build's instructions take 102 pages, past
/// the 96 there were, and its read-only data 8, so the first run has 16 pages more and the
/// second 16 fewer. And the reader of a kernel looks at every instruction place of the first
/// run past its first page, which a larger first run makes longer.
pub const KERNEL_INSTRUCTION_PAGES: usize = 112;

/// How many of a hart's kernel's code pages are its read-only data, the second run, after
/// its instructions: mapped to read and not to run.
pub const KERNEL_READ_ONLY_PAGES: usize = KERNEL_CODE_PAGES - KERNEL_INSTRUCTION_PAGES;

// A kernel has a first code page of instructions and some read-only data: both runs have
// pages. Numbers that break this do not build.
const _: () = assert!(
    KERNEL_INSTRUCTION_PAGES > 1 && KERNEL_INSTRUCTION_PAGES < KERNEL_CODE_PAGES,
    "a hart's kernel's code pages are not two runs that each have pages"
);

/// How many pages of code each user domain has. A bound, chosen: the user programs' build
/// holds each program's image to it, and so does boot's link, which puts each image in its
/// domain's code pages.
pub const USER_CODE_PAGES: usize = 16;

/// How many pages each domain's page table has: its first table and its own lower tables. A
/// bound, one number for every domain: `PageTable::of` refuses a table that needs more. Each
/// page of it is a page of every domain's table, a hart's kernel's in block 0 and a user
/// domain's in its hart's block, and three of block 1, one in each member's references, so
/// it moves the layout it is counted on. It is the least bound at which every table fits the
/// layout it gives itself (`records/briefs/80`, decided 6; measured again by
/// `records/briefs/83`, decided 7, and by `records/briefs/133`): nineteen, the need of the
/// fullest, a member's, which reads the real things in block 0, in block 1 and in each hart's
/// block, and the program's pieces' code and page tables and its references and its round
/// number in the program's block of stored things. At fifteen, sixteen, seventeen and
/// eighteen the layout moves and a member's table needs sixteen, nineteen, nineteen and
/// nineteen; at twenty it needs eighteen and at twenty-one eighteen. A hart's kernel's table
/// needs thirteen, H2's fourteen, the coordinator's and a step's five, and each of the
/// program's pieces' six. A test of `page_table` holds every table's need, and that the
/// fullest's fits this.
pub const PAGE_TABLE_PAGES: usize = 19;

/// How many pages each hart's kernel's stack has: every kernel runs on the addresses where
/// the lowest of boot's stack's pages lie, page for page. A bound, and a guess: it is the
/// size of the kernel's stack of stage 2. The page below each, mapped for nobody, turns a
/// kernel's stack that outgrows it into a fault under its own table.
pub const KERNEL_STACK_PAGES: usize = 32;

/// How many pages boot's stack has: its own number, and no longer the kernels'. Chosen from
/// a measure (`records/briefs/95`): by a run of each build, boot goes 71,400 bytes deep in
/// the unoptimised build and 21,816 in the optimised, once a kernel's first code page as
/// designed is made a group at a time and the page tables are built in place; before that
/// the unoptimised build went 149,720 bytes deep, past the 32 pages it then had. Boot runs
/// with translation off, so no page below its stack can stop it: boot lays that page with
/// a pattern and holds it there before it leaves (`sos_kernel::below`), which sees only a
/// stack that writes it. So the stack is long enough to leave most of it unused in either
/// build: 48 pages, 196,608 bytes, of which the unoptimised build uses 36 in a hundred. It
/// is at least as long as a kernel's, since every kernel's stack runs where its lowest pages
/// lie, which the build holds below. Not every length fits the page tables' bound: of those
/// tried, 40, 48 and 128 pages do, and 56, 64, 72, 80 and 96 do not, where the layout moves
/// and a member's table needs sixteen pages, more than `PAGE_TABLE_PAGES`.
pub const BOOT_STACK_PAGES: usize = 48;

// Every page of a kernel's stack runs at the address of boot's page of the same number, so
// boot's stack has at least as many. Numbers that break this do not build.
const _: () = assert!(
    BOOT_STACK_PAGES >= KERNEL_STACK_PAGES,
    "boot's stack is shorter than a kernel's, which runs on its addresses"
);

/// How many pages each user domain's stack has. A bound, chosen from a measure: the
/// deepest an observer's stack can go, by a walk of every call in its image, was 15,664
/// bytes, too near the four pages it first had, so it has eight. Every user domain's page
/// table maps it in the domain's own region with the page below it left empty, so a stack
/// that outgrows it ends the piece.
pub const USER_STACK_PAGES: usize = 8;

/// How many pages lie below boot's stack and below each hart's kernel's in the order, mapped
/// for nobody.
pub const GUARD_PAGES: usize = 1;

/// How many pages the round numbers take: one for each hart.
const ROUND_PAGES: usize = HARTS;

/// How many pages the answers take: one for each observer and each hart it answers.
const ANSWER_PAGES: usize = OBSERVERS * HARTS;

/// How many pages the votes take: one for each hart that votes and each hart it votes to.
const VOTE_PAGES: usize = HARTS * HARTS;

/// How many pages the parts' instances take: one for each instance of each part.
const INSTANCE_PAGES: usize = PARTS * INSTANCES;

/// How many pages the stages' periods take, and how many their bytes: one for each doing.
const STAGE_PAGES: usize = STEPS * SIDES;

/// How many pages the input copies take: one for each (`edge.md`, "Input": "each in a page
/// of its own in block 1").
const INPUT_PAGES: usize = COPIES;

/// How many pages the real things take, each its whole run: the code and page table of
/// each hart's kernel and of each user domain. A test holds it to the sum of every real
/// thing's run.
pub const REAL_PAGES: usize = HART_KERNELS * (KERNEL_CODE_PAGES + PAGE_TABLE_PAGES)
    + USER_DOMAINS * (USER_CODE_PAGES + PAGE_TABLE_PAGES);

/// How many pages the members' references of the real things take: for each member, a run
/// as long as each real thing, in the order of the real things' ids.
const REAL_REFERENCE_PAGES: usize = MEMBERS * REAL_PAGES;

/// How many pages the user domains' stacks take.
const USER_STACK_RUN: usize = USER_DOMAINS * USER_STACK_PAGES;

/// How many pages the harts' kernels' page tables take, in block 0 after boot's pages: one
/// table of the bound's length for each.
const KERNEL_TABLE_PAGES: usize = HART_KERNELS * PAGE_TABLE_PAGES;

/// How many pages of each hart's kernel lie in its hart's block: its code, the page below
/// its stack, and its stack, each a run of its own. Its page table lies in block 0.
const HART_KERNEL_PAGES: usize = KERNEL_CODE_PAGES + GUARD_PAGES + KERNEL_STACK_PAGES;

/// How many pages each user domain's code and page table take in its hart's block: its code
/// and, just after, its page table. A program's piece's take as many.
pub(crate) const USER_PAGES: usize = USER_CODE_PAGES + PAGE_TABLE_PAGES;

/// How many pages a program's round numbers take: one for each hart.
const PROGRAM_ROUND_PAGES: usize = HARTS;

/// How many pages the answers of a program's ring take: one for each observer and each hart
/// it answers, its first and second answer for that hart on one page.
const PROGRAM_ANSWER_PAGES: usize = OBSERVERS * HARTS;

/// How many pages the OS members' answers about a program take: one for each member and
/// each hart it answers.
const PROGRAM_ABOUT_PAGES: usize = MEMBERS * HARTS;

/// How many pages the votes for a program take: one for each hart that votes and each hart
/// it votes to.
const PROGRAM_VOTE_PAGES: usize = HARTS * HARTS;

/// How many pages a program's stage takes: its period, its head and its body, a page each,
/// since the body has a second writer, the step, and the period is one word alone at the
/// start of its page.
const PROGRAM_STAGE_PAGES: usize = 3;

/// How many pages the OS members' references of a program's fixed things take: for each
/// member, a run as long as each of them, in the order of their ids.
const PROGRAM_REFERENCE_PAGES: usize = MEMBERS * PROGRAM_REAL_PAGES;

/// How many pages a program's value takes: as many as its two slots, each its bytes, the
/// rows that changed and its label, come to (`records/briefs/141`, decided 4).
const PROGRAM_VALUE_PAGES: usize = crate::program::paged::VALUE_PAGES;

// Where each of a hart's block's runs starts among its pages: its kernel's code, then the
// code and page tables of the user domains of the kernel's scope its hart enters, then those
// of the program's pieces it enters, then the page below its kernel's stack, then that
// stack, so that the page below the stack lies just below it in memory and the two are the
// block's last.
const HART_CODE_IN: usize = 0;
const HART_USERS_IN: usize = HART_CODE_IN + KERNEL_CODE_PAGES;

/// How many pages the code and page tables of the user domains `hart` enters take in its
/// block. It never saturates: there are few user domains, which the order's sum below holds.
const fn hart_users_pages(hart: Hart) -> usize {
    users_entered(hart).saturating_mul(USER_PAGES)
}

/// How many pages the code and page tables of the program's pieces `hart` enters take in
/// its block. It never saturates: there are five pieces, which the order's sum below holds.
const fn hart_pieces_pages(hart: Hart) -> usize {
    Piece::entered_by(hart).saturating_mul(USER_PAGES)
}

/// Where the code and page tables of the program's pieces `hart` enters lie among its
/// block's pages: past its kernel's code and those of the kernel's scope's user domains.
const fn hart_pieces_in(hart: Hart) -> usize {
    HART_USERS_IN.saturating_add(hart_users_pages(hart))
}

/// Where the page below `hart`'s kernel's stack lies among its block's pages: past its
/// kernel's code and the code and page tables of the user domains and the program's pieces
/// it enters.
const fn hart_guard_in(hart: Hart) -> usize {
    hart_pieces_in(hart).saturating_add(hart_pieces_pages(hart))
}

/// Where `hart`'s kernel's stack lies among its block's pages: just past the page below it.
const fn hart_stack_in(hart: Hart) -> usize {
    hart_guard_in(hart).saturating_add(GUARD_PAGES)
}

// Where each run starts: the order of the pages, written once. Each start is the one
// before it and that run's pages, added when compiled, where an overflow does not build.
const BOOT_CODE_AT: usize = 0;
const BOOT_GUARD_AT: usize = BOOT_CODE_AT + KERNEL_CODE_PAGES;
const BOOT_STACK_AT: usize = BOOT_GUARD_AT + GUARD_PAGES;
// Each hart's kernel's page table, in block 0 just past boot's stack, in the order of the
// harts.
const KERNEL_TABLES_AT: usize = BOOT_STACK_AT + BOOT_STACK_PAGES;
const ROUNDS_AT: usize = KERNEL_TABLES_AT + KERNEL_TABLE_PAGES;
const ANSWERS_AT: usize = ROUNDS_AT + ROUND_PAGES;
const VOTES_AT: usize = ANSWERS_AT + ANSWER_PAGES;
const INSTANCES_AT: usize = VOTES_AT + VOTE_PAGES;
const STAGE_PERIODS_AT: usize = INSTANCES_AT + INSTANCE_PAGES;
const STAGES_AT: usize = STAGE_PERIODS_AT + STAGE_PAGES;
const INPUTS_AT: usize = STAGES_AT + STAGE_PAGES;
const REAL_REFERENCES_AT: usize = INPUTS_AT + INPUT_PAGES;
const USER_STACKS_AT: usize = REAL_REFERENCES_AT + REAL_REFERENCE_PAGES;
// The harts' blocks come last, after every other page.
const HART_KERNELS_AT: usize = USER_STACKS_AT + USER_STACK_RUN;

/// Where each hart's block's first page is, its kernel's first code page, in the order of
/// the harts: each the one before it and that block's pages, its kernel's code and stack and
/// the code and page tables of the user domains and the program's pieces its hart enters.
/// Worked out once, when compiled, so where a hart's page lies is one read of a constant.
const HART_BLOCKS_AT: [usize; HART_KERNELS] = {
    let mut starts = [0; HART_KERNELS];
    let mut at = HART_KERNELS_AT;
    let mut harts: &[Hart] = &Hart::ALL;
    while let [hart, more @ ..] = harts {
        *hart.pick_mut(&mut starts) = at;
        at += HART_KERNEL_PAGES + hart_users_pages(*hart) + hart_pieces_pages(*hart);
        harts = more;
    }
    starts
};

// The program's runs come after the harts' blocks: its stored things', in its block of
// stored things; its value, in a block apart; then each of its pieces' stacks, each in a
// block of its own (`records/briefs/133`, decided 3).
const PROGRAM_ROUNDS_AT: usize = HART_KERNELS_AT
    + HART_KERNELS * HART_KERNEL_PAGES
    + USER_DOMAINS * USER_PAGES
    + PIECES * USER_PAGES;
const PROGRAM_ANSWERS_AT: usize = PROGRAM_ROUNDS_AT + PROGRAM_ROUND_PAGES;
const PROGRAM_ABOUTS_AT: usize = PROGRAM_ANSWERS_AT + PROGRAM_ANSWER_PAGES;
const PROGRAM_VOTES_AT: usize = PROGRAM_ABOUTS_AT + PROGRAM_ABOUT_PAGES;
const PROGRAM_STAGE_AT: usize = PROGRAM_VOTES_AT + PROGRAM_VOTE_PAGES;
const PROGRAM_REFERENCES_AT: usize = PROGRAM_STAGE_AT + PROGRAM_STAGE_PAGES;
const PROGRAM_VALUE_AT: usize = PROGRAM_REFERENCES_AT + PROGRAM_REFERENCE_PAGES;
const PIECE_STACKS_AT: usize = PROGRAM_VALUE_AT + PROGRAM_VALUE_PAGES;

/// How many pages there are: every run, end to end. Block 0 holds every hart's kernel's
/// page table, before them; the harts' blocks every hart's kernel's code and stack and
/// every user domain's and program's piece's code and page table; and the program's blocks
/// its stored things, its value and its pieces' stacks, last.
pub const PAGES: usize = PIECE_STACKS_AT + PIECES * USER_STACK_PAGES;

// The last hart's block, worked out hart by hart from the user domains and the program's
// pieces each enters, ends where the program's runs begin, from the lists: if the two sums
// ever differ, this does not build.
const _: () = assert!(
    HART_BLOCKS_AT[HART_KERNELS - 1]
        + HART_KERNEL_PAGES
        + hart_users_pages(Hart::ALL[HART_KERNELS - 1])
        + hart_pieces_pages(Hart::ALL[HART_KERNELS - 1])
        == PROGRAM_ROUNDS_AT,
    "the harts' blocks do not end where the program's runs begin"
);

// Every page has a place of its own in its block past where the order begins, so the order
// is held to the places a block has there. An order that does not fit does not build.
const _: () = assert!(
    PAGES <= ORDER_PLACES,
    "the order is longer than the places a block has for it"
);

/// How many runs of pages there are but the harts' kernels' page tables, the user domains'
/// stacks and the harts' blocks': the variants of [`Run`] but `HartTable`, `UserStack` and
/// the four of a hart's block. Written as a number, since a count of an enum's variants
/// cannot be worked out without a cast, which the lints forbid: the test of the order, which
/// names every variant, holds [`Run::ALL`] to the runs written out.
const SHARED_RUNS: usize = 11;

/// How many runs each hart's block has: its kernel's code, the code and page tables of the
/// user domains its hart enters, those of the program's pieces it enters, the page below its
/// kernel's stack and that stack.
const HART_RUNS: usize = 5;

/// How many runs of a program's pages there are but its pieces' stacks: its round numbers,
/// the answers of its ring, the OS members' answers about it, the votes for it, its stage,
/// the OS members' references of its fixed things, and its value. Written as a number, as
/// [`SHARED_RUNS`] is, and held by the same test.
const PROGRAM_RUNS: usize = 7;

/// How many runs of pages there are: those, one page table for each hart's kernel, one
/// stack for each user domain, each hart's block's runs, the program's, and one stack for
/// each of its pieces.
const RUNS: usize =
    SHARED_RUNS + HART_KERNELS + USER_DOMAINS + HART_KERNELS * HART_RUNS + PROGRAM_RUNS + PIECES;

/// A run of pages of one kind, one after another in the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Run {
    /// Boot's code.
    BootCode,
    /// The page below boot's stack.
    BootGuard,
    /// Boot's stack.
    BootStack,
    /// A hart's kernel's page table: in block 0, after boot's pages.
    HartTable(Hart),
    Rounds,
    Answers,
    Votes,
    Instances,
    StagePeriods,
    Stages,
    /// The three input copies, one page each.
    Inputs,
    /// Each member's references of the real things.
    RealReferences,
    /// One user domain's stack: a run of its own, since each lies in a block of its own.
    UserStack(UserStack),
    /// A hart's kernel's code.
    HartCode(Hart),
    /// The code and page table of each user domain a hart enters, in the order of the user
    /// domains, each its code and just after it its page table: in that hart's block.
    HartUsers(Hart),
    /// The code and page table of each of the program's pieces a hart enters, in the order
    /// of its pieces, each its code and just after it its page table: in that hart's block,
    /// as the kernel's scope's user domains' are (`records/briefs/133`, decided 3).
    HartPieces(Hart),
    /// The page below a hart's kernel's stack.
    HartGuard(Hart),
    /// A hart's kernel's stack.
    HartStack(Hart),
    /// The program's round numbers, one page for each hart.
    ProgramRounds,
    /// The answers of the program's ring: one page for each observer and each hart.
    ProgramAnswers,
    /// The OS members' answers about the program: one page for each member and each hart.
    ProgramAbouts,
    /// The votes for the program: one page for each hart that votes and each hart.
    ProgramVotes,
    /// The program's stage: its period, its head and its body, a page each.
    ProgramStage,
    /// The OS members' references of the program's fixed things.
    ProgramReferences,
    /// The program's value: one page, in a block apart.
    ProgramValue,
    /// The stack of one of the program's pieces, in a block of its own.
    ProgramStack(Piece),
}

impl Run {
    /// Every run: boot's, then each hart's kernel's page table in the order of the harts,
    /// then the stored things' and references', then each user domain's stack in the order
    /// of the user domains, then each hart's block, its kernel's code, the code and page
    /// tables of the user domains and the program's pieces it enters, the page below its
    /// kernel's stack and that stack, in the order of the harts; then the program's stored
    /// things, its value, and its pieces' stacks in the order of its pieces. Where each lies
    /// is its start, not its place here.
    const ALL: [Run; RUNS] = {
        let boot = [Run::BootCode, Run::BootGuard, Run::BootStack];
        let stored = [
            Run::Rounds,
            Run::Answers,
            Run::Votes,
            Run::Instances,
            Run::StagePeriods,
            Run::Stages,
            Run::Inputs,
            Run::RealReferences,
        ];
        let program = [
            Run::ProgramRounds,
            Run::ProgramAnswers,
            Run::ProgramAbouts,
            Run::ProgramVotes,
            Run::ProgramStage,
            Run::ProgramReferences,
            Run::ProgramValue,
        ];
        let mut all = [Run::BootCode; RUNS];
        let mut left: &mut [Run] = &mut all;
        let mut from_boot: &[Run] = &boot;
        let mut tables: &[Hart] = &Hart::ALL;
        let mut from_stored: &[Run] = &stored;
        let mut stack = 0;
        let mut harts: &[Hart] = &Hart::ALL;
        let mut of_hart = 0;
        let mut from_program: &[Run] = &program;
        let mut pieces: &[Piece] = &Piece::ALL;
        while let [slot, rest @ ..] = left {
            if let [run, more @ ..] = from_boot {
                *slot = *run;
                from_boot = more;
            } else if let [hart, more @ ..] = tables {
                *slot = Run::HartTable(*hart);
                tables = more;
            } else if let [run, more @ ..] = from_stored {
                *slot = *run;
                from_stored = more;
            } else if stack < USER_DOMAINS {
                *slot = Run::UserStack(UserStack::nth(stack));
                stack += 1;
            } else if let [hart, more @ ..] = harts {
                *slot = match of_hart {
                    0 => Run::HartCode(*hart),
                    1 => Run::HartUsers(*hart),
                    2 => Run::HartPieces(*hart),
                    3 => Run::HartGuard(*hart),
                    _ => Run::HartStack(*hart),
                };
                of_hart += 1;
                if of_hart == HART_RUNS {
                    of_hart = 0;
                    harts = more;
                }
            } else if let [run, more @ ..] = from_program {
                *slot = *run;
                from_program = more;
            } else if let [piece, more @ ..] = pieces {
                *slot = Run::ProgramStack(*piece);
                pieces = more;
            }
            left = rest;
        }
        all
    };

    /// The block the run lies in: the one table of where each run lies. Boot's pages and
    /// each hart's kernel's page table have block 0, where nothing writes once boot is over
    /// (`records/briefs/83`, decided 1); block 1 holds every stored thing and reference;
    /// each user domain's stack has a block of its own; and each hart's kernel's code and
    /// stack have a block of its own, which holds the code and page tables of the user
    /// domains that hart enters too (`records/briefs/80`, decided 1): what that kernel
    /// writes in repair lies in its own block, and in no other hart's. So no page a kernel
    /// writes, its stack among them, lies in the block of its own page table.
    const fn block(self) -> Block {
        match self {
            Run::BootCode | Run::BootGuard | Run::BootStack | Run::HartTable(_) => Block::Boot,
            Run::HartCode(hart)
            | Run::HartUsers(hart)
            | Run::HartPieces(hart)
            | Run::HartGuard(hart)
            | Run::HartStack(hart) => Block::Kernel(hart),
            Run::Rounds
            | Run::Answers
            | Run::Votes
            | Run::Instances
            | Run::StagePeriods
            | Run::Stages
            | Run::Inputs
            | Run::RealReferences => Block::Stored,
            Run::UserStack(stack) => Block::Stack(stack),
            Run::ProgramRounds
            | Run::ProgramAnswers
            | Run::ProgramAbouts
            | Run::ProgramVotes
            | Run::ProgramStage
            | Run::ProgramReferences => Block::ProgramStored,
            Run::ProgramValue => Block::ProgramValue,
            Run::ProgramStack(piece) => Block::ProgramStack(piece),
        }
    }

    /// The number of the run's first page.
    const fn start(self) -> usize {
        match self {
            Run::BootCode => BOOT_CODE_AT,
            Run::BootGuard => BOOT_GUARD_AT,
            Run::BootStack => BOOT_STACK_AT,
            Run::Rounds => ROUNDS_AT,
            Run::Answers => ANSWERS_AT,
            Run::Votes => VOTES_AT,
            Run::Instances => INSTANCES_AT,
            Run::StagePeriods => STAGE_PERIODS_AT,
            Run::Stages => STAGES_AT,
            Run::Inputs => INPUTS_AT,
            Run::RealReferences => REAL_REFERENCES_AT,
            Run::UserStack(stack) => {
                USER_STACKS_AT.saturating_add(stack.place().saturating_mul(USER_STACK_PAGES))
            }
            Run::HartTable(hart) => {
                KERNEL_TABLES_AT.saturating_add(hart.index().saturating_mul(PAGE_TABLE_PAGES))
            }
            Run::HartCode(hart) => hart_block_at(hart).saturating_add(HART_CODE_IN),
            Run::HartUsers(hart) => hart_block_at(hart).saturating_add(HART_USERS_IN),
            Run::HartPieces(hart) => hart_block_at(hart).saturating_add(hart_pieces_in(hart)),
            Run::HartGuard(hart) => hart_block_at(hart).saturating_add(hart_guard_in(hart)),
            Run::HartStack(hart) => hart_block_at(hart).saturating_add(hart_stack_in(hart)),
            Run::ProgramRounds => PROGRAM_ROUNDS_AT,
            Run::ProgramAnswers => PROGRAM_ANSWERS_AT,
            Run::ProgramAbouts => PROGRAM_ABOUTS_AT,
            Run::ProgramVotes => PROGRAM_VOTES_AT,
            Run::ProgramStage => PROGRAM_STAGE_AT,
            Run::ProgramReferences => PROGRAM_REFERENCES_AT,
            Run::ProgramValue => PROGRAM_VALUE_AT,
            Run::ProgramStack(piece) => {
                PIECE_STACKS_AT.saturating_add(piece.index().saturating_mul(USER_STACK_PAGES))
            }
        }
    }

    /// How many pages the run has.
    const fn pages(self) -> usize {
        match self {
            Run::BootCode => KERNEL_CODE_PAGES,
            Run::BootGuard => GUARD_PAGES,
            Run::BootStack => BOOT_STACK_PAGES,
            Run::Rounds => ROUND_PAGES,
            Run::Answers => ANSWER_PAGES,
            Run::Votes => VOTE_PAGES,
            Run::Instances => INSTANCE_PAGES,
            Run::StagePeriods | Run::Stages => STAGE_PAGES,
            Run::Inputs => INPUT_PAGES,
            Run::RealReferences => REAL_REFERENCE_PAGES,
            Run::UserStack(_) => USER_STACK_PAGES,
            Run::HartCode(_) => KERNEL_CODE_PAGES,
            Run::HartTable(_) => PAGE_TABLE_PAGES,
            Run::HartUsers(hart) => hart_users_pages(hart),
            Run::HartPieces(hart) => hart_pieces_pages(hart),
            Run::HartGuard(_) => GUARD_PAGES,
            Run::HartStack(_) => KERNEL_STACK_PAGES,
            Run::ProgramRounds => PROGRAM_ROUND_PAGES,
            Run::ProgramAnswers => PROGRAM_ANSWER_PAGES,
            Run::ProgramAbouts => PROGRAM_ABOUT_PAGES,
            Run::ProgramVotes => PROGRAM_VOTE_PAGES,
            Run::ProgramStage => PROGRAM_STAGE_PAGES,
            Run::ProgramReferences => PROGRAM_REFERENCE_PAGES,
            Run::ProgramValue => PROGRAM_VALUE_PAGES,
            Run::ProgramStack(_) => USER_STACK_PAGES,
        }
    }

    /// The run that holds page number `number`, and how far into it the page is.
    fn holding(number: usize) -> Option<(Run, usize)> {
        Run::ALL.into_iter().find_map(|run| {
            let within = number.checked_sub(run.start())?;
            (within < run.pages()).then_some((run, within))
        })
    }

    /// How many bytes from where the order begins in its block to just past its last page.
    /// It never saturates: the run ends inside [`PAGES`], which was added up exactly when
    /// compiled.
    const fn end(self) -> usize {
        self.start()
            .saturating_add(self.pages())
            .saturating_mul(PAGE_LEN)
    }
}

/// The number of the first page of `hart`'s block: its kernel's code's. One read of
/// [`HART_BLOCKS_AT`].
const fn hart_block_at(hart: Hart) -> usize {
    *hart.pick(&HART_BLOCKS_AT)
}

impl Run {
    /// Whether it is one of boot's runs: its code, the page below its stack, or its stack.
    const fn is_boot_s(self) -> bool {
        matches!(self, Run::BootCode | Run::BootGuard | Run::BootStack)
    }
}

/// Where each block's pages begin and end, by the block's number, of its runs that are not
/// boot's if `past_boot`, or of all of them: how many bytes from where the order begins in
/// it to its first such page, and to just past its last. A block with no such page begins
/// where it ends. Worked out when compiled, from the one table of where each run lies,
/// [`Run::block`].
const fn bounds_of(past_boot: bool) -> [(usize, usize); BLOCKS] {
    let mut bounds = [(0, 0); BLOCKS];
    let mut left: &mut [(usize, usize)] = &mut bounds;
    let mut blocks: &[Block] = &Block::ALL;
    while let ([slot, rest @ ..], [block, more @ ..]) = (left, blocks) {
        let (mut start, mut end) = (usize::MAX, 0);
        let mut runs: &[Run] = &Run::ALL;
        while let [run, others @ ..] = runs {
            if run.block().number() == block.number() && !(past_boot && run.is_boot_s()) {
                // It never saturates: every run starts inside `PAGES`, which was added up
                // exactly when compiled.
                let first = run.start().saturating_mul(PAGE_LEN);
                if first < start {
                    start = first;
                }
                if run.end() > end {
                    end = run.end();
                }
            }
            runs = others;
        }
        *slot = (if start < end { start } else { end }, end);
        left = rest;
        blocks = more;
    }
    bounds
}

/// Where each block's pages begin and end, by the block's number: how many bytes from where
/// the order begins in it to its first page, and to just past its last. Worked out once,
/// when compiled, so that asking it is one read of a constant.
const BOUNDS: [(usize, usize); BLOCKS] = bounds_of(false);

/// Where each block's pages that are not boot's begin and end, by the block's number: in
/// block 0, the harts' kernels' page tables, past boot's pages; in every other block, all
/// its pages. Worked out once, when compiled, so that asking it is one read of a constant.
const PAST_BOOT: [(usize, usize); BLOCKS] = bounds_of(true);

/// The entry of `table` for `block`. Every block's number is below [`BLOCKS`],
/// [`Block::ALL`] being each block at its number, so the entry is always there; the arm that
/// finds none gives a block with no page, and is never taken.
const fn entry_of(table: &[(usize, usize); BLOCKS], block: Block) -> (usize, usize) {
    match table.split_at_checked(block.number()) {
        Some((_, [bounds, ..])) => *bounds,
        _ => (0, 0),
    }
}

impl Block {
    /// Where its pages begin and end: its entry of [`BOUNDS`].
    const fn bounds(self) -> (usize, usize) {
        entry_of(&BOUNDS, self)
    }

    /// How many bytes from where the order begins in it to its first page that is not one of
    /// boot's: in block 0 the first page of H0's kernel's page table, just past boot's stack,
    /// and in every other block its first page. From there to [`Block::length`] lie its pages
    /// that are not boot's and nothing else, which a test holds. Worked out from the order
    /// when compiled: one read of [`PAST_BOOT`].
    pub const fn start_past_boot(self) -> usize {
        entry_of(&PAST_BOOT, self).0
    }

    /// How many bytes its pages take from where the order begins in it to just past its last
    /// page. Worked out from the order when compiled.
    pub const fn length(self) -> usize {
        self.bounds().1
    }

    /// How many bytes from where the order begins in it to its first page: its first page's
    /// number, in pages. From there to [`Block::length`] lie its pages and nothing else,
    /// since every block's pages are one run of numbers, which a test holds. Worked out from
    /// the order when compiled.
    pub const fn start(self) -> usize {
        self.bounds().0
    }
}

/// How many bytes from boot's start to just past the page of the order farthest from it in
/// memory, in whichever block it lies: every block's stretch, from block 0's beginning. That
/// is the last page of the order, the stack of the program's member 2, in the last block. Worked out from the
/// order when compiled.
pub const PAGES_END: usize = {
    let mut end = 0;
    let mut runs: &[Run] = &Run::ALL;
    while let [run, rest @ ..] = runs {
        let past = run.block().offset() + run.end();
        if past > end {
            end = past;
        }
        runs = rest;
    }
    end
};

/// A page that holds a stored thing of the map, or a stage: one of `protocol.md`'s stored
/// things, laid out so that each writer's and each instance's are apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stored {
    /// A hart's round number, at the start of the page.
    Round(Hart),
    /// The first and the second answer the observer in `by` writes for hart `copy`.
    Answers {
        /// The observer that writes them.
        by: Seat,
        /// The hart whose copies they are, and whose gate reads them.
        copy: Hart,
    },
    /// The vote hart `by` writes for hart `copy`.
    Vote {
        /// The hart that votes.
        by: Hart,
        /// The hart whose copy it is, and whose record reads it.
        copy: Hart,
    },
    /// One instance of a part: both its slots, labels and bytes.
    Instance {
        /// The part's row.
        row: Row,
        /// Whose instance.
        instance: Instance,
    },
    /// A doing's stage's period, at the start of the page.
    StagePeriod(Doing),
    /// A doing's stage's bytes.
    Stage(Doing),
    /// An input copy, at the start of the page.
    Input(CopyId),
}

impl Stored {
    /// Its run and its place in the run.
    fn place(self) -> (Run, usize) {
        match self {
            Stored::Round(hart) => (Run::Rounds, hart.index()),
            Stored::Answers { by, copy } => (Run::Answers, grid(by.index(), copy.index(), HARTS)),
            Stored::Vote { by, copy } => (Run::Votes, grid(by.index(), copy.index(), HARTS)),
            Stored::Instance { row, instance } => (
                Run::Instances,
                grid(row.number(), instance.index(), INSTANCES),
            ),
            Stored::StagePeriod(doing) => (Run::StagePeriods, doing_number(doing)),
            Stored::Stage(doing) => (Run::Stages, doing_number(doing)),
            Stored::Input(copy) => (Run::Inputs, copy.index()),
        }
    }

    /// The stored thing at place `index` of run `run`, or `None` for a run of no stored
    /// things or a place past its end.
    fn at(run: Run, index: usize) -> Option<Stored> {
        match run {
            Run::Rounds => Hart::from_index(index).map(Stored::Round),
            Run::Answers => {
                let (by, copy) = cell(index, HARTS)?;
                let (by, copy) = (Seat::from_index(by)?, Hart::from_index(copy)?);
                Some(Stored::Answers { by, copy })
            }
            Run::Votes => {
                let (by, copy) = cell(index, HARTS)?;
                let (by, copy) = (Hart::from_index(by)?, Hart::from_index(copy)?);
                Some(Stored::Vote { by, copy })
            }
            Run::Instances => {
                let (row, instance) = cell(index, INSTANCES)?;
                let (row, instance) = (Row::all().nth(row)?, Instance::from_index(instance)?);
                Some(Stored::Instance { row, instance })
            }
            Run::StagePeriods => doing_at(index).map(Stored::StagePeriod),
            Run::Stages => doing_at(index).map(Stored::Stage),
            Run::Inputs => CopyId::from_index(index).map(Stored::Input),
            Run::BootCode
            | Run::BootGuard
            | Run::BootStack
            | Run::RealReferences
            | Run::UserStack(_)
            | Run::HartCode(_)
            | Run::HartTable(_)
            | Run::HartUsers(_)
            | Run::HartPieces(_)
            | Run::HartGuard(_)
            | Run::HartStack(_)
            | Run::ProgramRounds
            | Run::ProgramAnswers
            | Run::ProgramAbouts
            | Run::ProgramVotes
            | Run::ProgramStage
            | Run::ProgramReferences
            | Run::ProgramValue
            | Run::ProgramStack(_) => None,
        }
    }
}

/// A page that holds a stored thing of a program: one of `programs.md`'s "Everything stored
/// for a program", laid out so that each writer's and each instance's are apart, as the
/// kernel's scope's are. All but its value lie in its block of stored things, and its value
/// in a block apart (`records/briefs/133`, decided 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramStored {
    /// A hart's round number for the program, at the start of the page.
    Round(Hart),
    /// The first and the second answer the observer of the program's ring in `by` writes for
    /// hart `copy`.
    Answers {
        /// The observer that writes them.
        by: Seat,
        /// The hart whose copies they are, and whose gate reads them.
        copy: Hart,
    },
    /// The answer the OS member `by` writes about the program for hart `copy`.
    About {
        /// The member of the OS's ring that writes it.
        by: Third,
        /// The hart whose copy it is, and whose gate reads it.
        copy: Hart,
    },
    /// The vote for the program hart `by` writes for hart `copy`.
    Vote {
        /// The hart that votes.
        by: Hart,
        /// The hart whose copy it is, and whose record reads it.
        copy: Hart,
    },
    /// The period the program's stage was last filled in, at the start of the page.
    StagePeriod,
    /// The stage's head: the period's keys, as the kernel took them.
    Head,
    /// The stage's body: the pattern at the fill, then what the step writes.
    Body,
    /// The program's value: both its slots, labels and bytes. Alone in its block.
    Value,
}

impl ProgramStored {
    /// Its run and its place in the run.
    fn place(self) -> (Run, usize) {
        match self {
            ProgramStored::Round(hart) => (Run::ProgramRounds, hart.index()),
            ProgramStored::Answers { by, copy } => {
                (Run::ProgramAnswers, grid(by.index(), copy.index(), HARTS))
            }
            ProgramStored::About { by, copy } => {
                (Run::ProgramAbouts, grid(by.index(), copy.index(), HARTS))
            }
            ProgramStored::Vote { by, copy } => {
                (Run::ProgramVotes, grid(by.index(), copy.index(), HARTS))
            }
            ProgramStored::StagePeriod => (Run::ProgramStage, 0),
            ProgramStored::Head => (Run::ProgramStage, 1),
            ProgramStored::Body => (Run::ProgramStage, 2),
            ProgramStored::Value => (Run::ProgramValue, 0),
        }
    }

    /// The stored thing of a program at place `index` of run `run`, or `None` for a run of
    /// none or a place past its end.
    fn at(run: Run, index: usize) -> Option<ProgramStored> {
        let pair = || cell(index, HARTS);
        match run {
            Run::ProgramRounds => Hart::from_index(index).map(ProgramStored::Round),
            Run::ProgramAnswers => {
                let (by, copy) = pair()?;
                let (by, copy) = (Seat::from_index(by)?, Hart::from_index(copy)?);
                Some(ProgramStored::Answers { by, copy })
            }
            Run::ProgramAbouts => {
                let (by, copy) = pair()?;
                let (by, copy) = (Third::from_index(by)?, Hart::from_index(copy)?);
                Some(ProgramStored::About { by, copy })
            }
            Run::ProgramVotes => {
                let (by, copy) = pair()?;
                let (by, copy) = (Hart::from_index(by)?, Hart::from_index(copy)?);
                Some(ProgramStored::Vote { by, copy })
            }
            Run::ProgramStage => [
                ProgramStored::StagePeriod,
                ProgramStored::Head,
                ProgramStored::Body,
            ]
            .get(index)
            .copied(),
            Run::ProgramValue => (index == 0).then_some(ProgramStored::Value),
            _ => None,
        }
    }
}

/// The run and the place in it of page `within` of a user domain's code and page table, its
/// code's pages and then its table's: in the run of the code and page tables of the user
/// domains its hart enters, at its place among them. `None` for a hart's kernel.
fn user_place(domain: Domain, within: usize) -> Option<(Run, usize)> {
    let hart = domain.entered_by()?;
    match domain {
        Domain::Program(piece) => Some((
            Run::HartPieces(hart),
            grid(piece.among_its_hart_s(), within, USER_PAGES),
        )),
        Domain::Observer(_) | Domain::Step(_) | Domain::HartKernel(_) => {
            let among = domain.among_its_hart_s()?;
            Some((Run::HartUsers(hart), grid(among, within, USER_PAGES)))
        }
    }
}

/// A doing's place among the doings: its step's row, then its side.
fn doing_number(doing: Doing) -> usize {
    grid(doing.row().number(), doing.side().index(), SIDES)
}

/// The doing at place `index` among the doings: the inverse of [`doing_number`].
fn doing_at(index: usize) -> Option<Doing> {
    let (row, side) = cell(index, SIDES)?;
    Some(Doing::new(Row::all().nth(row)?, Side::from_index(side)?))
}

/// One of boot's pages, in no domain: boot is a program of its own, with translation off
/// from its first instruction to its last (`harts.md`, "The harts"). No domain has leave on
/// one and no page table maps one. A hart's kernel's page of code or stack runs at the
/// address where boot's page of the same number lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boot {
    /// Page `nth` of boot's code, from zero: where the firmware enters the machine, and the
    /// address every kernel's code page `nth` is linked to run from.
    Code(usize),
    /// The page below boot's stack, which nothing maps.
    Guard,
    /// Page `nth` of boot's stack, counted up from its lowest page: the address every
    /// kernel's stack page `nth` is linked at.
    Stack(usize),
}

impl Boot {
    /// Its run and its place in the run, or `None` past the run's bound. Worked out when
    /// compiled where it is asked there: so boot's link and every kernel work out where
    /// boot's pages lie as they are compiled.
    const fn place(self) -> Option<(Run, usize)> {
        let (run, nth) = match self {
            Boot::Code(nth) => (Run::BootCode, nth),
            Boot::Guard => (Run::BootGuard, 0),
            Boot::Stack(nth) => (Run::BootStack, nth),
        };
        if nth < run.pages() {
            Some((run, nth))
        } else {
            None
        }
    }
}

/// What a page holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holds {
    /// A stored thing of the map, or a stage.
    Stored(Stored),
    /// Page `nth` of a domain's code.
    Code {
        /// Whose code.
        domain: Domain,
        /// Which of its pages, from zero.
        nth: usize,
    },
    /// Page `nth` of a domain's page table: its first table and its own lower tables.
    PageTable {
        /// Whose page table.
        domain: Domain,
        /// Which of its pages, from zero.
        nth: usize,
    },
    /// Page `nth` of a domain's stack, counted up from its lowest page.
    Stack {
        /// Whose stack.
        domain: Domain,
        /// Which of its pages, from zero.
        nth: usize,
    },
    /// One of boot's pages, in no domain.
    Boot(Boot),
    /// The page below this hart's kernel's stack, which is mapped for nobody.
    HartGuard(Hart),
    /// Page `nth` of a member's reference of a real thing: a run as long as the thing.
    Reference {
        /// The member that holds it.
        member: Third,
        /// The real thing it is a reference of.
        of: Real,
        /// Which of its pages, from zero.
        nth: usize,
    },
    /// A stored thing of the program.
    Program(ProgramStored),
    /// Page `nth` of an OS member's reference of a program's fixed thing: a run as long as
    /// the thing, a piece's code or page table.
    ProgramReference {
        /// The member of the OS's ring that holds it.
        member: Third,
        /// The program's fixed thing it is a reference of.
        of: ProgramFixed,
        /// Which of its pages, from zero.
        nth: usize,
    },
}

impl Holds {
    /// Its run and its place in the run, or `None` for a page past its owner's bound.
    fn place(self) -> Option<(Run, usize)> {
        match self {
            Holds::Stored(stored) => Some(stored.place()),
            // Each kind of domain is named in each arm, so no arm takes another's whatever
            // their order: a hart's kernel's code, page table and stack are each a run of its
            // own; a user domain's code and page table are its place in the run of those of
            // the user domains its hart enters, in that hart's block, and its stack a run of
            // its own.
            Holds::Code { domain, nth } => match domain {
                Domain::HartKernel(_) => self.kernel_place(),
                Domain::Observer(_) | Domain::Step(_) | Domain::Program(_)
                    if nth < USER_CODE_PAGES =>
                {
                    user_place(domain, nth)
                }
                Domain::Observer(_) | Domain::Step(_) | Domain::Program(_) => None,
            },
            Holds::Stack { domain, nth } => match domain {
                Domain::HartKernel(_) => self.kernel_place(),
                Domain::Observer(_) | Domain::Step(_) => {
                    let stack = UserStack::of(domain)?;
                    (nth < USER_STACK_PAGES).then_some((Run::UserStack(stack), nth))
                }
                Domain::Program(piece) => {
                    (nth < USER_STACK_PAGES).then_some((Run::ProgramStack(piece), nth))
                }
            },
            Holds::PageTable { domain, nth } => match domain {
                Domain::HartKernel(_) => self.kernel_place(),
                Domain::Observer(_) | Domain::Step(_) | Domain::Program(_)
                    if nth < PAGE_TABLE_PAGES =>
                {
                    user_place(domain, USER_CODE_PAGES.saturating_add(nth))
                }
                Domain::Observer(_) | Domain::Step(_) | Domain::Program(_) => None,
            },
            Holds::Boot(boot) => boot.place(),
            Holds::HartGuard(hart) => Some((Run::HartGuard(hart), 0)),
            Holds::Reference { member, of, nth } => (nth < of.pages()).then_some((
                Run::RealReferences,
                grid(member.index(), of.before().saturating_add(nth), REAL_PAGES),
            )),
            Holds::Program(stored) => Some(stored.place()),
            Holds::ProgramReference { member, of, nth } => (nth < of.pages()).then_some((
                Run::ProgramReferences,
                grid(
                    member.index(),
                    of.before().saturating_add(nth),
                    PROGRAM_REAL_PAGES,
                ),
            )),
        }
    }

    /// Its run and its place in the run, for a hart's kernel's own page: its code, page table
    /// or stack, each a run of its own. `None` past its bound and for every other page. The
    /// one place a kernel's own page is placed, and worked out when compiled where it is
    /// asked there: so each hart's kernel works its numbers out from which hart it is, where
    /// it is compiled, with nothing written by a build.
    const fn kernel_place(self) -> Option<(Run, usize)> {
        let (run, nth) = match self {
            Holds::Code {
                domain: Domain::HartKernel(hart),
                nth,
            } => (Run::HartCode(hart), nth),
            Holds::Stack {
                domain: Domain::HartKernel(hart),
                nth,
            } => (Run::HartStack(hart), nth),
            Holds::PageTable {
                domain: Domain::HartKernel(hart),
                nth,
            } => (Run::HartTable(hart), nth),
            Holds::Code {
                domain: Domain::Observer(_) | Domain::Step(_) | Domain::Program(_),
                ..
            }
            | Holds::Stack {
                domain: Domain::Observer(_) | Domain::Step(_) | Domain::Program(_),
                ..
            }
            | Holds::PageTable {
                domain: Domain::Observer(_) | Domain::Step(_) | Domain::Program(_),
                ..
            }
            | Holds::Stored(_)
            | Holds::Boot(_)
            | Holds::HartGuard(_)
            | Holds::Reference { .. }
            | Holds::Program(_)
            | Holds::ProgramReference { .. } => return None,
        };
        if nth < run.pages() {
            Some((run, nth))
        } else {
            None
        }
    }

    /// What the page at place `index` of run `run` holds, or `None` past its end.
    fn at(run: Run, index: usize) -> Option<Holds> {
        match run {
            Run::BootCode => Some(Holds::Boot(Boot::Code(index))),
            Run::BootGuard => Some(Holds::Boot(Boot::Guard)),
            Run::BootStack => Some(Holds::Boot(Boot::Stack(index))),
            Run::HartUsers(hart) => {
                let (among, within) = cell(index, USER_PAGES)?;
                let domain = Domain::users()
                    .filter(|user| user.entered_by() == Some(hart))
                    .nth(among)?;
                Some(match within.checked_sub(USER_CODE_PAGES) {
                    None => Holds::Code {
                        domain,
                        nth: within,
                    },
                    Some(nth) => Holds::PageTable { domain, nth },
                })
            }
            Run::UserStack(stack) => Some(Holds::Stack {
                domain: stack.domain()?,
                nth: index,
            }),
            Run::HartCode(hart) => Some(Holds::Code {
                domain: Domain::HartKernel(hart),
                nth: index,
            }),
            Run::HartTable(hart) => Some(Holds::PageTable {
                domain: Domain::HartKernel(hart),
                nth: index,
            }),
            Run::HartGuard(hart) => Some(Holds::HartGuard(hart)),
            Run::HartStack(hart) => Some(Holds::Stack {
                domain: Domain::HartKernel(hart),
                nth: index,
            }),
            Run::RealReferences => {
                let (member, within) = cell(index, REAL_PAGES)?;
                let member = Third::from_index(member)?;
                let (of, nth) = Real::at(within)?;
                Some(Holds::Reference { member, of, nth })
            }
            Run::Rounds
            | Run::Answers
            | Run::Votes
            | Run::Instances
            | Run::StagePeriods
            | Run::Stages
            | Run::Inputs => Stored::at(run, index).map(Holds::Stored),
            Run::HartPieces(hart) => {
                let (among, within) = cell(index, USER_PAGES)?;
                let piece = Piece::ALL
                    .into_iter()
                    .filter(|piece| piece.hart() == hart)
                    .nth(among)?;
                let domain = Domain::Program(piece);
                Some(match within.checked_sub(USER_CODE_PAGES) {
                    None => Holds::Code {
                        domain,
                        nth: within,
                    },
                    Some(nth) => Holds::PageTable { domain, nth },
                })
            }
            Run::ProgramReferences => {
                let (member, within) = cell(index, PROGRAM_REAL_PAGES)?;
                let member = Third::from_index(member)?;
                let (of, nth) = ProgramFixed::at(within)?;
                Some(Holds::ProgramReference { member, of, nth })
            }
            Run::ProgramStack(piece) => Some(Holds::Stack {
                domain: Domain::Program(piece),
                nth: index,
            }),
            Run::ProgramRounds
            | Run::ProgramAnswers
            | Run::ProgramAbouts
            | Run::ProgramVotes
            | Run::ProgramStage
            | Run::ProgramValue => ProgramStored::at(run, index).map(Holds::Program),
        }
    }
}

/// A page of the table, with its number in the order and the block it lies in: a page
/// cannot be placed without its block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page {
    number: usize,
    holds: Holds,
    block: Block,
}

impl Page {
    /// Every page, in the order, which is the order they are to lie in, in memory.
    pub fn all() -> impl Iterator<Item = Page> {
        Run::ALL
            .into_iter()
            .flat_map(|run| Page::in_run_of(run, 0..PAGES))
    }

    /// Every page of `block` whose number lies in `numbers`, in rising order of number: a
    /// run of the block at a time, each page asked once, and no page of another block
    /// asked at all.
    pub fn in_block(block: Block, numbers: Range<usize>) -> impl Iterator<Item = Page> {
        Run::ALL
            .into_iter()
            .filter(move |run| run.block() == block)
            .flat_map(move |run| Page::in_run_of(run, numbers.clone()))
    }

    /// Every page of `run` whose number lies in `numbers`, in rising order.
    fn in_run_of(run: Run, numbers: Range<usize>) -> impl Iterator<Item = Page> {
        let start = run.start();
        let from = numbers.start.max(start);
        let to = numbers.end.min(run.start().saturating_add(run.pages()));
        (from..to).filter_map(move |number| {
            let index = number.checked_sub(start)?;
            Some(Page::in_run(run, index, Holds::at(run, index)?))
        })
    }

    /// The page with number `number` in the order, or `None` at or past [`PAGES`].
    pub fn at(number: usize) -> Option<Page> {
        let (run, index) = Run::holding(number)?;
        let holds = Holds::at(run, index)?;
        Some(Page {
            number,
            holds,
            block: run.block(),
        })
    }

    /// The page that holds `holds`, or `None` if that is past its owner's bound.
    pub fn of(holds: Holds) -> Option<Page> {
        let (run, index) = holds.place()?;
        Some(Page::in_run(run, index, holds))
    }

    /// The page that holds `holds`, for a hart's kernel's own page: its code, page table or
    /// stack. The page [`Page::of`] gives, and `None` past its bound and for every other
    /// page. It is a `const fn`, so a hart's kernel works out where its own pages lie as it
    /// is compiled.
    pub const fn of_kernel(holds: Holds) -> Option<Page> {
        match holds.kernel_place() {
            Some((run, index)) => Some(Page::in_run(run, index, holds)),
            None => None,
        }
    }

    /// The page of boot's that is `boot`. The page [`Page::of`] gives, and `None` past its
    /// run's bound. It is a `const fn`, so boot's link and every kernel work out where boot's
    /// pages lie as they are compiled.
    pub const fn of_boot(boot: Boot) -> Option<Page> {
        match boot.place() {
            Some((run, index)) => Some(Page::in_run(run, index, Holds::Boot(boot))),
            None => None,
        }
    }

    /// The page that holds a stored thing. Every stored thing has one.
    pub fn of_stored(stored: Stored) -> Page {
        let (run, index) = stored.place();
        Page::in_run(run, index, Holds::Stored(stored))
    }

    /// The first page of `real`'s run: page 0 of its domain's code or page table, a user
    /// domain's or a hart's kernel's. Every real thing has one.
    pub fn of_real(real: Real) -> Page {
        // A user domain's place among the user domains is worked out from its owner, as
        // `Domain::users` orders them: the observers in seat order, then the doings. Its
        // place among those its hart enters is then one read of a constant, which every
        // place below the user domains has: the arm that finds none, past them, gives the
        // first and is never taken. A test holds this page to the one `Page::of` gives.
        let user = |place: usize, hart| {
            let among = among_at(place).unwrap_or(0);
            (Run::HartUsers(hart), grid(among, 0, USER_PAGES))
        };
        let doing = |doing| OBSERVERS.saturating_add(doing_number(doing));
        let (run, index) = match (real.fixed().kind(), real.fixed().owner()) {
            (Kind::Code, Owner::Kernel(hart)) => (Run::HartCode(hart), 0),
            (Kind::PageTable, Owner::Kernel(hart)) => (Run::HartTable(hart), 0),
            (Kind::Code, Owner::Observer(seat)) => user(seat.index(), seat.hart()),
            (Kind::PageTable, Owner::Observer(seat)) => {
                let (run, at) = user(seat.index(), seat.hart());
                (run, at.saturating_add(USER_CODE_PAGES))
            }
            (Kind::Code, Owner::Doing(of)) => user(doing(of), of.hart()),
            (Kind::PageTable, Owner::Doing(of)) => {
                let (run, at) = user(doing(of), of.hart());
                (run, at.saturating_add(USER_CODE_PAGES))
            }
        };
        Page::in_run(run, index, real.holds(0))
    }

    /// The first page of `member`'s reference of `real`. Every real thing has one with each
    /// member.
    pub fn of_reference(member: Third, real: Real) -> Page {
        let index = grid(member.index(), real.before(), REAL_PAGES);
        let holds = Holds::Reference {
            member,
            of: real,
            nth: 0,
        };
        Page::in_run(Run::RealReferences, index, holds)
    }

    /// The page that holds a stored thing of a program. Every one has one.
    pub fn of_program_stored(stored: ProgramStored) -> Page {
        let (run, index) = stored.place();
        Page::in_run(run, index, Holds::Program(stored))
    }

    /// The first page of a program's fixed thing's run: page 0 of its piece's code or page
    /// table, in the block of the hart that enters the piece. Every one has one; a test holds
    /// it to the page [`Page::of`] gives.
    pub fn of_program_fixed(fixed: ProgramFixed) -> Page {
        let piece = fixed.piece();
        let domain = Domain::Program(piece);
        let (first, holds) = match fixed.kind() {
            Kind::Code => (0, Holds::Code { domain, nth: 0 }),
            Kind::PageTable => (USER_CODE_PAGES, Holds::PageTable { domain, nth: 0 }),
        };
        let index = grid(piece.among_its_hart_s(), first, USER_PAGES);
        Page::in_run(Run::HartPieces(piece.hart()), index, holds)
    }

    /// The first page of the OS member `member`'s reference of a program's fixed thing. Every
    /// one has one with each member.
    pub fn of_program_reference(member: Third, fixed: ProgramFixed) -> Page {
        let index = grid(member.index(), fixed.before(), PROGRAM_REAL_PAGES);
        let holds = Holds::ProgramReference {
            member,
            of: fixed,
            nth: 0,
        };
        Page::in_run(Run::ProgramReferences, index, holds)
    }

    /// The page at place `index` of run `run`, which holds `holds`. Its number is the run's
    /// start and the place: it never saturates, since every place is inside its run and
    /// every run inside [`PAGES`], which was added up exactly when compiled.
    const fn in_run(run: Run, index: usize, holds: Holds) -> Page {
        Page {
            number: run.start().saturating_add(index),
            holds,
            block: run.block(),
        }
    }

    /// Its number in the order, from zero.
    pub const fn number(self) -> usize {
        self.number
    }

    /// What it holds.
    pub const fn holds(self) -> Holds {
        self.holds
    }

    /// The block it lies in: its run's.
    pub const fn block(self) -> Block {
        self.block
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    extern crate alloc;

    use super::*;
    use crate::fixed::Fixed;
    use crate::map::Name;
    use alloc::vec;
    use alloc::vec::Vec;

    /// The machine's page is 4 KiB: an address's low twelve bits are its place in the page,
    /// and the bits above them its page number. Written out, from the RISC-V privileged
    /// specification.
    #[test]
    fn an_address_shifted_down_twelve_bits_is_its_page_number() {
        assert_eq!(PAGE_SHIFT, 12);
        assert_eq!(1 << PAGE_SHIFT, PAGE_LEN);
        assert_eq!(0x8020_0FFF_usize >> PAGE_SHIFT, 0x80200);
    }

    #[test]
    fn every_page_is_gone_through_once_numbered_from_zero_in_the_order() {
        let mut count = 0;
        for (number, page) in Page::all().enumerate() {
            assert_eq!(page.number(), number, "{page:?}");
            let same = Page::all().filter(|other| other.holds() == page.holds());
            assert_eq!(same.count(), 1, "{page:?}");
            count += 1;
        }
        assert_eq!(count, PAGES);
    }

    #[test]
    fn the_pages_of_a_block_by_their_numbers_are_those_of_every_page_in_it_and_no_other() {
        let blocks = (0..crate::block::BLOCKS).map(|number| Block::at(number).unwrap());
        let mut seen = 0;
        for block in blocks {
            for numbers in [
                0..PAGES,
                0..512,
                512..1024,
                1024..1536,
                100..1250,
                1290..4000,
            ] {
                let want = Page::all()
                    .filter(|page| page.block() == block && numbers.contains(&page.number()));
                assert!(
                    Page::in_block(block, numbers.clone()).eq(want),
                    "{block:?} {numbers:?}"
                );
                seen += Page::in_block(block, numbers).count();
            }
        }
        assert!(seen > PAGES);
    }

    #[test]
    fn a_page_is_found_by_what_it_holds_and_by_its_number() {
        let mut seen = 0;
        for page in Page::all() {
            assert_eq!(Page::of(page.holds()), Some(page));
            assert_eq!(Page::at(page.number()), Some(page));
            if let Holds::Stored(stored) = page.holds() {
                assert_eq!(Page::of_stored(stored), page);
            }
            seen += 1;
        }
        assert_eq!(seen, PAGES);
        for past in [PAGES, PAGES + 1, usize::MAX] {
            assert_eq!(Page::at(past), None, "{past}");
        }
    }

    /// Whether `holds` is a hart's kernel's own page, written out: its code, page table or
    /// stack.
    fn a_kernel_s_own(holds: Holds) -> bool {
        matches!(
            holds,
            Holds::Code {
                domain: Domain::HartKernel(_),
                ..
            } | Holds::Stack {
                domain: Domain::HartKernel(_),
                ..
            } | Holds::PageTable {
                domain: Domain::HartKernel(_),
                ..
            }
        )
    }

    #[test]
    fn a_kernel_s_own_page_is_the_page_that_holds_it_and_no_other_page_is_one() {
        let mut seen = 0;
        for page in Page::all() {
            if a_kernel_s_own(page.holds()) {
                assert_eq!(Page::of_kernel(page.holds()), Some(page), "{page:?}");
                seen += 1;
            } else {
                assert_eq!(Page::of_kernel(page.holds()), None, "{page:?}");
            }
        }
        // Each hart's kernel's 128 pages of code, 19 of page table and 32 of stack.
        assert_eq!(seen, 4 * (128 + 19 + 32));
        let domain = Domain::HartKernel(Hart::H3);
        for holds in [
            Holds::Code { domain, nth: 128 },
            Holds::Stack { domain, nth: 32 },
            Holds::PageTable { domain, nth: 19 },
        ] {
            assert_eq!(Page::of_kernel(holds), None, "{holds:?}");
        }
    }

    /// Whether `holds` is one of boot's pages, written out: its code, the page below its
    /// stack, or its stack.
    fn boot_s(holds: Holds) -> Option<Boot> {
        match holds {
            Holds::Boot(boot) => Some(boot),
            _ => None,
        }
    }

    #[test]
    fn boot_s_pages_are_its_code_the_page_below_its_stack_and_its_stack_in_no_domain() {
        let mut seen = [0; 3];
        for page in Page::all() {
            if let Some(boot) = boot_s(page.holds()) {
                assert_eq!(Page::of_boot(boot), Some(page), "{page:?}");
                let at = match boot {
                    Boot::Code(_) => 0,
                    Boot::Guard => 1,
                    Boot::Stack(_) => 2,
                };
                seen[at] += 1;
            }
        }
        assert_eq!(seen, [128, 1, 48]);
        for past in [Boot::Code(128), Boot::Stack(48)] {
            assert_eq!(Page::of_boot(past), None, "{past:?}");
            assert_eq!(Page::of(Holds::Boot(past)), None, "{past:?}");
        }
    }

    /// Boot's own pages are found as boot and every kernel are compiled: boot's link and every
    /// kernel's addresses are worked out from them there.
    #[test]
    fn boot_s_page_is_found_when_compiled() {
        const TOP: Option<Page> = Page::of_boot(Boot::Stack(47));
        assert_eq!(TOP, Page::of(Holds::Boot(Boot::Stack(47))));
        assert_eq!(TOP.map(Page::number), Some(128 + 1 + 47));
    }

    /// Each user domain's page table begins just past its code, in the block of the hart
    /// that enters it, a program's piece's as the kernel's scope's: the coordinator's code at
    /// page 2871, past H0's kernel's code, and its table at 2887; the program's coordinator's
    /// code at 2941, past the coordinator's and side A's step's, and its table at 2957.
    #[test]
    fn each_user_domain_s_page_table_begins_just_past_its_code_in_its_hart_s_block() {
        for domain in Domain::entered() {
            let last_code = Page::of(Holds::Code { domain, nth: 15 }).unwrap();
            let first_table = Page::of(Holds::PageTable { domain, nth: 0 }).unwrap();
            assert_eq!(last_code.number() + 1, first_table.number(), "{domain:?}");
            let hart = domain.entered_by().unwrap();
            let kernel = Page::of(Holds::Code {
                domain: Domain::HartKernel(hart),
                nth: 0,
            })
            .unwrap();
            assert_eq!(first_table.block(), kernel.block(), "{domain:?}");
        }
        let coordinator = Domain::Observer(Seat::Coordinator);
        let code = Page::of(Holds::Code {
            domain: coordinator,
            nth: 0,
        });
        let table = Page::of(Holds::PageTable {
            domain: coordinator,
            nth: 0,
        });
        assert_eq!(
            (code.map(Page::number), table.map(Page::number)),
            (Some(2871), Some(2887))
        );
        let theirs = Domain::Program(Piece::Observer(Seat::Coordinator));
        let code = Page::of(Holds::Code {
            domain: theirs,
            nth: 0,
        });
        let table = Page::of(Holds::PageTable {
            domain: theirs,
            nth: 0,
        });
        assert_eq!(
            (code.map(Page::number), table.map(Page::number)),
            (Some(2941), Some(2957))
        );
    }

    /// A kernel's own pages are found as the kernel is compiled: each hart's kernel works its
    /// numbers out there, from the one thing its source says, which hart it is.
    #[test]
    fn a_kernel_s_own_page_is_found_when_compiled() {
        const TABLE: Option<Page> = Page::of_kernel(Holds::PageTable {
            domain: Domain::HartKernel(Hart::H2),
            nth: 0,
        });
        let table = Holds::PageTable {
            domain: Domain::HartKernel(Hart::H2),
            nth: 0,
        };
        assert_eq!(TABLE, Page::of(table));
    }

    #[test]
    fn no_page_lies_past_its_owner_s_bound() {
        for domain in Domain::all() {
            let (code, stack) = if domain.is_user() {
                (USER_CODE_PAGES, USER_STACK_PAGES)
            } else {
                (KERNEL_CODE_PAGES, KERNEL_STACK_PAGES)
            };
            let within = [
                Holds::Code {
                    domain,
                    nth: code - 1,
                },
                Holds::Stack {
                    domain,
                    nth: stack - 1,
                },
                Holds::PageTable {
                    domain,
                    nth: PAGE_TABLE_PAGES - 1,
                },
            ];
            for holds in within {
                assert!(Page::of(holds).is_some(), "{holds:?}");
            }
            let past = [
                Holds::Code { domain, nth: code },
                Holds::Stack { domain, nth: stack },
                Holds::PageTable {
                    domain,
                    nth: PAGE_TABLE_PAGES,
                },
            ];
            for holds in past {
                assert_eq!(Page::of(holds), None, "{holds:?}");
            }
        }
    }

    /// The whole order, written out: each run in turn, and how many pages it has. The
    /// kernel's link and the page tables rest on it.
    const ORDER: &[(Run, usize)] = &[
        (Run::BootCode, 128),
        (Run::BootGuard, 1),
        (Run::BootStack, 48),
        // Each hart's kernel's page table, in block 0 with boot's pages.
        (Run::HartTable(Hart::H0), 19),
        (Run::HartTable(Hart::H1), 19),
        (Run::HartTable(Hart::H2), 19),
        (Run::HartTable(Hart::H3), 19),
        (Run::Rounds, 4),
        (Run::Answers, 16),
        (Run::Votes, 16),
        (Run::Instances, 5),
        (Run::StagePeriods, 2),
        (Run::Stages, 2),
        (Run::Inputs, 3),
        (Run::RealReferences, 2394),
        (Run::UserStack(UserStack::nth(0)), 8),
        (Run::UserStack(UserStack::nth(1)), 8),
        (Run::UserStack(UserStack::nth(2)), 8),
        (Run::UserStack(UserStack::nth(3)), 8),
        (Run::UserStack(UserStack::nth(4)), 8),
        (Run::UserStack(UserStack::nth(5)), 8),
        // H0's block: its kernel's code and stack, the coordinator's and side A's step's
        // code and page tables, 2 * (16 + 19), and the program's coordinator's, 16 + 19.
        (Run::HartCode(Hart::H0), 128),
        (Run::HartUsers(Hart::H0), 70),
        (Run::HartPieces(Hart::H0), 35),
        (Run::HartGuard(Hart::H0), 1),
        (Run::HartStack(Hart::H0), 32),
        // H1's: its kernel's, member 0's and the program's member 0's.
        (Run::HartCode(Hart::H1), 128),
        (Run::HartUsers(Hart::H1), 35),
        (Run::HartPieces(Hart::H1), 35),
        (Run::HartGuard(Hart::H1), 1),
        (Run::HartStack(Hart::H1), 32),
        // H2's: its kernel's, member 1's and side B's step's, and the program's step's and
        // its member 1's.
        (Run::HartCode(Hart::H2), 128),
        (Run::HartUsers(Hart::H2), 70),
        (Run::HartPieces(Hart::H2), 70),
        (Run::HartGuard(Hart::H2), 1),
        (Run::HartStack(Hart::H2), 32),
        // H3's: its kernel's, member 2's and the program's member 2's.
        (Run::HartCode(Hart::H3), 128),
        (Run::HartUsers(Hart::H3), 35),
        (Run::HartPieces(Hart::H3), 35),
        (Run::HartGuard(Hart::H3), 1),
        (Run::HartStack(Hart::H3), 32),
        // The program's block of stored things: its round numbers, its ring's answers, the
        // OS members' answers about it, the votes for it, its stage's period, head and body,
        // and the OS members' references of its ten fixed things, 3 * 5 * (16 + 19).
        (Run::ProgramRounds, 4),
        (Run::ProgramAnswers, 16),
        (Run::ProgramAbouts, 12),
        (Run::ProgramVotes, 16),
        (Run::ProgramStage, 3),
        (Run::ProgramReferences, 525),
        // Its value's block, one page.
        (Run::ProgramValue, 1),
        // Its pieces' stacks, each in a block of its own, in the order of its pieces.
        (Run::ProgramStack(Piece::Step), 8),
        (Run::ProgramStack(Piece::Observer(Seat::Coordinator)), 8),
        (
            Run::ProgramStack(Piece::Observer(Seat::Member(Third::Zero))),
            8,
        ),
        (
            Run::ProgramStack(Piece::Observer(Seat::Member(Third::One))),
            8,
        ),
        (
            Run::ProgramStack(Piece::Observer(Seat::Member(Third::Two))),
            8,
        ),
    ];

    /// The run a page of `holds` belongs in, from what it holds alone: every variant of
    /// [`Run`] is named here, so a run missing from [`Run::ALL`] loses its pages.
    fn run_of(holds: Holds) -> Run {
        match holds {
            Holds::Code {
                domain: Domain::HartKernel(hart),
                ..
            } => Run::HartCode(hart),
            Holds::PageTable {
                domain: Domain::HartKernel(hart),
                ..
            } => Run::HartTable(hart),
            Holds::HartGuard(hart) => Run::HartGuard(hart),
            Holds::Stack {
                domain: Domain::HartKernel(hart),
                ..
            } => Run::HartStack(hart),
            Holds::Boot(Boot::Code(_)) => Run::BootCode,
            Holds::Boot(Boot::Guard) => Run::BootGuard,
            Holds::Boot(Boot::Stack(_)) => Run::BootStack,
            Holds::Stored(Stored::Round(_)) => Run::Rounds,
            Holds::Stored(Stored::Answers { .. }) => Run::Answers,
            Holds::Stored(Stored::Vote { .. }) => Run::Votes,
            Holds::Stored(Stored::Instance { .. }) => Run::Instances,
            Holds::Stored(Stored::StagePeriod(_)) => Run::StagePeriods,
            Holds::Stored(Stored::Stage(_)) => Run::Stages,
            Holds::Stored(Stored::Input(_)) => Run::Inputs,
            Holds::Reference { .. } => Run::RealReferences,
            Holds::Code {
                domain: Domain::Program(piece),
                ..
            }
            | Holds::PageTable {
                domain: Domain::Program(piece),
                ..
            } => Run::HartPieces(piece.hart()),
            Holds::Code { domain, .. } | Holds::PageTable { domain, .. } => {
                Run::HartUsers(domain.entered_by().unwrap())
            }
            Holds::Stack {
                domain: Domain::Program(piece),
                ..
            } => Run::ProgramStack(piece),
            Holds::Stack { domain, .. } => Run::UserStack(UserStack::of(domain).unwrap()),
            Holds::Program(ProgramStored::Round(_)) => Run::ProgramRounds,
            Holds::Program(ProgramStored::Answers { .. }) => Run::ProgramAnswers,
            Holds::Program(ProgramStored::About { .. }) => Run::ProgramAbouts,
            Holds::Program(ProgramStored::Vote { .. }) => Run::ProgramVotes,
            Holds::Program(
                ProgramStored::StagePeriod | ProgramStored::Head | ProgramStored::Body,
            ) => Run::ProgramStage,
            Holds::Program(ProgramStored::Value) => Run::ProgramValue,
            Holds::ProgramReference { .. } => Run::ProgramReferences,
        }
    }

    /// What each page holds, in the order, written out run by run: inside a run, by the
    /// first of its two indexes and then the second.
    fn written_out() -> impl Iterator<Item = Holds> {
        let stored =
            Hart::ALL
                .map(Stored::Round)
                .into_iter()
                .chain(
                    Seat::ALL
                        .into_iter()
                        .flat_map(|by| Hart::ALL.map(|copy| Stored::Answers { by, copy })),
                )
                .chain(
                    Hart::ALL
                        .into_iter()
                        .flat_map(|by| Hart::ALL.map(|copy| Stored::Vote { by, copy })),
                )
                .chain(Row::all().flat_map(|row| {
                    Instance::ALL.map(|instance| Stored::Instance { row, instance })
                }))
                .chain(Doing::all().map(Stored::StagePeriod))
                .chain(Doing::all().map(Stored::Stage))
                .chain(CopyId::ALL.map(Stored::Input));

        // Each member's references of the real things: the observers' code and page table
        // in seat order, the steps' in side order, then each hart's kernel's in the order of
        // the harts, each its run.
        let reals = || {
            Seat::ALL
                .map(Domain::Observer)
                .into_iter()
                .chain(Doing::all().map(Domain::Step))
                .chain(Hart::ALL.map(Domain::HartKernel))
                .flat_map(|domain| {
                    let code = if domain.is_user() { 16 } else { 128 };
                    [(domain, Kind::Code, code), (domain, Kind::PageTable, 19)]
                })
        };
        let references = Third::ALL.into_iter().flat_map(move |member| {
            reals().flat_map(move |(domain, kind, pages)| {
                let of = real_of(domain, kind);
                (0..pages).map(move |nth| Holds::Reference { member, of, nth })
            })
        });
        let program = Hart::ALL
            .map(ProgramStored::Round)
            .into_iter()
            .chain(
                Seat::ALL
                    .into_iter()
                    .flat_map(|by| Hart::ALL.map(|copy| ProgramStored::Answers { by, copy })),
            )
            .chain(
                Third::ALL
                    .into_iter()
                    .flat_map(|by| Hart::ALL.map(|copy| ProgramStored::About { by, copy })),
            )
            .chain(
                Hart::ALL
                    .into_iter()
                    .flat_map(|by| Hart::ALL.map(|copy| ProgramStored::Vote { by, copy })),
            )
            .chain([
                ProgramStored::StagePeriod,
                ProgramStored::Head,
                ProgramStored::Body,
            ]);
        // Each OS member's references of the program's things: each piece's code and page
        // table, the step's first, then the observers' in seat order, each its run.
        let program_references = Third::ALL.into_iter().flat_map(|member| {
            crate::program::Fixed::all().flat_map(move |of| {
                let pages = match of.kind() {
                    Kind::Code => 16,
                    Kind::PageTable => 19,
                };
                (0..pages).map(move |nth| Holds::ProgramReference { member, of, nth })
            })
        });
        // Boot's code, the page below its stack and its stack, in no domain; then each
        // hart's kernel's page table, with them in block 0.
        (0..128)
            .map(|nth| Holds::Boot(Boot::Code(nth)))
            .chain([Holds::Boot(Boot::Guard)])
            .chain((0..48).map(|nth| Holds::Boot(Boot::Stack(nth))))
            .chain(Hart::ALL.into_iter().flat_map(|hart| {
                let domain = Domain::HartKernel(hart);
                (0..19).map(move |nth| Holds::PageTable { domain, nth })
            }))
            .chain(stored.map(Holds::Stored))
            .chain(references)
            .chain(
                Domain::users()
                    .flat_map(|domain| (0..8).map(move |nth| Holds::Stack { domain, nth })),
            )
            // Each hart's block, after every other page: its kernel's code; the code and
            // then the page table of each user domain and each of the program's pieces it
            // enters, from `protocol.md`'s "Who is where" and the step table, written out;
            // then the page below its kernel's stack, and its stack.
            .chain(Hart::ALL.into_iter().flat_map(|hart| {
                let domain = Domain::HartKernel(hart);
                (0..128)
                    .map(move |nth| Holds::Code { domain, nth })
                    .chain(entered_by(hart).into_iter().flat_map(|user| {
                        (0..16)
                            .map(move |nth| Holds::Code { domain: user, nth })
                            .chain((0..19).map(move |nth| Holds::PageTable { domain: user, nth }))
                    }))
                    .chain([Holds::HartGuard(hart)])
                    .chain((0..32).map(move |nth| Holds::Stack { domain, nth }))
            }))
            // The program's blocks, after the harts': its stored things, its value, and each
            // of its pieces' stacks.
            .chain(program.map(Holds::Program))
            .chain(program_references)
            .chain([Holds::Program(ProgramStored::Value)])
            .chain(
                Domain::programs()
                    .flat_map(|domain| (0..8).map(move |nth| Holds::Stack { domain, nth })),
            )
    }

    /// The user domains `hart` enters, in the order of the user domains, then the program's
    /// pieces it enters, in the order of its pieces, written out from `protocol.md`'s "Who is
    /// where", the step table for the counter and `records/briefs/130`, decided 8.
    fn entered_by(hart: Hart) -> Vec<Domain> {
        let row = Row::all().next().unwrap();
        let step = |side| Domain::Step(Doing::new(row, side));
        let program = |seat| Domain::Program(Piece::Observer(seat));
        match hart {
            Hart::H0 => vec![
                Domain::Observer(Seat::Coordinator),
                step(Side::A),
                program(Seat::Coordinator),
            ],
            Hart::H1 => vec![
                Domain::Observer(Seat::Member(Third::Zero)),
                program(Seat::Member(Third::Zero)),
            ],
            Hart::H2 => vec![
                Domain::Observer(Seat::Member(Third::One)),
                step(Side::B),
                Domain::Program(Piece::Step),
                program(Seat::Member(Third::One)),
            ],
            Hart::H3 => vec![
                Domain::Observer(Seat::Member(Third::Two)),
                program(Seat::Member(Third::Two)),
            ],
        }
    }

    /// The real thing that is `kind` of `domain`.
    fn real_of(domain: Domain, kind: Kind) -> Real {
        Real::all()
            .find(|real| real.domain() == domain && real.fixed().kind() == kind)
            .unwrap()
    }

    #[test]
    fn the_pages_lie_in_the_order_written_out_and_each_name_in_the_page_of_its_number() {
        for name in Name::all() {
            let page = name.in_page().page();
            assert_eq!(Page::at(page.number()), Some(page), "{name:?}");
        }
        assert!(ORDER.iter().map(|(run, _)| *run).eq(Run::ALL));
        let mut pages = Page::all();
        for (run, count) in ORDER.iter().copied() {
            assert_eq!(run.pages(), count, "{run:?}");
            for nth in 0..count {
                let page = pages.next().unwrap();
                assert_eq!(run_of(page.holds()), run, "{run:?} page {nth}: {page:?}");
            }
        }
        assert_eq!(pages.next(), None);
        let mut want = written_out();
        for page in Page::all() {
            assert_eq!(Some(page.holds()), want.next(), "{page:?}");
        }
        assert_eq!(want.next(), None);
    }

    #[test]
    fn boot_s_code_comes_first_then_the_page_below_its_stack_then_its_stack() {
        let mut pages = Page::all();
        for nth in 0..KERNEL_CODE_PAGES {
            assert_eq!(pages.next().unwrap().holds(), Holds::Boot(Boot::Code(nth)));
        }
        assert_eq!(pages.next().unwrap().holds(), Holds::Boot(Boot::Guard));
        for nth in 0..BOOT_STACK_PAGES {
            assert_eq!(pages.next().unwrap().holds(), Holds::Boot(Boot::Stack(nth)));
        }
    }

    /// How many pages of each kind counted one each there are, in the order [`kind`]
    /// numbers them from zero: each kind of stored thing, then the page below boot's stack,
    /// then the page below each hart's kernel's, then boot's code and boot's stack.
    const ONE_EACH: &[usize] = &[
        HARTS,
        OBSERVERS * HARTS,
        HARTS * HARTS,
        PARTS * INSTANCES,
        STEPS * SIDES,
        STEPS * SIDES,
        MEMBERS * REAL_PAGES,
        1,
        HARTS,
        128,
        48,
        3,
    ];

    /// Every owner of code, a page table and a stack: every domain.
    const OWNERS: usize = crate::domain::DOMAINS;

    /// Every owner, in the order [`kind`] numbers them.
    fn owners() -> impl Iterator<Item = Domain> {
        Domain::all()
    }

    // Where [`kind`] numbers the real pages: past the kinds counted one each, code, then
    // page tables, then stacks, each with one number for each owner.
    const CODE_KINDS: usize = ONE_EACH.len();
    const PAGE_TABLE_KINDS: usize = CODE_KINDS + OWNERS;
    const STACK_KINDS: usize = PAGE_TABLE_KINDS + OWNERS;
    // And past them the program's stored things, then the OS members' references of its
    // fixed things.
    const PROGRAM_KINDS: usize = STACK_KINDS + OWNERS;

    /// How many kinds [`kind`] numbers.
    const KINDS: usize = PROGRAM_KINDS + 2;

    /// Which kind a page is, for counting: the stored things by their kind, the real pages
    /// by their kind and their owner's number in [`owners`].
    fn kind(holds: Holds) -> usize {
        let owner = |domain| owners().position(|d| d == domain).unwrap();
        match holds {
            Holds::HartGuard(_) => 8,
            Holds::Stored(Stored::Round(_)) => 0,
            Holds::Stored(Stored::Answers { .. }) => 1,
            Holds::Stored(Stored::Vote { .. }) => 2,
            Holds::Stored(Stored::Instance { .. }) => 3,
            Holds::Stored(Stored::StagePeriod(_)) => 4,
            Holds::Stored(Stored::Stage(_)) => 5,
            Holds::Reference { .. } => 6,
            Holds::Boot(Boot::Guard) => 7,
            Holds::Boot(Boot::Code(_)) => 9,
            Holds::Boot(Boot::Stack(_)) => 10,
            Holds::Stored(Stored::Input(_)) => 11,
            Holds::Code { domain, .. } => CODE_KINDS + owner(domain),
            Holds::PageTable { domain, .. } => PAGE_TABLE_KINDS + owner(domain),
            Holds::Stack { domain, .. } => STACK_KINDS + owner(domain),
            Holds::Program(_) => PROGRAM_KINDS,
            Holds::ProgramReference { .. } => PROGRAM_KINDS + 1,
        }
    }

    #[test]
    fn each_kind_has_as_many_pages_as_the_page_gives_and_the_whole_adds_up_by_hand() {
        let mut counts = [0; KINDS];
        for page in Page::all() {
            counts[kind(page.holds())] += 1;
        }
        assert_eq!(counts[..CODE_KINDS], *ONE_EACH);
        for (number, domain) in owners().enumerate() {
            let (code, stack) = if domain.is_user() {
                (USER_CODE_PAGES, USER_STACK_PAGES)
            } else {
                (KERNEL_CODE_PAGES, KERNEL_STACK_PAGES)
            };
            assert_eq!(counts[CODE_KINDS + number], code, "{domain:?}");
            assert_eq!(
                counts[PAGE_TABLE_KINDS + number],
                PAGE_TABLE_PAGES,
                "{domain:?}"
            );
            assert_eq!(counts[STACK_KINDS + number], stack, "{domain:?}");
        }
        // Each member's references of the twenty real things: each hart's kernel's code and
        // page table, and each user domain's.
        let references = 3 * (4 * (128 + 19) + 6 * (16 + 19));
        // Boot's 128 of code, the page below its stack and its 48 of stack; six user
        // domains' code of sixteen and page tables of nineteen; the three input copies.
        let in_use =
            4 + 16 + 16 + 5 + 2 + 2 + references + 1 + 128 + 6 * 16 + 6 * 19 + 48 + 6 * 8 + 3;
        // The program's: its round numbers 4, its ring's answers 16, the OS members' answers
        // about it 12, the votes for it 16, its stage's period, head and body 3 and its value
        // 1; the OS members' references of its ten fixed things; and its five pieces' code of
        // sixteen, page tables of nineteen and stacks of eight.
        let program_stored = 4 + 16 + 12 + 16 + 3 + 1;
        let program_references = 3 * 5 * (16 + 19);
        let program = program_stored + program_references + 5 * (16 + 19 + 8);
        assert_eq!(counts[PROGRAM_KINDS], program_stored);
        assert_eq!(counts[PROGRAM_KINDS + 1], program_references);
        // Each hart's kernel: 128 pages of code, a page table of nineteen, the page below its
        // stack and a stack of 32.
        let hart_kernels = 4 * (128 + 19 + 1 + 32);
        assert_eq!(
            counts.iter().sum::<usize>(),
            in_use + program + hart_kernels
        );
        assert_eq!((in_use, program, hart_kernels), (2877, 792, 720));
        assert_eq!(PAGES, 4389);
    }

    /// Whether a page lies in no hart's block, by what it holds: every page but each hart's
    /// kernel's code, the page below its stack and its stack, and the code and page table of
    /// each user domain and each of the program's pieces. A hart's kernel's page table lies in
    /// block 0.
    fn in_no_hart_s_block(page: Page) -> bool {
        !matches!(
            page.holds(),
            Holds::Code { .. }
                | Holds::PageTable {
                    domain: Domain::Observer(_) | Domain::Step(_) | Domain::Program(_),
                    ..
                }
                | Holds::Stack {
                    domain: Domain::HartKernel(_),
                    ..
                }
                | Holds::HartGuard(_)
        )
    }

    #[test]
    fn the_harts_blocks_lie_after_the_twelve_s_other_pages_each_in_a_block_of_its_own() {
        // Every other page of the twelve blocks comes first, the first 2743, and the
        // program's after them, from 3772.
        for page in Page::all() {
            let between = page.number() >= 2743 && page.number() < 3772;
            assert_eq!(in_no_hart_s_block(page), !between, "{page:?}");
        }
        for hart in Hart::ALL {
            let domain = Domain::HartKernel(hart);
            let first = |holds| Page::of(holds).unwrap().number();
            let code = first(Holds::Code { domain, nth: 0 });
            let table = Page::of(Holds::PageTable { domain, nth: 0 }).unwrap();
            let guard = first(Holds::HartGuard(hart));
            let stack = first(Holds::Stack { domain, nth: 0 });
            // Its kernel's code, the code and page tables of the user domains and the
            // program's pieces it enters, 16 + 19 each, three for H0, two for H1 and H3 and
            // four for H2, the page below its kernel's stack, then that stack, one after
            // another, all in its own block, the eighth from block 0 on and the harts in
            // order. Its kernel's page table lies in block 0, just past boot's stack and the
            // tables of the harts before it.
            let users = [3, 2, 4, 2][hart.index()] * (16 + 19);
            let at = [2743, 3009, 3240, 3541][hart.index()];

            let length = 128 + users + 1 + 32;
            assert_eq!(
                (code, guard, stack),
                (at, at + 128 + users, at + 129 + users)
            );
            assert_eq!(
                (table.number(), table.block()),
                (177 + 19 * hart.index(), Block::Boot)
            );
            for page in
                Page::all().filter(|page| page.number() >= at && page.number() < at + length)
            {
                assert_eq!(page.block().number(), 8 + hart.index(), "{page:?}");
            }
            let guard = Page::of(Holds::HartGuard(hart)).unwrap();
            let stack = Page::of(Holds::Stack { domain, nth: 0 }).unwrap();
            assert_eq!(guard.block(), stack.block());
            assert_eq!(guard.number() + 1, stack.number(), "just below it");
        }
    }

    #[test]
    fn the_real_things_take_as_many_pages_as_their_runs_added_up() {
        let runs: usize = Real::all().map(Real::pages).sum();
        assert_eq!(REAL_PAGES, runs);
        assert_eq!(REAL_PAGES, 798);
        for fixed in crate::program::Fixed::all() {
            let first = Page::of_program_fixed(fixed);
            let domain = Domain::Program(fixed.piece());
            let holds = match fixed.kind() {
                Kind::Code => Holds::Code { domain, nth: 0 },
                Kind::PageTable => Holds::PageTable { domain, nth: 0 },
            };
            assert_eq!(Page::of(holds), Some(first), "{fixed:?}");
            for member in Third::ALL {
                let reference = Page::of_program_reference(member, fixed);
                let holds = Holds::ProgramReference {
                    member,
                    of: fixed,
                    nth: 0,
                };
                assert_eq!(Page::of(holds), Some(reference), "{fixed:?}");
                let past = Holds::ProgramReference {
                    member,
                    of: fixed,
                    nth: fixed.pages(),
                };
                assert_eq!(Page::of(past), None, "{fixed:?}");
            }
        }
        for real in Real::all() {
            let first = Page::of_real(real);
            assert_eq!(first.holds(), real.holds(0), "{real:?}");
            assert_eq!(Page::of(real.holds(0)), Some(first), "{real:?}");
            for member in Third::ALL {
                let reference = Page::of_reference(member, real);
                let holds = Holds::Reference {
                    member,
                    of: real,
                    nth: 0,
                };
                assert_eq!(reference.holds(), holds, "{real:?}");
                assert_eq!(Page::of(holds), Some(reference), "{real:?}");
                let past = Holds::Reference {
                    member,
                    of: real,
                    nth: real.pages(),
                };
                assert_eq!(Page::of(past), None, "{real:?}");
            }
        }
        assert_eq!(Real::all().count(), 20);
        assert_eq!(Fixed::all().count(), 20);
    }
}
