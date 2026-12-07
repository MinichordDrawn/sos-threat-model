//! The test of the layout: what one changed byte of a last-level entry can come to name.
//! `harts.md`, "A stray write, on four harts": the layout holds kinds of pair of pages two
//! apart, so that one changed byte of a last-level entry never makes a write or a stack land
//! on a stack another runs on, on any code or any page table, or on the firmware's memory;
//! `records/briefs/73`, decided 4, `records/briefs/80`, decided 3, and `records/briefs/83`,
//! decided 4: so that one changed byte of a hart's kernel's own entry never makes it name a
//! page of another hart's block, nor one any domain may write outside its own block, nor any
//! page of block 0, its own page table among them; and no entry that writes names a page of
//! block 0.
//!
//! Every page is taken where it lies in the machine's memory, by its number there, and held
//! by `page_table::distance`, which is worked out from an entry's own layout. What each
//! domain may write is what `leave` gives it, in the table's region and in its own. Boot's
//! pages are in no domain and are held as a kernel's are: its stack, on which a hart that came
//! to its routine's act 9 with translation off would run, with the kernels' stacks, and among
//! the pages any other domain may write; its code with all code. And no hart's kernel's code
//! page is one of the 128 of boot's code, which `harts.md`, "The harts", says: so a hart's
//! first fetch under its own table, which maps those addresses to its own pages, is never of
//! a page where boot's code lies.
//!
//! A hart's block and block 0 are said here by what their pages hold, apart from where
//! `page` lays them. A hart's block: its kernel's code, the page below its stack and its
//! stack, and the code and page table of each user domain that hart enters (`domain`'s
//! `entered_by`). Block 0: boot's pages and each hart's kernel's page table, which nothing
//! writes once boot is over. Where a page lies is its number in the machine's memory alone.
//!
//! Ten kinds of pair are held. The four of `harts.md`, of what a user domain writes by:
//! every page of a kernel's stack and of boot's from every page a user domain may write;
//! every page of a user domain's stack from every page any other domain may write, a kernel
//! too, and from boot's stack; every page a user domain may write from every page of code
//! and of a page table; and every page a user domain may write from every page of the
//! firmware's. And the five of a kernel's own entries and of block 0: every page of one
//! hart's block from every page of another hart's block; every page of a hart's block from
//! every page any domain may write that is not of that block; every page of block 0 from
//! every page any domain may write; and every page of a hart's block from every page of
//! block 0, and from every page of the firmware's. And one more of a kernel's own entries:
//! every page of block 1 that a hart's kernel may write from every page of the firmware's
//! (`records/briefs/95`). And four things that are not pairs: no domain may write any page
//! that lies in block 0, which holds every kernel's page table; every page a hart's kernel
//! may write lies in block 1 or in that hart's own block; every page a hart's kernel's table
//! maps, to read and to run as well as to write, lies in block 0, block 1 or that hart's own
//! block, which the count holds with the pairs (`records/briefs/95`); and every page of a
//! hart's block that anything may write is written by that hart's kernel alone.
//!
//! The program's (`records/briefs/133`, decided 7), its pieces among the user domains of
//! every kind above. Three kinds of pair more: every page of a program's piece's stack from
//! every page any other domain may write, a kernel's too; every page of the program's block
//! of stored things and of its value's block, said by what they hold, from every page of
//! block 0, of block 1 and of every hart's block, said by what they hold too, and from every
//! place of the firmware's; and every page of the value's block from every page any user
//! domain may write. And things that are not pairs: every page a program's piece may write
//! lies in the program's block of stored things or is of its own stack; the value's block
//! is written by the step's hart's kernel alone; and every page a hart's kernel may write
//! lies in block 0, block 1, its own hart's block or the program's block of stored things,
//! or, for the step's hart's alone, in the value's block; and every page its table maps
//! there too, or, for the step's hart's and H0's, which reads the value for its send, in the
//! value's block (`records/briefs/141`, decided 4).
//!
//! And two kinds of pair more (`records/briefs/141`, decided 11): every page of the value's
//! block from every page of the program's block of stored things, each said by what it
//! holds; and every page of a domain's stack from every other page that same domain may
//! write. For a hart's kernel that is every such page outside its hart's block: inside it lie
//! the code and page tables of the user domains and pieces its hart enters, which its kernel
//! writes, and no layout of one block holds a run of 32 pages two apart from runs of 35
//! (`block`'s comment). Those pairs are counted apart, by hand, and not held.
//! Each of these was seen to fail on a layout made wrong for it, by hand.

extern crate alloc;

use crate::address::MEMORY_AT;
use crate::domain::Domain;
use crate::leave::Own;
use crate::page::{Boot, Holds, Page, PAGES, PAGE_SHIFT};
use crate::page_table::{distance, Distance};
use alloc::vec::Vec;
use sos_types::{Hart, Seat, Third};

/// How many pages of the machine's memory are the firmware's: the first 512 places of block
/// 0, below where the kernel's start is. Written down here, from the emulator's machine.
const FIRMWARE_PAGES: usize = 512;

/// How many bits of a page's number in the machine's memory are its place in its block:
/// the pages of a block agree above bit 13. Written down here, from `harts.md`.
const IN_BLOCK_BITS: u32 = 14;

/// The machine's page numbers of the firmware's memory.
fn firmware() -> impl Iterator<Item = usize> {
    let first = MEMORY_AT >> PAGE_SHIFT;
    first..first + FIRMWARE_PAGES
}

/// The page's number in the machine's memory.
fn number(page: Page) -> usize {
    page.machine_address() >> PAGE_SHIFT
}

