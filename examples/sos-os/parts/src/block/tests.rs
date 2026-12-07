//! The blocks' tests: which block each page lies in, written out here from `harts.md`, "A
//! stray write, on four harts", and from `records/briefs/73` and `records/briefs/80`, apart
//! from the code; and the numbers a block has.

use super::*;
use crate::page::{Holds, Page, PAGES};
use crate::program::Piece;
use crate::tables::Doing;
use sos_types::{Hart, Seat, Side, Third};

/// The hart that enters each user domain, written out from `protocol.md`'s "Who is where"
/// and the step table for the counter: the coordinator and side A's step H0, member 0 H1,
/// member 1 and side B's step H2, member 2 H3.
fn entering(domain: Domain) -> Hart {
    match domain {
        Domain::Observer(Seat::Coordinator) => Hart::H0,
        Domain::Observer(Seat::Member(Third::Zero)) => Hart::H1,
        Domain::Observer(Seat::Member(Third::One)) => Hart::H2,
        Domain::Observer(Seat::Member(Third::Two)) => Hart::H3,
        Domain::Step(doing) if doing.side() == Side::A => Hart::H0,
        Domain::Step(_) => Hart::H2,
        Domain::HartKernel(hart) => hart,
        // The program's: its coordinator on H0, each member on its hart, its step on H2
        // (`records/briefs/130`, decided 8).
        Domain::Program(Piece::Observer(Seat::Coordinator)) => Hart::H0,
        Domain::Program(Piece::Observer(Seat::Member(Third::Zero))) => Hart::H1,
        Domain::Program(Piece::Observer(Seat::Member(Third::One)) | Piece::Step) => Hart::H2,
        Domain::Program(Piece::Observer(Seat::Member(Third::Two))) => Hart::H3,
    }
}

/// The block each page lies in, by what it holds, written out: block 0 for boot's code, the
/// page below its stack and its stack, with the firmware's places, and each hart's kernel's
/// page table (`records/briefs/83`, decided 1); block 1 for every stored thing and every
/// reference; blocks 2 to 7 for one user domain's stack each, in the order of the user
/// domains; and blocks 8 to 11 for each hart, in the order of the harts: its kernel's code,
/// page below its stack and stack, and the code and page table of each user domain and each
/// of the program's pieces it enters; block 12 for the program's stored things and the OS
/// members' references of its code and page tables; block 13 for its value; and blocks 14
/// to 18 for each of its pieces' stacks, the step's, the coordinator's, then each member's.
fn written_out(holds: Holds) -> usize {
    let user = |domain| Domain::users().position(|d| d == domain).unwrap();
    match holds {
        Holds::Boot(_)
        | Holds::PageTable {
            domain: Domain::HartKernel(_),
            ..
        } => 0,
        Holds::Stored(_) | Holds::Reference { .. } => 1,
        Holds::Stack {
            domain: Domain::HartKernel(hart),
            ..
        }
        | Holds::HartGuard(hart) => 8 + hart.index(),
        Holds::Stack {
            domain: Domain::Program(piece),
            ..
        } => match piece {
            Piece::Step => 14,
            Piece::Observer(Seat::Coordinator) => 15,
            Piece::Observer(Seat::Member(Third::Zero)) => 16,
            Piece::Observer(Seat::Member(Third::One)) => 17,
            Piece::Observer(Seat::Member(Third::Two)) => 18,
        },
        Holds::Stack { domain, .. } => 2 + user(domain),
        Holds::Code { domain, .. } | Holds::PageTable { domain, .. } => {
            8 + entering(domain).index()
        }
        Holds::Program(crate::page::ProgramStored::Value) => 13,
        Holds::Program(_) | Holds::ProgramReference { .. } => 12,
    }
}

#[test]
fn the_hart_written_out_for_each_user_domain_is_the_one_that_enters_it() {
    for domain in Domain::entered() {
        assert_eq!(domain.entered_by(), Some(entering(domain)), "{domain:?}");
    }
    let row = crate::tables::Row::all().next().unwrap();
    assert_eq!(entering(Domain::Step(Doing::new(row, Side::B))), Hart::H2);
}

