//! The tests of places and where they lie in both views.

extern crate alloc;

use super::*;
use alloc::vec::Vec;
use sos_parts::address::{Region, KERNEL_AT};
use sos_parts::block::BLOCK_LEN;
use sos_parts::page::PAGE_TABLE_PAGES;
use sos_parts::paged::WORD_LEN;
use sos_parts::real::Real;
use sos_types::Hart;

/// Whether nothing reaches `page` as bytes, in either view: every page of boot's, its code,
/// its stack and the page below it, which are in no domain; the page below a hart's
/// kernel's stack; and every stack. Written down here, from `spaces.md` and `harts.md`.
fn unreached(page: Page) -> bool {
    matches!(
        page.holds(),
        Holds::Boot(_) | Holds::HartGuard(_) | Holds::Stack { .. }
    )
}

/// The stretch `page` lies in, its block's number and the number of the stretch's first
/// page, written down here from `harts.md`, "A stray write, on four harts",
/// `records/briefs/73`, `80` and `83`, and `records/briefs/133`: block 0 for each hart's
/// kernel's page table, from H0's first table page, 177, past boot's pages; block 1 for
/// every stored thing and reference, from page 253; blocks 8 to 11 for each hart's block,
/// from its kernel's first code page, H0's 2743, H1's 3009, H2's 3240 and H3's 3541: its
/// kernel's code, and the code and page table of each user domain and each of the program's
/// pieces the hart enters, which `entering` writes out; block 12 for the program's stored
/// things and the OS members' references of its things, from page 3772; and block 13 for
/// its value, page 4348. Nothing else is a place.
fn written_out(page: Page) -> Option<(Stretch, usize, usize)> {
    let hart_s = |hart: Hart| {
        let first = [2743, 3009, 3240, 3541][hart.index()];
        Some((kernel_s(hart), 8 + hart.index(), first))
    };
    match page.holds() {
        Holds::Stored(_) | Holds::Reference { .. } => Some((Stretch::STORED, 1, 253)),
        Holds::PageTable {
            domain: Domain::HartKernel(_),
            ..
        } => Some((Stretch::TABLES, 0, 177)),
        Holds::Code { domain, .. } | Holds::PageTable { domain, .. } => hart_s(entering(domain)),
        Holds::Program(sos_parts::page::ProgramStored::Value) => {
            Some((Stretch::of(Block::ProgramValue).unwrap(), 13, 4348))
        }
        Holds::Program(_) | Holds::ProgramReference { .. } => {
            Some((Stretch::of(Block::ProgramStored).unwrap(), 12, 3772))
        }
        Holds::Boot(_) | Holds::HartGuard(_) | Holds::Stack { .. } => None,
    }
}

/// The hart whose block a domain's code and page table lie in, written out from
/// `protocol.md`'s "Who is where", the step table for the counter and `records/briefs/130`,
/// decided 8: a hart's kernel's in its own; the coordinator's, side A's step's and the
/// program's coordinator's in H0's, member 0's and the program's member 0's in H1's, member
/// 1's, side B's step's, the program's step's and its member 1's in H2's, member 2's and the
/// program's member 2's in H3's.
fn entering(domain: Domain) -> Hart {
    use sos_parts::program::Piece;
    use sos_types::{Seat, Side, Third};
    match domain {
        Domain::HartKernel(hart) => hart,
        Domain::Observer(Seat::Coordinator)
        | Domain::Program(Piece::Observer(Seat::Coordinator)) => Hart::H0,
        Domain::Observer(Seat::Member(Third::Zero))
        | Domain::Program(Piece::Observer(Seat::Member(Third::Zero))) => Hart::H1,
        Domain::Observer(Seat::Member(Third::One))
        | Domain::Program(Piece::Observer(Seat::Member(Third::One)) | Piece::Step) => Hart::H2,
        Domain::Observer(Seat::Member(Third::Two))
        | Domain::Program(Piece::Observer(Seat::Member(Third::Two))) => Hart::H3,
        Domain::Step(doing) if doing.side() == Side::A => Hart::H0,
        Domain::Step(_) => Hart::H2,
    }
}

/// How far above block 0 `page`'s block lies, as written out above.
fn block_offset(page: Page) -> usize {
    written_out(page).unwrap().1 * BLOCK_LEN
}