/// The block the page lies in, by where it lies in the machine's memory alone: its number's
/// bits above bit 13, counted from the block the machine's memory begins with.
fn lies_in(page: Page) -> usize {
    (number(page) - (MEMORY_AT >> PAGE_SHIFT)) >> IN_BLOCK_BITS
}

/// Whether `domain` may write `page`: its leave in the table's region, or its own stack.
fn writes(domain: Domain, page: Page) -> bool {
    domain.leave(page).writes() || domain.own(page).is_some_and(Own::writes)
}

/// Whether some user domain may write `page`: one of the kernel's scope's, or one of the
/// program's pieces.
fn a_user_writes(page: Page) -> bool {
    Domain::entered().any(|domain| writes(domain, page))
}

/// The block of the program's stored things and its value's, by number: 12 and 13, written
/// down here from `records/briefs/133`, decided 3.
const PROGRAM_STORED: usize = 12;
const PROGRAM_VALUE: usize = 13;

/// The hart whose kernel does the program's step, written down here from
/// `records/briefs/130`, decided 8.
const STEP_HART: Hart = Hart::H2;

/// The hart whose kernel reads the program's value for its send, H0, written down here from
/// `records/briefs/141`, decided 4.
const VALUE_READER: Hart = Hart::H0;

/// Whether `page` is of block 0, block 1 or a hart's block, by what it holds: one of boot's
/// pages or a hart's kernel's page table; a stored thing of the kernel's scope or a
/// reference of one of its real things; or a page of a hart's block. The twelve's blocks
/// that a program's stored things and its value are held apart from, said apart from where
/// `page` lays them.
fn of_the_twelve_but_a_stack_s(page: Page) -> bool {
    of_block_0(page)
        || matches!(page.holds(), Holds::Stored(_) | Holds::Reference { .. })
        || a_hart_s(page).is_some()
}

/// Whether `page` is of the program's block of stored things or of its value's, by what it
/// holds: a stored thing of the program, its value among them, or an OS member's reference
/// of one of its fixed things.
fn of_the_program_s(page: Page) -> bool {
    matches!(
        page.holds(),
        Holds::Program(_) | Holds::ProgramReference { .. }
    )
}

/// Whether `page` is the program's value's, by what it holds.
fn of_the_value(page: Page) -> bool {
    page.holds() == Holds::Program(crate::page::ProgramStored::Value)
}

/// Whether `domain`'s table maps `page` at all: to read, to run or to write, in the table's
/// region or in its own.
fn maps(domain: Domain, page: Page) -> bool {
    domain.leave(page).reads() || domain.own(page).is_some()
}

/// The block `hart`'s own block is, by where its kernel's first code page lies.
fn own_block(hart: Hart) -> usize {
    let first = Page::of(Holds::Code {
        domain: Domain::HartKernel(hart),
        nth: 0,
    });
    first.map_or(usize::MAX, lies_in)
}

/// Whether some domain, a kernel or a user domain, may write `page`.
fn any_writes(page: Page) -> bool {
    Domain::all().any(|domain| writes(domain, page))
}

/// Whether `page` is a page of boot's stack or of a hart's kernel's.
fn a_kernel_or_boot_stack(page: Page) -> bool {
    matches!(
        page.holds(),
        Holds::Stack {
            domain: Domain::HartKernel(_),
            ..
        } | Holds::Boot(Boot::Stack(_))
    )
}

/// The hart whose block `page` is of, by what it holds: its kernel's code, the page below
/// its stack or its stack; and the code and page table of each user domain that hart enters.
/// `None` for every other page, each hart's kernel's page table among them, which is of
/// block 0.
fn a_hart_s(page: Page) -> Option<Hart> {
    match page.holds() {
        Holds::Code {
            domain: Domain::HartKernel(hart),
            ..
        }
        | Holds::Stack {
            domain: Domain::HartKernel(hart),
            ..
        }
        | Holds::HartGuard(hart) => Some(hart),
        Holds::PageTable {
            domain: Domain::HartKernel(_),
            ..
        } => None,
        Holds::Code { domain, .. } | Holds::PageTable { domain, .. } => domain.entered_by(),
        _ => None,
    }
}

/// Whether `page` is of block 0, by what it holds: one of boot's pages, or a page of a hart's
/// kernel's page table.
fn of_block_0(page: Page) -> bool {
    matches!(
        page.holds(),
        Holds::Boot(_)
            | Holds::PageTable {
                domain: Domain::HartKernel(_),
                ..
            }
    )
}