#[test]
fn a_block_is_16384_pages_and_the_order_begins_512_pages_into_it() {
    assert_eq!(BLOCK_PAGES, 16_384);
    assert_eq!(BLOCK_LEN, 64 * 1024 * 1024);
    assert_eq!(ORDER_AT, 512);
    assert_eq!(ORDER_PLACES, 15_872);
}

/// Boot's, the stored things', each of the six user domains' stacks, and each of the four
/// harts', its kernel with the code and page tables of the user domains it enters: the
/// twelve; then the program's seven, its stored things', its value's and one for the stack
/// of each of its five pieces (`records/briefs/133`, decided 3): nineteen.
#[test]
fn nineteen_blocks_hold_pages_the_twelve_and_the_program_s_seven() {
    assert_eq!(BLOCKS, 1 + 1 + 6 + 4 + 1 + 1 + 5);
    assert_eq!(BLOCKS, 19);
    assert_eq!(PROGRAM_BLOCKS, 7);
}

/// The program's blocks come after the twelve, and none of the twelve moves: its stored
/// things in block 12, its value in block 13, and the stack of each of its pieces, in the
/// order of its pieces, the step's first, in blocks 14 to 18.
#[test]
fn the_program_s_blocks_come_after_the_twelve_its_stored_things_its_value_then_its_stacks() {
    assert_eq!(Block::ProgramStored.number(), 12);
    assert_eq!(Block::ProgramValue.number(), 13);
    for (k, piece) in Piece::ALL.into_iter().enumerate() {
        assert_eq!(Block::ProgramStack(piece).number(), 14 + k, "{piece:?}");
        assert_eq!(
            Block::at(14 + k),
            Some(Block::ProgramStack(piece)),
            "{piece:?}"
        );
    }
    assert_eq!(Block::ProgramStack(Piece::Step).number(), 14);
    assert_eq!(
        Block::ProgramStack(Piece::Observer(Seat::Member(Third::Two))).number(),
        18
    );
    assert_eq!(Block::at(12), Some(Block::ProgramStored));
    assert_eq!(Block::at(13), Some(Block::ProgramValue));
    // The twelve are where they were.
    assert_eq!(Block::at(0), Some(Block::Boot));
    assert_eq!(Block::at(1), Some(Block::Stored));
    assert_eq!(Block::at(11), Some(Block::Kernel(Hart::H3)));
}

#[test]
fn every_page_lies_in_the_block_written_out_for_what_it_holds() {
    let mut each = [0; 19];
    for page in Page::all() {
        let want = written_out(page.holds());
        assert_eq!(page.block().number(), want, "{page:?}");
        each[want] += 1;
    }
    // Boot's 177 and the four harts' kernels' page tables of 19, 253; the stored things' 45,
    // the three input copies' 3 and the references' 3 * 798 of the twenty real things; 8 of
    // each user domain's stack;
    // and each hart's: its kernel's 128 of code, the page below its stack and 32 of stack,
    // 161, and 16 of code and 19 of page table for each user domain and each of the program's
    // pieces it enters, three for H0, two for H1 and H3, and four for H2; the program's
    // stored things, its round numbers 4, its answers 16, the OS members' answers about it
    // 12, its votes 16, its stage 3, and the OS members' references of its ten fixed things,
    // 3 * 5 * (16 + 19); its value's page; and 8 of each of its pieces' stacks.
    assert_eq!(
        each,
        [
            253,
            2442,
            8,
            8,
            8,
            8,
            8,
            8,
            161 + 3 * 35,
            161 + 2 * 35,
            161 + 4 * 35,
            161 + 2 * 35,
            4 + 16 + 12 + 16 + 3 + 525,
            1,
            8,
            8,
            8,
            8,
            8
        ],
        "{each:?}"
    );
    assert_eq!(each[1], 45 + 3 + 3 * 798);
    assert_eq!(each[12], 576);
}