/// How far `page` lies from where its stretch begins: past its stretch's first page.
fn in_its_stretch(page: Page) -> usize {
    (page.number() - written_out(page).unwrap().2) * PAGE_LEN
}

/// Every place there is that both views give an address to read: every name's, the
/// program's among them, and every page of every page table, each a real thing, every user
/// domain's, every program's piece's and every hart's kernel's.
fn every_place() -> impl Iterator<Item = Place> {
    let tables = Domain::all().flat_map(|domain| {
        (0..PAGE_TABLE_PAGES).map(move |nth| Place::of_table(domain, nth).unwrap())
    });
    let program = sos_parts::program::Name::all().map(Place::of_program);
    Name::all().map(Place::of).chain(program).chain(tables)
}

/// Whether `page` is a page of a hart's kernel's code.
fn kernel_s_code(page: Page) -> bool {
    matches!(
        page.holds(),
        Holds::Code {
            domain: Domain::HartKernel(_),
            ..
        }
    )
}

/// Whether `page` is a page of a hart's kernel's own page table.
fn kernel_s_table(page: Page) -> bool {
    matches!(
        page.holds(),
        Holds::PageTable {
            domain: Domain::HartKernel(_),
            ..
        }
    )
}

/// Whether `kernel`'s code and page table are real things, written out from `harts.md`,
/// step 8: every hart's kernel's.
fn real(kernel: Domain) -> bool {
    matches!(kernel, Domain::HartKernel(_))
}

#[test]
fn a_name_s_place_is_its_page_and_its_place_in_the_page_from_parts() {
    for name in Name::all() {
        let place = Place::of(name);
        let at = name.in_page();
        assert_eq!(
            (place.page(), place.offset(), place.length()),
            (at.page(), at.offset(), at.length()),
            "{name:?}"
        );
    }
}

#[test]
fn a_page_table_s_place_is_its_whole_page_for_every_domain_and_none_past_its_pages() {
    for domain in Domain::all() {
        for nth in 0..PAGE_TABLE_PAGES {
            let place = Place::of_table(domain, nth).unwrap();
            let page = Page::of(Holds::PageTable { domain, nth }).unwrap();
            assert_eq!(
                (place.page(), place.offset(), place.length()),
                (page, 0, PAGE_LEN),
                "{domain:?} {nth}"
            );
        }
        assert_eq!(Place::of_table(domain, PAGE_TABLE_PAGES), None);
    }
}

#[test]
fn at_boot_a_place_lies_at_the_machine_s_address_from_the_kernel_s_start() {
    for name in Name::all() {
        let place = Place::of(name);
        let page = place.page();
        let want = KERNEL_AT + block_offset(page) + page.number() * PAGE_LEN + place.offset();
        assert_eq!(View::Machine.address(place), Some(want), "{name:?}");
    }
    for domain in Domain::all() {
        for nth in 0..PAGE_TABLE_PAGES {
            let place = Place::of_table(domain, nth).unwrap();
            let page = place.page();
            let want = KERNEL_AT + block_offset(page) + page.number() * PAGE_LEN;
            assert_eq!(View::Machine.address(place), Some(want), "{domain:?} {nth}");
        }
    }
}

#[test]
fn through_the_table_a_place_lies_at_its_page_s_one_address_in_the_table_s_region() {
    for name in Name::all() {
        let place = Place::of(name);
        let page = place.page().table_address().unwrap().get();
        let at = View::Table.address(place).unwrap();
        assert_eq!(at, page + place.offset(), "{name:?}");
        assert!(Region::Table.holds(place.page().table_address().unwrap()));
        assert_eq!(
            at - Region::Table.start().get(),
            View::Machine.address(place).unwrap() - KERNEL_AT
        );
    }
}

#[test]
fn neither_view_gives_an_address_for_boot_s_pages_the_page_below_a_kernel_s_stack_or_a_stack() {
    let mut none = 0;
    for page in Page::all().filter(|page| unreached(*page)) {
        none += 1;
        for view in [View::Machine, View::Table] {
            assert_eq!(view.page_address(page), None, "{page:?} {view:?}");
        }
    }
    assert!(none > 0);
}