/// The fifteen kinds of pair, each a kind's count of pairs and of those that are not two
/// apart; and the pages each hart's kernel's table maps, each one with its hart, and of
/// those how many lie outside the blocks it may map.
#[derive(Debug, Default, PartialEq, Eq)]
struct Held {
    /// Every page of boot's stack and of each hart's kernel's, from every page a user domain
    /// may write.
    kernel_stack: [usize; 2],
    /// Every page of a user domain's stack, from every page any other domain may write, the
    /// kernels too, and from boot's stack.
    user_stack: [usize; 2],
    /// Every page a user domain may write, from every page of code and of a page table,
    /// boot's code among them.
    code_and_tables: [usize; 2],
    /// Every page a user domain may write, from every page of the firmware's.
    firmware: [usize; 2],
    /// Every page of one hart's block, from every page of another hart's block, each pair
    /// of blocks once.
    block_from_block: [usize; 2],
    /// Every page of a hart's block, from every page any domain may write that is not of
    /// that block.
    block_from_written: [usize; 2],
    /// Every page of block 0, boot's and each hart's kernel's page table, from every page
    /// any domain may write.
    block_0_from_written: [usize; 2],
    /// Every page of a hart's block, from every page of block 0.
    block_from_block_0: [usize; 2],
    /// Every page of a hart's block, from every page of the firmware's.
    block_from_firmware: [usize; 2],
    /// Every page of block 1 that a hart's kernel may write, from every page of the
    /// firmware's.
    kernel_written_from_firmware: [usize; 2],
    /// Every page a hart's kernel's table maps, to read, to run or to write, with that hart:
    /// how many, and how many lie outside block 0, block 1, that hart's own block and the
    /// program's block of stored things, and, for the step's hart's alone, its value's.
    /// Not a pair: each is one, and one that lies outside is one not held.
    kernel_maps: [usize; 2],
    /// Every page of a program's piece's stack, from every page any other domain may write,
    /// a kernel's too (`records/briefs/133`, decided 7).
    program_stack: [usize; 2],
    /// Every page of the program's block of stored things and of its value's block, from
    /// every page of block 0, of block 1 and of every hart's block, and from every place of
    /// the firmware's: each page said by what it holds, apart from where `page` lays it.
    program_from_the_twelve: [usize; 2],
    /// Every page of the value's block, the value's page by what it holds, from every page
    /// any user domain may write.
    value_from_user_written: [usize; 2],
    /// Every page a program's piece may write, with that piece: how many, and how many lie
    /// neither in the program's block of stored things nor on its own stack. Not a pair.
    program_writes: [usize; 2],
    /// Every domain that may write a page of the value's block, with the page: how many, and
    /// how many are not the step's hart's kernel. Not a pair.
    value_writers: [usize; 2],
    /// Every page of the value's block, from every page of the program's block of stored
    /// things, each said by what it holds (`records/briefs/141`, decided 11).
    value_from_program_stored: [usize; 2],
    /// Every page of a domain's stack, from every other page that same domain may write
    /// (`records/briefs/141`, decided 11); for a hart's kernel, every such page outside its
    /// hart's block, which its stack lies in.
    stack_from_own_written: [usize; 2],
    /// The pairs of that kind left out: a hart's kernel's stack, from the code and page
    /// tables it writes of the user domains and pieces its hart enters, which lie in its
    /// hart's block with the stack. No layout of one block holds them two apart (`block`'s
    /// comment): a count, not a pair kind, so that the test sees how many are left out.
    stack_in_its_block: usize,
}

/// Counts one pair of machine page numbers into `kind`: one more pair, and one more that is
/// not two apart if it is not.
fn count(kind: &mut [usize; 2], a: usize, b: usize) {
    kind[0] += 1;
    if distance(a, b) != Some(Distance::TwoApart) {
        kind[1] += 1;
    }
}

/// Every pair of the fifteen kinds, and every page each hart's kernel's table maps, counted.
fn held() -> Held {
    let mut held = Held::default();
    // On the heap: with the program's pages these are more than a test's thread's stack
    // holds.
    let pages: Vec<Page> = (0..PAGES).map(|nth| Page::at(nth).unwrap()).collect();
    // Whether some domain may write each page, worked out once for every page.
    let written: Vec<bool> = pages.iter().copied().map(any_writes).collect();
    for written in pages.iter().copied().filter(|page| a_user_writes(*page)) {
        let at = number(written);
        for other in pages.iter().copied() {
            if a_kernel_or_boot_stack(other) {
                count(&mut held.kernel_stack, number(other), at);
            }
            if let Holds::Code { .. } | Holds::PageTable { .. } | Holds::Boot(Boot::Code(_)) =
                other.holds()
            {
                count(&mut held.code_and_tables, at, number(other));
            }
        }
        for firmware in firmware() {
            count(&mut held.firmware, at, firmware);
        }
    }
    for stack in pages.iter().copied() {
        let Holds::Stack { domain: owner, .. } = stack.holds() else {
            continue;
        };
        // A user domain of the kernel's scope's: a program's piece's stack is its own kind,
        // below.
        if !owner.is_user() || matches!(owner, Domain::Program(_)) {
            continue;
        }
        for other in pages.iter().copied() {
            let mut others = Domain::all().filter(|domain| *domain != owner);
            let boot_s = matches!(other.holds(), Holds::Boot(Boot::Stack(_)));
            if boot_s || others.any(|domain| writes(domain, other)) {
                count(&mut held.user_stack, number(stack), number(other));
            }
        }
    }
    for in_block in pages.iter().copied() {
        let Some(hart) = a_hart_s(in_block) else {
            continue;
        };
        for (other, written) in pages.iter().zip(written.iter().copied()) {
            let of = a_hart_s(*other);
            match of {
                Some(of) if of.index() > hart.index() => {
                    count(&mut held.block_from_block, number(in_block), number(*other));
                }
                Some(_) | None => {}
            }
            if written && of != Some(hart) {
                count(
                    &mut held.block_from_written,
                    number(in_block),
                    number(*other),
                );
            }
            if of_block_0(*other) {
                count(
                    &mut held.block_from_block_0,
                    number(in_block),
                    number(*other),
                );
            }
        }
        for firmware in firmware() {
            count(&mut held.block_from_firmware, number(in_block), firmware);
        }
    }
    for in_block_0 in pages.iter().copied().filter(|page| of_block_0(*page)) {
        for (other, written) in pages.iter().zip(written.iter().copied()) {
            if written {
                count(
                    &mut held.block_0_from_written,
                    number(in_block_0),
                    number(*other),
                );
            }
        }
    }
    let by_a_kernel = |page: &Page| Domain::hart_kernels().any(|kernel| writes(kernel, *page));
    for in_block_1 in pages
        .iter()
        .filter(|page| lies_in(**page) == 1 && by_a_kernel(page))
    {
        for firmware in firmware() {
            count(
                &mut held.kernel_written_from_firmware,
                number(*in_block_1),
                firmware,
            );
        }
    }
    held.kernel_maps = kernel_maps(maps);
    // A program's piece's stack, from every page any other domain may write, a kernel's
    // too.
    for stack in pages.iter().copied() {
        let Holds::Stack {
            domain: owner @ Domain::Program(_),
            ..
        } = stack.holds()
        else {
            continue;
        };
        for other in pages.iter().copied() {
            let mut others = Domain::all().filter(|domain| *domain != owner);
            if others.any(|domain| writes(domain, other)) {
                count(&mut held.program_stack, number(stack), number(other));
            }
        }
    }
    // The program's blocks of stored things and of its value, from the twelve's blocks that
    // hold anything but stacks, and from the firmware's places, each said by what it holds.
    for program in pages.iter().copied().filter(|page| of_the_program_s(*page)) {
        for other in pages
            .iter()
            .copied()
            .filter(|page| of_the_twelve_but_a_stack_s(*page))
        {
            count(
                &mut held.program_from_the_twelve,
                number(program),
                number(other),
            );
        }
        for firmware in firmware() {
            count(&mut held.program_from_the_twelve, number(program), firmware);
        }
    }
    // The value's page, by what it holds, from every page any user domain may write.
    for value in pages.iter().copied().filter(|page| of_the_value(*page)) {
        for other in pages.iter().copied().filter(|page| a_user_writes(*page)) {
            count(
                &mut held.value_from_user_written,
                number(value),
                number(other),
            );
        }
    }
    held.program_writes = program_writes(writes);
    held.value_writers = value_writers(writes);
    // The value's pages, from every page of the program's block of stored things.
    for value in pages.iter().copied().filter(|page| of_the_value(*page)) {
        for stored in pages
            .iter()
            .copied()
            .filter(|page| of_the_program_s(*page) && !of_the_value(*page))
        {
            count(
                &mut held.value_from_program_stored,
                number(value),
                number(stored),
            );
        }
    }
    // A domain's stack, from every other page that same domain may write; a hart's kernel's,
    // from those outside its hart's block, and those inside counted apart.
    for owner in Domain::all() {
        let own_stack =
            |page: &Page| matches!(page.holds(), Holds::Stack { domain, .. } if domain == owner);
        let left_out = |page: Page| match owner {
            Domain::HartKernel(hart) => lies_in(page) == own_block(hart),
            Domain::Observer(_) | Domain::Step(_) | Domain::Program(_) => false,
        };
        for stack in pages.iter().copied().filter(|page| own_stack(page)) {
            for other in pages
                .iter()
                .copied()
                .filter(|page| !own_stack(page) && writes(owner, *page))
            {
                if left_out(other) {
                    held.stack_in_its_block += 1;
                } else {
                    count(
                        &mut held.stack_from_own_written,
                        number(stack),
                        number(other),
                    );
                }
            }
        }
    }
    held
}