/// Block 0 holds boot's pages and then each hart's kernel's page table, in the order of the
/// harts, and nothing else (`records/briefs/83`, decided 1): nothing writes any of it once
/// boot is over.
#[test]
fn block_0_holds_boot_s_pages_then_each_hart_s_kernel_s_page_table_and_nothing_else() {
    let mut pages = Page::all().filter(|page| page.block() == Block::Boot);
    for _ in 0..128 + 1 + 48 {
        assert!(matches!(pages.next().unwrap().holds(), Holds::Boot(_)));
    }
    for hart in Hart::ALL {
        let domain = Domain::HartKernel(hart);
        for nth in 0..19 {
            assert_eq!(
                pages.next().unwrap().holds(),
                Holds::PageTable { domain, nth },
                "{hart:?}"
            );
        }
    }
    assert_eq!(pages.next(), None);
}

#[test]
fn each_hart_s_block_holds_its_kernel_and_the_user_domains_it_enters_and_nothing_else() {
    for hart in Hart::ALL {
        let domain = Domain::HartKernel(hart);
        let first = Page::of(Holds::Code { domain, nth: 0 }).unwrap().block();
        let mut pages = [0; 2];
        for page in Page::all().filter(|page| page.block() == first) {
            let its_own = matches!(
                page.holds(),
                Holds::Code { domain: d, .. }
                | Holds::Stack { domain: d, .. } if d == domain
            ) || page.holds() == Holds::HartGuard(hart);
            let entered = matches!(
                page.holds(),
                Holds::Code { domain: d, .. }
                | Holds::PageTable { domain: d, .. } if d.is_user() && entering(d) == hart
            );
            assert!(its_own || entered, "{hart:?}: {page:?}");
            pages[usize::from(entered)] += 1;
        }
        // The user domains and the program's pieces it enters: H0 the coordinator, side A's
        // step and the program's coordinator; H1 member 0 and the program's member 0; H2
        // member 1, side B's step, the program's step and its member 1; H3 member 2 and the
        // program's member 2.
        let users = match hart {
            Hart::H0 => 3,
            Hart::H2 => 4,
            Hart::H1 | Hart::H3 => 2,
        };
        assert_eq!(pages, [128 + 1 + 32, users * (16 + 19)], "{hart:?}");
    }
}

#[test]
fn the_order_fits_the_places_a_block_has_past_where_it_begins() {
    const { assert!(PAGES <= ORDER_PLACES) };
    assert_eq!(PAGES, 4389);
}

/// How many pages each block's stretch has, from where the order begins in it to just past
/// its last page, by block number, written out from the order in `page`'s test: block 0
/// ends with H3's kernel's page table, page 252; block 1 with the members' references of the
/// real things, page 2694, past the three input copies; user domain `n`'s stack is pages
/// 2695 + 8n to 2702 + 8n, alone in block 2 + n; the harts' blocks are H0's pages 2743 to
/// 3008, H1's 3009 to 3239, H2's 3240 to 3540 and H3's 3541 to 3771, blocks 8 to 11; the
/// program's stored things are pages 3772 to 4347, block 12, its value page 4348, block 13,
/// and its piece `n`'s stack pages 4349 + 8n to 4356 + 8n, alone in block 14 + n.
const LENGTHS: &[usize] = &[
    253, 2695, 2703, 2711, 2719, 2727, 2735, 2743, 3009, 3240, 3541, 3772, 4348, 4349, 4357, 4365,
    4373, 4381, 4389,
];

#[test]
fn each_block_is_as_long_as_its_own_pages_and_no_longer() {
    assert_eq!(LENGTHS.len(), BLOCKS);
    for (number, pages) in LENGTHS.iter().copied().enumerate() {
        let block = Block::at(number).unwrap();
        assert_eq!(block.length(), pages * PAGE_LEN, "block {number}");
        let last = Page::all()
            .filter(|page| page.block() == block)
            .map(|page| page.number() + 1)
            .max();
        assert_eq!(last, Some(pages), "block {number}");
    }
}