/// Each hart's kernel's page table is a real thing (`harts.md`, step 8): the members read it
/// through their tables, and only boot writes it, with translation off. It lies in block 0
/// (`records/briefs/83`, decided 1).
#[test]
fn each_hart_s_kernel_s_table_is_written_at_boot_and_read_through_the_table_and_never_written_there(
) {
    for hart in Hart::ALL {
        for nth in 0..PAGE_TABLE_PAGES {
            let place = Place::of_table(Domain::HartKernel(hart), nth).unwrap();
            let page = place.page();
            let block = 0;
            let through =
                Region::Table.start().get() + block * BLOCK_LEN + page.number() * PAGE_LEN;
            assert_eq!(View::Machine.address(place), Some(page.machine_address()));
            assert_eq!(
                View::Machine.write_address(place),
                Some(page.machine_address())
            );
            assert_eq!(View::Table.address(place), Some(through), "{hart:?} {nth}");
            assert_eq!(View::Table.write_address(place), None, "{hart:?} {nth}");
        }
    }
}

/// Each hart's kernel's code is a real thing: the members read it through their tables,
/// boot reads it to copy it, and nothing writes it.
#[test]
fn each_hart_s_kernel_s_code_is_read_in_both_views_and_written_in_neither() {
    for kernel in hart_kernels() {
        let code = Place::of(Name::Fixed(
            Real::all()
                .find(|real| real.domain() == kernel && real.pages() > PAGE_TABLE_PAGES)
                .unwrap()
                .fixed(),
        ));
        let instructions = Place::of_hart_instructions(kernel).unwrap();
        assert_eq!(code.page(), instructions.page());
        assert!(kernel_s_code(code.page()));
        for view in [View::Machine, View::Table] {
            assert!(view.address(code).is_some(), "{kernel:?} {view:?}");
            assert_eq!(view.write_address(code), None, "{kernel:?} {view:?}");
        }
    }
}

#[test]
fn every_other_page_lies_at_its_own_address_in_each_view_to_read_and_to_write() {
    for page in Page::all().filter(|page| !unreached(*page)) {
        let from = block_offset(page) + page.number() * PAGE_LEN;
        let at = KERNEL_AT + from;
        let through = Region::Table.start().get() + from;
        assert_eq!(View::Machine.page_address(page), Some(at), "{page:?}");
        assert_eq!(View::Table.page_address(page), Some(through), "{page:?}");
    }
    for name in Name::all() {
        let place = Place::of(name);
        let never = kernel_s_code(place.page());
        let not_through = never || kernel_s_table(place.page());
        let machine = (!never).then(|| View::Machine.address(place).unwrap());
        let table = (!not_through).then(|| View::Table.address(place).unwrap());
        assert_eq!(View::Machine.write_address(place), machine, "{name:?}");
        assert_eq!(View::Table.write_address(place), table, "{name:?}");
    }
}

#[test]
fn a_real_name_s_place_is_its_whole_run_and_two_places_meet_only_where_they_share_a_byte() {
    for real in Real::all() {
        let thing = Place::of(Name::Fixed(real.fixed()));
        assert_eq!((thing.offset(), thing.length()), (0, real.length()));
        let start = in_its_stretch(thing.page());
        assert_eq!(thing.span(), (start, start + real.length()), "{real:?}");
        assert!(thing.meets(thing));
        for view in [View::Machine, View::Table] {
            let at = view.address(thing).unwrap();
            assert_eq!(at, view.page_address(thing.page()).unwrap(), "{real:?}");
        }
    }
    for name in Name::all() {
        let a = Place::of(name);
        for other in Name::all() {
            let b = Place::of(other);
            assert_eq!(a.meets(b), name == other, "{name:?} {other:?}");
        }
    }
    // A place of one hart's kernel and one of block 1 never meet: they lie in two
    // stretches.
    let code = Place::of_table(Domain::HartKernel(Hart::H0), 0).unwrap();
    let stored = every_place()
        .find(|place| place.stretch() == Some(Stretch::STORED))
        .unwrap();
    assert!(!code.meets(stored) && !stored.meets(code));
}