/// Every page each hart's kernel's table maps, by `maps`, each with its hart, counted: how
/// many, and how many lie outside block 0, block 1, that hart's own block and the program's
/// block of stored things, and, for the step's hart's and H0's alone, the program's value's
/// block. A
/// function of what a table maps, so that its own test can hand it tables that map a page
/// outside and see that page counted (`records/briefs/99-handback.md`, break S7).
fn kernel_maps(maps: impl Fn(Domain, Page) -> bool) -> [usize; 2] {
    let mut counted = [0; 2];
    for hart in Hart::ALL {
        let kernel = Domain::HartKernel(hart);
        let own = own_block(hart);
        for page in Page::all().filter(|page| maps(kernel, *page)) {
            counted[0] += 1;
            let block = lies_in(page);
            let value = block == PROGRAM_VALUE && (hart == STEP_HART || hart == VALUE_READER);
            if block != 0 && block != 1 && block != own && block != PROGRAM_STORED && !value {
                counted[1] += 1;
            }
        }
    }
    counted
}

/// Every page each of the program's pieces may write, by `writes`, counted: how many, and
/// how many lie neither in the program's block of stored things nor on that piece's own
/// stack. A function of what each may write, so that its own test can hand it a piece that
/// writes a page elsewhere and see that page counted.
fn program_writes(writes: impl Fn(Domain, Page) -> bool) -> [usize; 2] {
    let mut counted = [0; 2];
    for piece in Domain::programs() {
        for page in Page::all().filter(|page| writes(piece, *page)) {
            counted[0] += 1;
            let its_stack = matches!(page.holds(), Holds::Stack { domain, .. } if domain == piece);
            if lies_in(page) != PROGRAM_STORED && !its_stack {
                counted[1] += 1;
            }
        }
    }
    counted
}

/// Every domain that may write a page of the program's value's block, by `writes`, with the
/// page, counted: how many, and how many are not the step's hart's kernel. A function of what
/// each may write, so that its own test can hand it another writer and see it counted.
fn value_writers(writes: impl Fn(Domain, Page) -> bool) -> [usize; 2] {
    let mut counted = [0; 2];
    for page in Page::all().filter(|page| lies_in(*page) == PROGRAM_VALUE) {
        for domain in Domain::all().filter(|domain| writes(*domain, page)) {
            counted[0] += 1;
            if domain != Domain::HartKernel(STEP_HART) {
                counted[1] += 1;
            }
        }
    }
    counted
}

