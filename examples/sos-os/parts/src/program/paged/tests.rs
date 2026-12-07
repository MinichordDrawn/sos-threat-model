//! The tests of where a program's names lie in the machine's pages, written out here from
//! `programs.md`, "Where a program's pages lie", and `records/briefs/133`, decided 3, apart
//! from the code.

use super::*;
use crate::block::Block;
use crate::domain::Domain;
use crate::page::Holds;
use crate::paged::WORD_LEN;
use crate::program::Writer;
use sos_types::{Hart, Phase, Seat, Third};

/// Where `name` lies in the machine's memory: its first byte and just past its last.
fn span(name: Name) -> (usize, usize) {
    let at = name.in_page();
    let start = at.page().machine_address() + at.offset();
    (start, start + at.length())
}

/// The program's names that lie in `page`.
fn names_in(page: Page) -> impl Iterator<Item = Name> {
    Name::all().filter(move |name| name.in_page().page() == page)
}

/// Every writer a program's name has.
fn writers() -> impl Iterator<Item = Writer> {
    Hart::ALL
        .map(Writer::Kernel)
        .into_iter()
        .chain(Third::ALL.map(Writer::Member))
        .chain(Seat::ALL.map(Writer::Observer))
        .chain([Writer::Step])
}

#[test]
fn every_name_but_a_large_one_lies_whole_in_its_page_and_every_name_begins_on_a_word() {
    for name in Name::all() {
        let at = name.in_page();
        assert_eq!(at.offset() % WORD_LEN, 0, "{name:?}");
        if name.is_large() {
            assert_eq!(at.offset(), 0, "{name:?}");
        } else {
            assert_eq!(at.length(), name.place().length(), "{name:?}");
            assert!(at.end() <= PAGE_LEN, "{name:?}");
        }
    }
}

#[test]
fn no_two_of_a_program_s_names_overlap_nor_one_of_the_kernel_s_scope_s() {
    for name in Name::all() {
        let (a, b) = span(name);
        for other in Name::all().filter(|other| *other != name) {
            let (c, d) = span(other);
            assert!(b <= c || d <= a, "{name:?} and {other:?}");
        }
        for kernel in crate::map::Name::all() {
            let at = kernel.in_page();
            let c = at.page().machine_address() + at.offset();
            let d = c + at.length();
            assert!(b <= c || d <= a, "{name:?} and {kernel:?}");
        }
    }
}

/// A piece's code and page table lie whole on its own code or page-table pages, from the
/// first, in the block of the hart that enters the piece; and each OS member's reference of
/// one is as long, on pages of its own in the program's block of stored things.
#[test]
fn a_piece_s_code_and_table_and_each_reference_of_one_are_its_whole_run_on_pages_of_its_own() {
    for fixed in Fixed::all() {
        let domain = Domain::Program(fixed.piece());
        let thing = Name::Fixed(fixed).in_page();
        assert_eq!(
            (thing.offset(), thing.length()),
            (0, fixed.pages() * PAGE_LEN)
        );
        let first = thing.page().number();
        for nth in 0..fixed.pages() {
            let page = Page::at(first + nth).unwrap();
            let want = match fixed.kind() {
                Kind::Code => Holds::Code { domain, nth },
                Kind::PageTable => Holds::PageTable { domain, nth },
            };
            assert_eq!(page.holds(), want, "{fixed:?} {nth}");
            assert_eq!(
                page.block(),
                Block::Kernel(fixed.piece().hart()),
                "{fixed:?}"
            );
        }
        for member in Third::ALL {
            let reference = Name::Reference { member, of: fixed }.in_page();
            assert_eq!(reference.length(), thing.length(), "{fixed:?}");
            let first = reference.page().number();
            for nth in 0..fixed.pages() {
                let page = Page::at(first + nth).unwrap();
                let want = Holds::ProgramReference {
                    member,
                    of: fixed,
                    nth,
                };
                assert_eq!(page.holds(), want, "{fixed:?} {member:?}");
                assert_eq!(page.block(), Block::ProgramStored);
            }
        }
    }
}