/// Two places of two stretches never meet, even where their spans, each from where its own
/// stretch begins, share a number: they lie in two blocks of the machine's memory. Every
/// stretch begins at its block's first page that is not boot's, so the first place of each
/// has a span from zero, and the first places of any two stretches share one.
#[test]
fn two_places_of_two_stretches_never_meet_even_where_their_spans_share_a_number() {
    let share = |a: Place, b: Place| {
        let ((a_start, a_end), (b_start, b_end)) = (a.span(), b.span());
        a_start < b_end && b_start < a_end
    };
    let mut pairs = 0;
    let places: Vec<Place> = every_place()
        .chain(hart_kernels().map(|kernel| Place::of_hart_instructions(kernel).unwrap()))
        .collect();
    for a in &places {
        for b in places.iter().filter(|b| b.stretch() != a.stretch()) {
            assert!(!a.meets(*b) && !b.meets(*a), "{a:?} {b:?}");
            pairs += usize::from(share(*a, *b));
        }
    }
    assert!(pairs > 0);
    let first = |stretch| {
        places
            .iter()
            .copied()
            .filter(|place| place.stretch() == Some(stretch))
            .min_by_key(|place| place.span().0)
            .unwrap()
    };
    let (run, page) = (first(kernel_s(Hart::H1)), first(Stretch::STORED));
    assert_eq!((run.span().0, page.span().0), (0, 0));
    assert!(share(run, page));
    assert!(!run.meets(page) && !page.meets(run));
    let table = first(Stretch::TABLES);
    assert_eq!(table.span().0, 0);
    assert!(share(table, page) && share(table, run));
    assert!(!table.meets(page) && !table.meets(run));
}

/// `hart`'s kernel's block's stretch, made here as `place` alone may.
const fn kernel_s(hart: Hart) -> Stretch {
    Stretch(Block::Kernel(hart))
}

/// Every stretch, written out: block 0's, block 1's, each hart's block's, in the order of
/// the harts, and the program's block of stored things' and its value's.
const STRETCHES: [Stretch; 8] = [
    Stretch(Block::Boot),
    Stretch(Block::Stored),
    kernel_s(Hart::H0),
    kernel_s(Hart::H1),
    kernel_s(Hart::H2),
    kernel_s(Hart::H3),
    Stretch(Block::ProgramStored),
    Stretch(Block::ProgramValue),
];

#[test]
fn every_place_lies_in_its_page_s_block_s_stretch_inside_it() {
    assert_eq!(Stretch::ALL, STRETCHES);
    assert_eq!(
        (Stretch::TABLES, Stretch::STORED),
        (STRETCHES[0], STRETCHES[1])
    );
    let mut each = [0; 8];
    // Every place both views give to read, and every hart's kernel's page table and
    // instructions, which the machine's view gives for each kernel.
    let kernels = hart_kernels().into_iter().flat_map(|kernel| {
        (0..PAGE_TABLE_PAGES)
            .map(move |nth| Place::of_table(kernel, nth).unwrap())
            .chain(Place::of_hart_instructions(kernel))
    });
    for place in every_place().chain(kernels) {
        let stretch = place.stretch().unwrap();
        let (want, _, _) = written_out(place.page()).unwrap();
        assert_eq!(stretch, want, "{place:?}");
        assert_eq!(stretch.block(), place.page().block(), "{place:?}");
        assert_eq!(Stretch::of(stretch.block()), Some(stretch));
        let (start, end) = place.span();
        assert_eq!(start, in_its_stretch(place.page()) + place.offset());
        assert_eq!(end, start + place.length(), "{place:?}");
        assert!(end <= stretch.length(), "{place:?}");
        each[STRETCHES.iter().position(|s| *s == stretch).unwrap()] += 1;
    }
    // Every stretch holds a place: H1's, H2's and H3's kernels' their instructions, and
    // block 0's the kernels' page tables.
    assert!(each.iter().all(|places| *places > 0), "{each:?}");
    for page in Page::all() {
        let reached = Stretch::of(page.block()).is_some();
        let unreached_block =
            matches!(page.holds(), Holds::Stack { domain, .. } if domain.is_user());
        assert_eq!(reached, !unreached_block, "{page:?}");
    }
    // Boot's pages lie in block 0, before where its stretch begins: no stretch spans one.
    for page in Page::all().filter(|page| matches!(page.holds(), Holds::Boot(_))) {
        assert_eq!(page.block(), Stretch::TABLES.block(), "{page:?}");
        assert!(
            (page.number() + 1) * PAGE_LEN <= Stretch::TABLES.start(),
            "{page:?}"
        );
    }
}