/// The count of the pages a program's piece may write counts one that lies outside the
/// program's block of stored things and off its own stack, and no other: each piece taken to
/// write H1's kernel's first code page counts five outside, and taken to write the stage's
/// body and its own lowest stack page, none.
#[test]
fn a_page_a_program_s_piece_writes_outside_its_block_and_its_stack_is_counted_outside() {
    let h1_code = Page::of(Holds::Code {
        domain: Domain::HartKernel(Hart::H1),
        nth: 0,
    })
    .unwrap();
    assert_eq!(program_writes(|_, page| page == h1_code), [5, 5]);
    let body = Page::of_program_stored(crate::page::ProgramStored::Body);
    let own = |piece: Domain, page: Page| {
        page == body
            || page
                == Page::of(Holds::Stack {
                    domain: piece,
                    nth: 0,
                })
                .unwrap()
    };
    assert_eq!(program_writes(own), [10, 0]);
}

/// The count of the writers of the value counts any but the step's hart's kernel: every
/// domain taken to write the value's page gives fourteen others, and the step's hart's
/// kernel alone none.
#[test]
fn a_writer_of_the_value_but_the_step_s_hart_s_kernel_is_counted() {
    let value = Page::of_program_stored(crate::page::ProgramStored::Value);
    assert_eq!(value_writers(|_, page| page == value), [15, 14]);
    let alone =
        |domain: Domain, page: Page| page == value && domain == Domain::HartKernel(STEP_HART);
    assert_eq!(value_writers(alone), [1, 0]);
}

/// The count of the pages a kernel's table maps counts a page that lies outside the blocks
/// that kernel may map, and no other: each kernel's table taken to map H1's kernel's first
/// code page, which lies in H1's block, gives three pages outside, for H0, H2 and H3, and
/// none for H1; taken to map a page of block 0 and one of block 1, none.
#[test]
fn a_page_a_kernel_s_table_maps_in_another_hart_s_block_is_counted_outside() {
    let h1_code = Page::of(Holds::Code {
        domain: Domain::HartKernel(Hart::H1),
        nth: 0,
    })
    .unwrap();
    assert_eq!(kernel_maps(|_, page| page == h1_code), [4, 3]);
    let in_0 = Page::all().find(|page| lies_in(*page) == 0).unwrap();
    let in_1 = Page::all().find(|page| lies_in(*page) == 1).unwrap();
    assert_eq!(kernel_maps(|_, page| page == in_0 || page == in_1), [8, 0]);
    // The program's value's page, taken to be mapped by every kernel's table: two outside,
    // H1's and H3's, for the step's hart's, H2's, maps it and H0's reads it for its send
    // (`records/briefs/141`, decided 4); a page of its block of stored things, none.
    let value = Page::of_program_stored(crate::page::ProgramStored::Value);
    assert_eq!(kernel_maps(|_, page| page == value), [4, 2]);
    let in_12 = Page::all().find(|page| lies_in(*page) == 12).unwrap();
    assert_eq!(kernel_maps(|_, page| page == in_12), [4, 0]);
}

#[test]
fn every_pair_the_layout_holds_apart_is_two_apart() {
    let held = held();
    let kinds = [
        held.kernel_stack,
        held.user_stack,
        held.code_and_tables,
        held.firmware,
        held.block_from_block,
        held.block_from_written,
        held.block_0_from_written,
        held.block_from_block_0,
        held.block_from_firmware,
        held.kernel_written_from_firmware,
        held.program_stack,
        held.program_from_the_twelve,
        held.value_from_user_written,
        held.value_from_program_stored,
        held.stack_from_own_written,
    ];
    let pairs: usize = kinds.iter().map(|kind| kind[0]).sum();
    let failed: usize = kinds.iter().map(|kind| kind[1]).sum();
    assert!(kinds.iter().all(|kind| kind[0] > 0), "{held:?}");
    assert_eq!(
        failed, 0,
        "{failed} of {pairs} pairs are not two apart: {held:?}"
    );
    let [maps, outside] = held.kernel_maps;
    assert!(maps > 0, "{held:?}");
    assert_eq!(
        outside, 0,
        "{outside} of {maps} pages a hart's kernel's table maps lie outside block 0, block 1, \
         its own block, the program's block of stored things and, for the step's hart and \
         H0, its value's: {held:?}"
    );
    let [written, outside] = held.program_writes;
    assert!(written > 0, "{held:?}");
    assert_eq!(
        outside, 0,
        "{outside} of {written} pages a program's piece may write lie outside the program's \
         block of stored things and its own stack: {held:?}"
    );
    let [writers, others] = held.value_writers;
    assert!(writers > 0, "{held:?}");
    assert_eq!(
        others, 0,
        "{others} of {writers} writers of the value's block are not the step's hart's \
         kernel: {held:?}"
    );
}

/// The groups of bits of a page's number that one byte of an entry holds, each as its
/// lowest bit and its highest, written out from the entry's layout: the number lies from
/// bit 10 of the entry up, so the entry's second byte holds bits 0 to 5 of it, each byte
/// after that eight more, and the seventh byte bits 38 to 43, the last an entry holds.
const GROUPS: [(u32, u32); 6] = [(0, 5), (6, 13), (14, 21), (22, 29), (30, 37), (38, 43)];

#[test]
fn the_count_counts_every_pair_one_byte_apart_in_each_group_of_bits_and_not_a_pair_two_apart() {
    let page = MEMORY_AT >> PAGE_SHIFT;
    let mut pairs = 0;
    for (low, high) in GROUPS {
        // Each bit of the group alone, and the group's lowest and highest together: one
        // byte of an entry apart.
        let one_byte = (low..=high)
            .map(|bit| 1 << bit)
            .chain([1 << low | 1 << high]);
        for differ in one_byte {
            let mut kind = [0; 2];
            count(&mut kind, page, page ^ differ);
            assert_eq!(kind, [1, 1], "{differ:#x}");
            pairs += 1;
        }
        // This group's lowest bit and the next group's: two apart.
        if let Some((next, _)) = GROUPS.iter().find(|(next, _)| *next == high + 1) {
            let mut kind = [0; 2];
            count(&mut kind, page, page ^ (1 << low | 1 << next));
            assert_eq!(kind, [1, 0], "bits {low} and {next}");
        }
    }
    assert_eq!(pairs, 44 + 6);
}