/// The value's six names lie in its pages, alone in its block, and every other name that is
/// not large in a page of the program's block of stored things. Its pages are as many as
/// its length comes to (`records/briefs/141`, decided 4): one, as it is now.
#[test]
fn the_value_lies_alone_in_its_block_and_every_other_stored_thing_in_the_program_s_block() {
    let mut value = 0;
    for name in Name::all().filter(|name| !name.is_large()) {
        let page = name.in_page().page();
        match name {
            Name::Label(_) | Name::Bytes(_) | Name::Changed(_) => {
                assert_eq!(page.holds(), Holds::Program(ProgramStored::Value));
                assert_eq!(page.block(), Block::ProgramValue, "{name:?}");
                value += 1;
            }
            _ => assert_eq!(page.block(), Block::ProgramStored, "{name:?}"),
        }
    }
    assert_eq!(value, 6);
    let page = Page::of_program_stored(ProgramStored::Value);
    assert_eq!(names_in(page).count(), 6);
    assert_eq!(VALUE_PAGES, 1);
    assert_eq!(
        VALUE_PAGES,
        (2 * (1456_usize + 8 + 24)).div_ceil(crate::page::PAGE_LEN)
    );
    assert_eq!(
        crate::page::Page::all()
            .filter(|page| page.block() == Block::ProgramValue)
            .count(),
        VALUE_PAGES
    );
}

/// "A page holds things of one writer": every name in a page has the same writers in every
/// phase, but the stage's body, alone in its page, which the step writes too.
#[test]
fn every_name_in_a_page_has_the_same_writers_in_every_phase() {
    for name in Name::all() {
        for other in names_in(name.in_page().page()) {
            for phase in Phase::ALL {
                for by in writers() {
                    assert_eq!(
                        name.written_by(phase, by),
                        other.written_by(phase, by),
                        "{name:?} {other:?} {phase:?} {by:?}"
                    );
                }
            }
        }
    }
    let body = Name::Body.in_page().page();
    assert!(names_in(body).eq([Name::Body]));
}

/// Each name's offset in its page, written out: each of the value's slots its bytes, of 182
/// words, then the rows that changed, one word, then its label, of three; a second answer
/// after the first's three words; every other name at its page's start.
#[test]
fn each_name_lies_at_the_offset_written_out_here() {
    for name in Name::all() {
        let offset = match name {
            Name::Bytes(SlotId::Zero) => 0,
            Name::Changed(SlotId::Zero) => 1456,
            Name::Label(SlotId::Zero) => 1464,
            Name::Bytes(SlotId::One) => 1488,
            Name::Changed(SlotId::One) => 2944,
            Name::Label(SlotId::One) => 2952,
            Name::Second { .. } => 24,
            _ => 0,
        };
        assert_eq!(name.in_page().offset(), offset, "{name:?}");
    }
}

/// A round number and the stage's period are each one word alone at the start of a page;
/// an observer's two answers for one hart share a page; every other name that is not large
/// but the value's is alone in its page.
#[test]
fn which_names_share_a_page() {
    for name in Name::all().filter(|name| !name.is_large()) {
        let page = name.in_page().page();
        let with: usize = names_in(page).count();
        let want = match name {
            Name::Label(_) | Name::Bytes(_) | Name::Changed(_) => 6,
            Name::First { .. } | Name::Second { .. } => 2,
            _ => 1,
        };
        assert_eq!(with, want, "{name:?}");
        if matches!(name, Name::Round(_) | Name::StagePeriod) {
            assert_eq!(name.in_page().length(), WORD_LEN, "{name:?}");
        }
    }
}

#[test]
fn a_fixed_thing_s_place_among_the_references_is_found_again_from_it() {
    let mut start = 0;
    for fixed in Fixed::all() {
        assert_eq!(fixed.before(), start, "{fixed:?}");
        for nth in [0, fixed.pages() - 1] {
            assert_eq!(Fixed::at(start + nth), Some((fixed, nth)), "{fixed:?}");
        }
        start += fixed.pages();
    }
    assert_eq!(start, PROGRAM_REAL_PAGES);
    assert_eq!(PROGRAM_REAL_PAGES, 5 * (16 + 19));
    assert_eq!(Fixed::at(start), None);
    assert_eq!(Fixed::at(usize::MAX), None);
}