/// How many pages each stretch has, from its block's first page that is not boot's to just
/// past its last, written out from the order: block 0's from H0's kernel's page table, page
/// 177, to H3's, page 252, four tables of nineteen; block 1's from the round numbers, page
/// 253, to the members' references of the real things, page 2694; each hart's block's, from
/// its kernel's code to its kernel's stack, 161 for its kernel and 35 for each user domain
/// and each of the program's pieces it enters: 266 for H0, 231 for H1 and H3, 301 for H2;
/// the program's stored things', pages 3772 to 4347, 576; and its value's, page 4348.
#[test]
fn each_stretch_is_as_long_as_its_own_block_s_pages_and_no_longer() {
    let pages = [76, 2442, 266, 231, 301, 231, 576, 1];
    for (stretch, pages) in STRETCHES.into_iter().zip(pages) {
        assert_eq!(stretch.length(), pages * PAGE_LEN, "{stretch:?}");
        let numbers = || {
            Page::all()
                .filter(move |page| page.block() == stretch.block())
                .filter(|page| !matches!(page.holds(), Holds::Boot(_)))
                .map(Page::number)
        };
        let (first, last) = (numbers().min().unwrap(), numbers().max().unwrap());
        assert_eq!(stretch.start(), first * PAGE_LEN, "{stretch:?}");
        assert_eq!(
            stretch.length(),
            (last + 1 - first) * PAGE_LEN,
            "{stretch:?}"
        );
    }
}

#[test]
fn every_name_begins_on_a_word_in_both_views() {
    for name in Name::all() {
        for view in [View::Machine, View::Table] {
            let at = view.address(Place::of(name)).unwrap();
            assert_eq!(at % WORD_LEN, 0, "{name:?} {view:?}");
        }
    }
}

#[test]
fn in_each_view_a_place_lies_at_its_span_from_where_its_stretch_begins() {
    for place in every_place() {
        let stretch = place.stretch().unwrap();
        for view in [View::Machine, View::Table] {
            let (start, _) = place.span();
            assert_eq!(
                view.address(place),
                Some(view.first(stretch) + start),
                "{view:?} {place:?}"
            );
        }
    }
    // Where each stretch begins, written out: its block above block 0, and its first page
    // past where the order begins in it.
    let firsts = [
        (0, 177),
        (1, 253),
        (8, 2743),
        (9, 3009),
        (10, 3240),
        (11, 3541),
        (12, 3772),
        (13, 4348),
    ];
    let table = Region::Table.start().get();
    for (stretch, (block, first)) in STRETCHES.into_iter().zip(firsts) {
        let from = block * BLOCK_LEN + first * PAGE_LEN;
        assert_eq!(
            View::Machine.first(stretch),
            KERNEL_AT + from,
            "{stretch:?}"
        );
        assert_eq!(View::Table.first(stretch), table + from, "{stretch:?}");
    }
}

#[test]
fn a_place_is_large_exactly_where_it_is_a_real_thing_a_reference_of_one_or_a_page_table_s_page() {
    for name in Name::all() {
        let want = if name.real().is_some() {
            Thing::Large
        } else {
            Thing::Small
        };
        assert_eq!(Place::of(name).thing(), want, "{name:?}");
    }
    for domain in Domain::all() {
        for nth in 0..PAGE_TABLE_PAGES {
            let place = Place::of_table(domain, nth).unwrap();
            assert_eq!(place.thing(), Thing::Large, "{domain:?} {nth}");
        }
    }
}

/// Every hart's kernel, written out from `harts.md`: one for each of the four harts.
fn hart_kernels() -> [Domain; 4] {
    [Hart::H0, Hart::H1, Hart::H2, Hart::H3].map(Domain::HartKernel)
}