/// How many pairs of each kind there are, counted by hand. A page table is 19 pages, so a
/// member's references of the twenty real things are 4 * (128 + 19) + 6 * (16 + 19) = 798
/// pages, and an OS member's of the program's ten fixed things 5 * (16 + 19) = 175. The pages
/// a user domain may write: the coordinator's four answers and eight of stack; each
/// member's four answers, its copy, its references, eight of stack, its four answers about
/// the program and its references of the program's things, 990; each step's stage and eight
/// of stack; each of the program's observers' four answers and eight of stack, and the
/// program's step's body and eight of stack: 3057. The stacks held apart are the four harts'
/// kernels', 32 pages each, and boot's, 48; code and page tables 128 of boot's, 6 * 16 of the
/// user domains', 6 * 19 of their page tables, each hart's kernel's 128 + 19, and the
/// program's pieces' 5 * 16 and 5 * 19; the firmware's 512. A user domain's stack is eight
/// pages, and what the others may write, with boot's stack, is the other user domains' and
/// the kernels' 614: rounds 4, votes 16, the sides' instances 2, stages' periods 2 and bytes
/// 2, the three input copies, the user domains' code 96 and page tables 114, which the
/// harts' kernels may write, the four kernels' stacks of 32 and boot's of 48, and the
/// program's rounds 4, votes 16, stage 3 and value 1 and its pieces' code 80 and tables 95,
/// less the stages and the body they share. A hart's block is its kernel's 128 of code, the
/// page below its stack and 32 of stack, 161, and 16 + 19 for each user domain and each of
/// the program's pieces it enters: H0 three, 266; H1 and H3 two each, 231; H2 four, 301; the
/// four blocks 1029. The pages any domain may write are the user domains' 3057 and the
/// kernels' 566 but the two stages and the body the steps write too, and not boot's stack:
/// 3620, of which a hart's block holds its kernel's stack and the code and page tables of the
/// user domains and pieces it enters, 137 for H0, 102 for H1 and H3 and 172 for H2. Block 0
/// is boot's 128 of code, the page below its stack and 48 of stack, and the four harts'
/// kernels' page tables of 19: 253. The pages of block 1 a hart's kernel may write are the
/// rounds 4, the votes 16, the sides' instances 2, the stages' periods 2 and bytes 2 and the
/// three input copies: 29, each from the firmware's 512. Each hart's kernel's table maps its
/// own copies of every answer, 4; its own votes and its own copies of every vote, 7; the
/// rounds 4; every instance 5; every reference 3 * 798; the code and page table of each user
/// domain and piece it enters, 105 for H0, 70 for H1 and H3 and 140 for H2; its stages'
/// periods and bytes, 2 for H0 and H2, which do the two sides' steps; the three input
/// copies, for H0 and H2; its own 128 of code and 32 of stack; and of the program, its own
/// copies of the four answers of its ring and of the three about it, its own four votes and
/// its copies of the other three, the four rounds, and the OS members' references of the
/// pieces its hart enters alone, 3 * 35 for each (`records/briefs/141`, decided 11): one
/// piece for H0, H1 and H3, 123, two for H2, 228; and for H2 the stage and the value, 4, and
/// for H0 the value, 1: 2808 for H0, 2767 for H1 and H3, 2951 for H2, 11,293 in all.
///
/// And the program's (`records/briefs/133`, decided 7): each of its pieces' stacks, 8 pages,
/// from what any other domain may write, the 3620 less the 12 each observer of its ring
/// writes alone or the 8 its step does; its block of stored things, 576 pages, and its
/// value's, one, from block 0's 253, block 1's 2442 and the harts' 1029, and from the
/// firmware's 512; and its value's one page from the 3057 a user domain may write. Its
/// pieces write 57 pages, each in its block of stored things or on its own stack; and the
/// value's one page has one writer, H2's kernel.
///
/// And `records/briefs/141`'s, decided 11: the value's one page from the other 576 of the
/// program's; and each domain's stack from what that same domain writes. A hart's kernel
/// writes 438 pages but its stack, 121 for H0, 80 for H1 and H3, 157 for H2, of which the
/// code and page tables of the eleven user domains and pieces the harts enter, 385, lie in
/// its hart's block with its stack: 32 * 53 = 1696 pairs, and 32 * 385 = 12,320 left out.
/// The coordinator writes its four answers; each member its 982; each step its stage; each
/// of the program's observers its four answers, and its step its body: 8 * 2969 = 23,752.
#[test]
fn the_layout_s_test_holds_as_many_pairs_as_counted_by_hand() {
    let piece = 16 + 19;
    let member = 4 + 1 + 798 + 8 + 4 + 5 * piece;
    let users = 12 + 3 * member + 2 * 9 + 4 * 12 + 9;
    let program_kernels = 4 + 16 + 3 + 1 + 5 * 16 + 5 * 19;
    let kernels = 4 + 16 + 2 + 2 + 2 + 3 + 96 + 6 * 19 + 4 * 32 + 48 + program_kernels;
    // The two stages and the program's body, which a step and a kernel both write.
    let shared = 2 + 1;
    // A step's own stage is written by its kernel too, so only its stack is its alone.
    let user_stack = 8 * (users - 12 + kernels - shared)
        + 3 * 8 * (users - member + kernels - shared)
        + 2 * 8 * (users - 9 + kernels - (shared - 1));
    let (h0, h1, h2) = (161 + 3 * piece, 161 + 2 * piece, 161 + 4 * piece);
    let written = users + (kernels - 48) - shared;
    let (h0_written, h1_written, h2_written) = (32 + 3 * piece, 32 + 2 * piece, 32 + 4 * piece);
    let blocks = h0 * h1 + h0 * h2 + h0 * h1 + h1 * h2 + h1 * h1 + h2 * h1;
    let from_written =
        h0 * (written - h0_written) + 2 * h1 * (written - h1_written) + h2 * (written - h2_written);
    let block_0 = 128 + 1 + 48 + 4 * 19;
    let harts = h0 + 2 * h1 + h2;
    let kernel_written = 4 + 16 + 2 + 2 + 2 + 3;
    // A kernel maps the OS members' references of the pieces its own hart enters alone:
    // H0's the coordinator's, H1's and H3's their member's, H2's the step's and member 1's.
    let program_maps = |pieces: usize| 4 + 3 + 7 + 4 + 3 * pieces * piece;
    let maps = |users: usize, stages: usize, inputs: usize, pieces: usize, value: usize| {
        4 + 7 + 4 + 5 + 3 * 798 + users + stages + inputs + 128 + 32 + program_maps(pieces) + value
    };
    let kernel_maps = maps(3 * piece, 2, 3, 1, 1)
        + 2 * maps(2 * piece, 0, 0, 1, 0)
        + maps(4 * piece, 2, 3, 2, 3 + 1);
    // What each domain writes but its own stack: the kernels' 614 less their stacks and
    // boot's, 438, each kernel's stack of 32 from its own but the code and page tables of
    // the eleven user domains and pieces the harts enter, which lie in its hart's block with
    // its stack; the coordinator's four answers; each member's 990 less its stack; each
    // step's stage; each of the program's observers' four answers, and the program's step's
    // body; each from its own stack of 8.
    let entered = 11 * piece;
    let own_written =
        32 * (kernels - 4 * 32 - 48 - entered) + 8 * (4 + 3 * (member - 8) + 2 + 4 * 4 + 1);
    let program_stack = 4 * 8 * (written - 12) + 8 * (written - 8);
    let block_1 = 45 + 3 + 3 * 798;
    let program_blocks = 4 + 16 + 12 + 16 + 3 + 3 * 5 * piece + 1;
    let program_from_the_twelve = program_blocks * (block_0 + block_1 + harts + 512);
    let want = Held {
        kernel_stack: [(4 * 32 + 48) * users, 0],
        user_stack: [user_stack, 0],
        code_and_tables: [
            (128 + 6 * 16 + 6 * 19 + 4 * (128 + 19) + 5 * 16 + 5 * 19) * users,
            0,
        ],
        firmware: [512 * users, 0],
        block_from_block: [blocks, 0],
        block_from_written: [from_written, 0],
        block_0_from_written: [block_0 * written, 0],
        block_from_block_0: [harts * block_0, 0],
        block_from_firmware: [harts * 512, 0],
        kernel_written_from_firmware: [kernel_written * 512, 0],
        kernel_maps: [kernel_maps, 0],
        program_stack: [program_stack, 0],
        program_from_the_twelve: [program_from_the_twelve, 0],
        value_from_user_written: [users, 0],
        program_writes: [4 * 12 + 9, 0],
        value_writers: [1, 0],
        value_from_program_stored: [program_blocks - 1, 0],
        stack_from_own_written: [own_written, 0],
        stack_in_its_block: 32 * entered,
    };
    assert_eq!(held(), want);
    assert_eq!((member, users, kernels, written), (990, 3057, 614, 3620));
    assert_eq!((h0, h1, h2, harts, block_0), (266, 231, 301, 1029, 253));
    assert_eq!((kernel_written, kernel_maps), (29, 11_293));
    assert_eq!((own_written, 32 * entered), (25_448, 12_320));
    assert_eq!((block_1, program_blocks), (2442, 577));

    let pairs = 176 * users
        + user_stack
        + 1101 * users
        + 512 * users
        + blocks
        + from_written
        + 253 * 3620
        + 1029 * 253
        + 1029 * 512
        + 29 * 512
        + program_stack
        + 577 * 4236
        + 3057
        + 576
        + 25_448;
    assert_eq!(
        (blocks, from_written, user_stack),
        (395_381, 3_589_642, 152_080)
    );
    assert_eq!(
        (program_stack, program_from_the_twelve),
        (144_352, 2_444_172)
    );
    assert_eq!(pairs, 13_915_550 + 576 + 25_448);
}