/// Where each block's first page is, by block number, written out from the order in
/// `page`'s test: boot's code, page 0; the round numbers, 253; user domain `n`'s stack,
/// 2695 + 8n; each hart's kernel's code, H0's 2743, H1's 3009, H2's 3240, H3's 3541; the
/// program's round numbers, 3772; its value, 4348; and its piece `n`'s stack, 4349 + 8n.
const STARTS: &[usize] = &[
    0, 253, 2695, 2703, 2711, 2719, 2727, 2735, 2743, 3009, 3240, 3541, 3772, 4348, 4349, 4357,
    4365, 4373, 4381,
];

#[test]
fn each_block_begins_at_its_own_first_page() {
    assert_eq!(STARTS.len(), BLOCKS);
    for (number, first) in STARTS.iter().copied().enumerate() {
        let block = Block::at(number).unwrap();
        assert_eq!(block.start(), first * PAGE_LEN, "block {number}");
        let lowest = Page::all()
            .filter(|page| page.block() == block)
            .map(Page::number)
            .min();
        assert_eq!(lowest, Some(first), "block {number}");
    }
}

/// Where each block's first page that is not boot's lies, by block number: in block 0 the
/// first of H0's kernel's page table, page 177, just past boot's stack; in every other block
/// its first page. From there to its end lie its pages that are not boot's and no other.
#[test]
fn each_block_s_pages_past_boot_s_begin_at_its_first_page_that_is_not_boot_s() {
    for (number, first) in STARTS.iter().copied().enumerate() {
        let block = Block::at(number).unwrap();
        let first = if number == 0 { 177 } else { first };
        assert_eq!(block.start_past_boot(), first * PAGE_LEN, "block {number}");
        let past_boot = |page: &Page| !matches!(page.holds(), Holds::Boot(_));
        let want = Page::all().filter(|page| page.block() == block && past_boot(page));
        let end = block.length() / PAGE_LEN;
        assert!(Page::in_block(block, first..end).eq(want), "block {number}");
    }
}

/// Every block's pages are one run of numbers in the order, from its first to its last,
/// with no page of another block between.
#[test]
fn each_block_s_pages_are_one_run_of_numbers() {
    for number in 0..BLOCKS {
        let block = Block::at(number).unwrap();
        let numbers = || {
            Page::all()
                .filter(move |page| page.block() == block)
                .map(Page::number)
        };
        let first = numbers().min().unwrap();
        let count = numbers().count();
        assert!(numbers().eq(first..first + count), "block {number}");
    }
}

#[test]
fn the_blocks_are_numbered_boot_s_the_stored_things_each_stack_then_each_hart_s() {
    for hart in Hart::ALL {
        assert_eq!(Block::Kernel(hart).number(), 8 + hart.index());
        assert_eq!(Block::at(8 + hart.index()), Some(Block::Kernel(hart)));
    }
    for kernel in Domain::hart_kernels() {
        assert_eq!(UserStack::of(kernel), None, "{kernel:?}");
    }
    for (place, domain) in Domain::users().enumerate() {
        let stack = UserStack::of(domain).unwrap();
        assert_eq!(stack.place(), place);
        assert_eq!(stack.domain(), Some(domain));
        assert_eq!(Block::Stack(stack).number(), 2 + place);
        assert_eq!(Block::Stack(stack).offset(), (2 + place) * BLOCK_LEN);
        assert_eq!(Block::at(2 + place), Some(Block::Stack(stack)));
    }
    for number in 0..BLOCKS {
        let block = Block::at(number).unwrap();
        assert_eq!(block.number(), number);
        assert_eq!(block.offset(), number * BLOCK_LEN);
    }
    assert_eq!(Block::at(BLOCKS), None);
    assert_eq!(Block::at(usize::MAX), None);
}