/// A hart's kernel's instructions, the first run of its code pages, 112 of its 128
/// (`records/briefs/63`, and `135`), are one large place, from its first code page: what
/// boot reads a word at a time, by the reader of a kernel as laid.
#[test]
fn a_hart_s_kernel_s_instructions_are_one_large_place_its_first_112_pages() {
    for hart in Hart::ALL {
        let kernel = Domain::HartKernel(hart);
        let place = Place::of_hart_instructions(kernel).unwrap();
        let first = Page::of(Holds::Code {
            domain: kernel,
            nth: 0,
        })
        .unwrap();
        assert_eq!(
            (place.page(), place.offset(), place.length()),
            (first, 0, 112 * PAGE_LEN),
            "{kernel:?}"
        );
        assert_eq!(place.thing(), Thing::Large, "{kernel:?}");
        // Its kernel's code is the first of its block's pages, so its span is from zero.
        assert_eq!(place.span(), (0, 112 * PAGE_LEN), "{kernel:?}");
        assert_eq!(place.stretch(), Some(kernel_s(hart)), "{kernel:?}");
        assert!(place.span().1 <= kernel_s(hart).length(), "{kernel:?}");
        // Its run is its own code pages and no other page.
        let last = Page::of(Holds::Code {
            domain: kernel,
            nth: 95,
        })
        .unwrap();
        assert_eq!(last.number(), first.number() + 95, "{kernel:?}");
    }
}

#[test]
fn no_domain_but_a_hart_s_kernel_has_its_instructions_as_this_place() {
    for domain in Domain::users() {
        assert_eq!(Place::of_hart_instructions(domain), None, "{domain:?}");
    }
}

/// A hart's kernel's code is read at boot, and through the table where it is a real thing,
/// every hart's kernel's, which the members compare; nothing writes it.
#[test]
fn a_hart_s_kernel_s_code_is_read_at_boot_and_through_the_table_if_real_and_written_in_neither_view(
) {
    for kernel in hart_kernels() {
        let place = Place::of_hart_instructions(kernel).unwrap();
        assert_eq!(
            View::Machine.address(place),
            Some(place.page().machine_address()),
            "{kernel:?}"
        );
        let through = place.page().table_address().unwrap().get();
        let want = real(kernel).then_some(through);
        assert_eq!(View::Table.address(place), want, "{kernel:?}");
        assert_eq!(View::Machine.write_address(place), None, "{kernel:?}");
        assert_eq!(View::Table.write_address(place), None, "{kernel:?}");
    }
}

/// A hart's kernel's page table is boot's alone to write: boot builds it with translation
/// off, and the machine walks it while that kernel runs. So the machine's view gives every
/// page of it to read and to write, and the table's view gives it no address to write, and
/// one to read where it is a real thing, every hart's kernel's, which the members compare.
#[test]
fn a_hart_s_kernel_s_page_table_is_written_and_read_at_boot_and_if_real_read_through_the_table() {
    for kernel in &hart_kernels() {
        for nth in 0..PAGE_TABLE_PAGES {
            let place = Place::of_table(*kernel, nth).unwrap();
            let lies = place.page().machine_address();
            assert_eq!(View::Machine.address(place), Some(lies), "{kernel:?} {nth}");
            assert_eq!(
                View::Machine.write_address(place),
                Some(lies),
                "{kernel:?} {nth}"
            );
            let through = place.page().table_address().unwrap().get();
            let want = real(*kernel).then_some(through);
            assert_eq!(View::Table.address(place), want, "{kernel:?} {nth}");
            assert_eq!(View::Table.write_address(place), None, "{kernel:?} {nth}");
        }
    }
}

/// Every hart's kernel's code is also a name's place, the real thing's, whose run its
/// instructions begin: the one other place they meet.
#[test]
fn a_hart_s_kernel_s_instructions_meet_themselves_and_no_other_place_but_its_code_s_name_if_real() {
    for kernel in hart_kernels() {
        let place = Place::of_hart_instructions(kernel).unwrap();
        assert!(place.meets(place), "{kernel:?}");
        for other in every_place() {
            let its_name = real(kernel)
                && other.stretch() == place.stretch()
                && other.span().0 == place.span().0
                && other.span().1 > place.span().1;
            assert_eq!(place.meets(other), its_name, "{kernel:?} {other:?}");
            assert_eq!(other.meets(place), its_name, "{kernel:?} {other:?}");
        }
        for other in hart_kernels().into_iter().filter(|other| *other != kernel) {
            let other = Place::of_hart_instructions(other).unwrap();
            assert!(!place.meets(other), "{kernel:?} {other:?}");
        }
    }
}