/// Nothing in block 0 is written once boot is over (`records/briefs/83`, decided 2): no
/// domain may write any page that lies there, by where it lies in the machine's memory. And
/// block 0 holds boot's 177 pages and every hart's kernel's page table, 19 pages each, and
/// nothing else.
#[test]
fn no_domain_may_write_a_page_of_block_0_which_holds_boot_s_pages_and_every_kernel_s_table() {
    let mut held = [0; 2];
    for page in Page::all().filter(|page| lies_in(*page) == 0) {
        for domain in Domain::all() {
            assert!(!writes(domain, page), "{domain:?}: {page:?}");
        }
        assert!(of_block_0(page), "{page:?}");
        held[usize::from(matches!(page.holds(), Holds::PageTable { .. }))] += 1;
    }
    assert_eq!(held, [128 + 1 + 48, 4 * 19]);
}

/// Every page a hart's kernel may write, where it lies in the machine's memory: in block 1,
/// with every stored thing, in its own hart's block, the block its kernel's code lies in, in
/// the program's block of stored things, or, for the step's hart's alone, in the program's
/// value's block (`records/briefs/133`, decided 7). So one changed byte of a kernel's own
/// entry for a page it writes can name a page of those blocks alone, by the kinds of pair
/// above.
#[test]
fn every_page_a_hart_s_kernel_may_write_lies_in_block_1_its_own_block_or_the_program_s() {
    for hart in Hart::ALL {
        let kernel = Domain::HartKernel(hart);
        let first = Page::of(Holds::Code {
            domain: kernel,
            nth: 0,
        })
        .unwrap();
        let own = lies_in(first);
        let mut seen = [0; 4];
        for page in Page::all().filter(|page| writes(kernel, *page)) {
            let block = lies_in(page);
            let at = match block {
                1 => 0,
                PROGRAM_STORED => 2,
                PROGRAM_VALUE if hart == STEP_HART => 3,
                _ if block == own => 1,
                _ => usize::MAX,
            };
            assert!(at < 4, "{hart:?}: {page:?} in {block}");
            seen[at] += 1;
        }
        assert!(
            seen[0] > 0 && seen[1] > 0 && seen[2] > 0,
            "{hart:?}: {seen:?}"
        );
        assert_eq!(seen[3] > 0, hart == STEP_HART, "{hart:?}: {seen:?}");
    }
}

/// Every page that lies in a hart's block and that any domain may write is written by that
/// hart's kernel alone: its stack, and the code and page table of the user domains its hart
/// enters, which it writes in repair.
#[test]
fn every_page_of_a_hart_s_block_that_anything_may_write_is_written_by_that_hart_s_kernel_alone() {
    for hart in Hart::ALL {
        let kernel = Domain::HartKernel(hart);
        let first = Page::of(Holds::Code {
            domain: kernel,
            nth: 0,
        })
        .unwrap();
        let own = lies_in(first);
        let mut written = 0;
        for page in Page::all().filter(|page| lies_in(*page) == own) {
            for domain in Domain::all().filter(|domain| writes(*domain, page)) {
                assert_eq!(domain, kernel, "{page:?}");
                written += 1;
            }
        }
        assert!(written >= 32, "{hart:?}");
    }
}

/// The pair a reader found (`records/briefs/78-handback.md`, part 1, item 1): the
/// coordinator's first code page, which H0's kernel may write in repair, and the first page
/// of member 1's page table, which H2's kernel may write. One byte apart, one changed byte of
/// H0's own entry for the first would make H0's repair write over the second, a page of
/// another hart's user domain. The code and page table of each user domain lie in the block
/// of the hart that enters it, so the two lie in two blocks.
#[test]
fn the_coordinator_s_first_code_page_and_member_1_s_first_table_page_are_two_apart() {
    let code = Page::of(Holds::Code {
        domain: Domain::Observer(Seat::Coordinator),
        nth: 0,
    })
    .unwrap();
    let table = Page::of(Holds::PageTable {
        domain: Domain::Observer(Seat::Member(Third::One)),
        nth: 0,
    })
    .unwrap();
    let (code, table) = (number(code), number(table));
    assert_eq!(
        distance(code, table),
        Some(Distance::TwoApart),
        "{code:#x} {table:#x}"
    );
}

/// The pair a reader found (`records/briefs/75-handback.md`, part 2): a page of a hart's
/// kernel's stack and a page of that kernel's own page table. Laid in one block, H0's lowest
/// stack page and its table's page 14 were one byte apart, so one changed byte of H0's own
/// entry for that stack page would lay its stack on its own table. Each kernel's page table
/// lies in block 0, where nothing writes once boot is over, so the two lie in two blocks.
#[test]
fn h0_s_lowest_stack_page_and_its_own_table_s_page_14_are_two_apart() {
    let domain = Domain::HartKernel(Hart::H0);
    let stack = Page::of(Holds::Stack { domain, nth: 0 }).unwrap();
    let table = Page::of(Holds::PageTable { domain, nth: 14 }).unwrap();
    let (stack, table) = (number(stack), number(table));
    assert_eq!(
        distance(stack, table),
        Some(Distance::TwoApart),
        "{stack:#x} {table:#x}"
    );
}

/// The 128 pages of boot's code, by their numbers in the machine's memory: from the
/// kernel's start, one after another.
fn boot_s_code() -> core::ops::Range<usize> {
    let first = crate::address::KERNEL_AT >> PAGE_SHIFT;
    first..first + 128
}

/// The range the layout's test takes for boot's code is all of it: 128 pages, each the
/// machine's number of a page `parts` gives boot's code, and every such page among them. So
/// a range of one page, which would hold no hart's code off the other 127, does not pass.
#[test]
fn boot_s_code_as_the_layout_s_test_takes_it_is_its_128_pages_where_parts_lays_them() {
    assert_eq!(boot_s_code().len(), 128);
    let laid = Page::all()
        .filter(|page| matches!(page.holds(), Holds::Boot(Boot::Code(_))))
        .map(number);
    assert!(laid.eq(boot_s_code()));
}

#[test]
fn no_hart_s_kernel_s_code_page_is_one_of_the_128_pages_of_boot_s_code() {
    let mut code = 0;
    for page in Page::all() {
        if let Holds::Code {
            domain: Domain::HartKernel(_),
            ..
        } = page.holds()
        {
            let at = number(page);
            assert!(!boot_s_code().contains(&at), "{page:?} at {at:#x}");
            code += 1;
        }
    }
    assert_eq!(code, 4 * 128);
}
