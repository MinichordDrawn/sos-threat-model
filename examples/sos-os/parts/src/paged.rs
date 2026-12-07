//! Where each name of the map lies in the pages: its page, and its place in the page.
//! `spaces.md`, "Pages": every name begins on a word, an instance of a part is one page with
//! both its slots at the same places in each of the five, and a round number and a stage's
//! period are each one word at the start of a page of their own.
//!
//! [`Name::in_page`] is the one function from a name to where it lies. A name's length is
//! its length in the map, [`Name::place`], but for a real thing and a member's reference of
//! one, which is the thing's whole run of pages: the simulator's packed run and the pages
//! hold the same bytes for every other name, laid out apart. Every count and length here is
//! from `types` and the tables, and a scope whose part's two slots do not fit one page does
//! not build.

use crate::map::Name;
use crate::page::{Page, Stored, PAGE_LEN};
use crate::real::Real;
use crate::tables::{Row, PART_TABLE};
use sos_rules::view::PartRow;
use sos_types::{SlotId, ANSWER_LEN, LABEL_LEN, ROUND_LEN, SLOTS, TICK_LEN, VOTE_LEN};

/// How many bytes a word of the machine has. Every name begins on one.
pub const WORD_LEN: usize = 8;

// "A round number is at the start of its page and is one word, written in one store. A
// stage's period is the same." A round or a period of another length does not build.
const _: () = assert!(ROUND_LEN == WORD_LEN, "a round number is not one word");
const _: () = assert!(TICK_LEN == WORD_LEN, "a stage's period is not one word");

/// `length` bytes taken up to a whole number of words: the room a thing takes in its page
/// when the next begins on a word.
pub(crate) const fn in_words(length: usize) -> usize {
    length.div_ceil(WORD_LEN).saturating_mul(WORD_LEN)
}

/// The room one slot of a part of `size` bytes takes in an instance's page: its label, then
/// its bytes, each from a word. A program's value's slot takes the same room in its page.
pub(crate) const fn slot_room(size: usize) -> usize {
    in_words(LABEL_LEN).saturating_add(in_words(size))
}

// "A part's two slots must fit one page. A thing too large for that is more than one part."
// A scope with such a part does not build.
const _: () = {
    let mut rows: &[PartRow] = &PART_TABLE;
    while let [row, tail @ ..] = rows {
        assert!(
            SLOTS.saturating_mul(slot_room(row.size())) <= PAGE_LEN,
            "a part's two slots do not fit one page"
        );
        rows = tail;
    }
};

// An observer's two answers for one hart share a page, the second after the first, and an
// instance's page holds the labels and bytes of its two slots. A round number, a vote and
// a stage's period and bytes are each alone at the start of their page. Lengths that do
// not fit do not build.
const _: () = assert!(
    in_words(ANSWER_LEN) + ANSWER_LEN <= PAGE_LEN,
    "two answers do not fit one page"
);
const _: () = assert!(VOTE_LEN <= PAGE_LEN, "a vote does not fit one page");

/// Where a name lies: its page, and its first byte's offset and its length in the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InPage {
    page: Page,
    offset: usize,
    length: usize,
}

impl InPage {
    /// The thing of `length` bytes at `offset` of `page`: for a program's names, which
    /// `program::paged` places, every one by the same rules as the kernel's scope's.
    pub(crate) const fn at(page: Page, offset: usize, length: usize) -> InPage {
        InPage {
            page,
            offset,
            length,
        }
    }

    /// A real thing's run, or a reference of one, from its first page `first`: as long as
    /// `real`'s run.
    fn run(first: Page, real: Real) -> InPage {
        InPage {
            page: first,
            offset: 0,
            length: real.length(),
        }
    }

    /// The page it lies in.
    pub const fn page(self) -> Page {
        self.page
    }

    /// The offset of its first byte from the start of its page.
    pub const fn offset(self) -> usize {
        self.offset
    }

    /// How many bytes it has: its length in the map, or for a real thing and a member's
    /// reference of one, the thing's whole run.
    pub const fn length(self) -> usize {
        self.length
    }

    /// The offset just past its last byte: at most [`PAGE_LEN`] for every name but a real
    /// thing's and a reference of one, whose run goes on through the pages after its first.
    pub const fn end(self) -> usize {
        self.offset.saturating_add(self.length)
    }
}

impl Name {
    /// Where this name lies in the pages: the page of the thing it names, and its place in
    /// that page.
    pub fn in_page(self) -> InPage {
        let (stored, offset) = match self {
            Name::Label {
                row,
                instance,
                slot,
            } => (Stored::Instance { row, instance }, slot_at(row, slot)),
            Name::Bytes {
                row,
                instance,
                slot,
            } => (
                Stored::Instance { row, instance },
                slot_at(row, slot).saturating_add(in_words(LABEL_LEN)),
            ),
            Name::Round(hart) => (Stored::Round(hart), 0),
            Name::First { by, copy } => (Stored::Answers { by, copy }, 0),
            Name::Second { by, copy } => (Stored::Answers { by, copy }, in_words(ANSWER_LEN)),
            Name::Vote { by, copy } => (Stored::Vote { by, copy }, 0),
            Name::Reference { member, of } => {
                let real = Real::of(of);
                return InPage::run(Page::of_reference(member, real), real);
            }
            Name::Fixed(fixed) => {
                let real = Real::of(fixed);
                return InPage::run(Page::of_real(real), real);
            }
            Name::StagePeriod(doing) => (Stored::StagePeriod(doing), 0),
            Name::Stage(doing) => (Stored::Stage(doing), 0),
            Name::Input(copy) => (Stored::Input(copy), 0),
        };

        InPage {
            page: Page::of_stored(stored),
            offset,
            length: self.place().length(),
        }
    }
}

/// Where slot `slot` of an instance of `row`'s part begins in the instance's page: the
/// slots one after another, each its label and then its bytes. The instance is not an
/// argument, so both slots lie at the same places in each of the five. It never saturates:
/// the build holds both slots of every part inside one page, above.
fn slot_at(row: Row, slot: SlotId) -> usize {
    slot.index()
        .saturating_mul(slot_room(row.part_row().size()))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::domain::Domain;
    use crate::leave::Leave;
    use crate::map::Writer;
    use crate::page::Holds;
    use crate::real::Real;
    use crate::tables::Doing;
    use sos_types::{Hart, Instance, Phase, Seat, Third};

    /// Every writer there is.
    fn writers() -> impl Iterator<Item = Writer> {
        Hart::ALL
            .map(Writer::Kernel)
            .into_iter()
            .chain(Seat::ALL.map(Writer::Observer))
            .chain(Doing::all().map(Writer::Step))
    }

    /// The names that lie in `page`.
    fn names_in(page: Page) -> impl Iterator<Item = Name> {
        Name::all().filter(move |name| name.in_page().page() == page)
    }

    /// Where `name` lies in the order of the pages, in bytes from the first page's start:
    /// its first byte and just past its last.
    fn span(name: Name) -> (usize, usize) {
        let at = name.in_page();
        let start = at.page().number() * PAGE_LEN + at.offset();
        (start, start + at.length())
    }

    /// The pages of `real`'s run, or of a reference of it, from `name`'s first page: as many
    /// as the real thing has.
    fn run_of(name: Name, real: Real) -> impl Iterator<Item = Page> {
        let first = name.in_page().page().number();
        (first..first + real.pages()).map(|number| Page::at(number).unwrap())
    }

    #[test]
    fn every_name_but_a_real_one_lies_whole_inside_its_page_and_every_name_begins_on_a_word() {
        for name in Name::all() {
            let at = name.in_page();
            assert_eq!(at.end(), at.offset() + at.length(), "{name:?}");
            assert_eq!(at.offset() % WORD_LEN, 0, "{name:?} is not on a word");
            if name.real().is_none() {
                assert_eq!(at.length(), name.place().length(), "{name:?}");
                assert!(at.end() <= PAGE_LEN, "{name:?} is past its page");
            }
        }
    }

    #[test]
    fn no_two_names_overlap() {
        for name in Name::all() {
            let (a_start, a_end) = span(name);
            for other in Name::all().filter(|other| *other != name) {
                let (b_start, b_end) = span(other);
                let apart = a_end <= b_start || b_end <= a_start;
                assert!(apart, "{name:?} and {other:?} overlap");
            }
        }
    }

    #[test]
    fn a_real_thing_lies_whole_on_its_own_code_or_page_table_pages_from_the_first() {
        for real in Real::all() {
            let name = Name::Fixed(real.fixed());
            let at = name.in_page();
            assert_eq!((at.offset(), at.length()), (0, real.length()), "{real:?}");
            for (nth, page) in run_of(name, real).enumerate() {
                assert_eq!(page.holds(), real.holds(nth), "{real:?} page {nth}");
                let others = Name::all().filter(|other| *other != name);
                let lying = others.filter(|other| span(*other).0 / PAGE_LEN == page.number());
                assert_eq!(lying.count(), 0, "another name lies in {page:?}");
            }
        }
    }

    #[test]
    fn a_member_s_reference_of_a_real_thing_is_as_long_as_the_thing_on_pages_of_its_own() {
        for real in Real::all() {
            for member in Third::ALL {
                let name = Name::Reference {
                    member,
                    of: real.fixed(),
                };
                let at = name.in_page();
                let thing = Name::Fixed(real.fixed()).in_page();
                assert_eq!(at.length(), thing.length(), "{name:?}");
                assert_eq!((at.offset(), at.length()), (0, real.length()), "{name:?}");
                for page in run_of(name, real) {
                    for domain in Domain::all() {
                        let want = match domain {
                            Domain::Observer(Seat::Member(me)) if me == member => Leave::ReadWrite,
                            Domain::Observer(Seat::Member(_)) | Domain::HartKernel(_) => {
                                Leave::Read
                            }
                            Domain::Observer(Seat::Coordinator)
                            | Domain::Step(_)
                            | Domain::Program(_) => Leave::None,
                        };
                        assert_eq!(domain.leave(page), want, "{name:?} {page:?} {domain:?}");
                        assert_eq!(domain.own(page), None, "{name:?} {page:?}");
                    }
                    assert!(
                        !matches!(
                            page.holds(),
                            Holds::Code { .. } | Holds::PageTable { .. } | Holds::Stack { .. }
                        ),
                        "{name:?} {page:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn each_name_but_a_real_one_lies_in_the_page_of_the_thing_it_names() {
        for name in Name::all() {
            let stored = match name {
                Name::Label { row, instance, .. } | Name::Bytes { row, instance, .. } => {
                    Stored::Instance { row, instance }
                }
                Name::Round(hart) => Stored::Round(hart),
                Name::First { by, copy } | Name::Second { by, copy } => {
                    Stored::Answers { by, copy }
                }
                Name::Vote { by, copy } => Stored::Vote { by, copy },
                Name::Reference { .. } | Name::Fixed(_) => continue,
                Name::StagePeriod(doing) => Stored::StagePeriod(doing),
                Name::Stage(doing) => Stored::Stage(doing),
                Name::Input(copy) => Stored::Input(copy),
            };
            let page = name.in_page().page();
            assert_eq!(page.holds(), Holds::Stored(stored), "{name:?}");
            assert_eq!(Page::of(Holds::Stored(stored)), Some(page), "{name:?}");
        }
    }

    /// Every page of a stored thing and the first of every real run holds a name of the
    /// kernel's scope's map, and every such page of the program's one of the program's map:
    /// no page holds names of both.
    #[test]
    fn every_page_of_a_stored_thing_and_the_first_of_every_real_run_holds_a_name() {
        let program_s =
            |page: Page| crate::program::Name::all().any(|name| name.in_page().page() == page);
        for page in Page::all() {
            // Every hart's kernel's code and page table are named, as every user domain's
            // are (`harts.md`, step 8 of "How it is built, in order"), and each of the
            // program's pieces' by the program's map.
            let program = matches!(
                page.holds(),
                Holds::Code {
                    domain: Domain::Program(_),
                    ..
                } | Holds::PageTable {
                    domain: Domain::Program(_),
                    ..
                }
            );
            let first = matches!(
                page.holds(),
                Holds::Stored(_)
                    | Holds::Code { nth: 0, .. }
                    | Holds::PageTable { nth: 0, .. }
                    | Holds::Reference { nth: 0, .. }
            );
            let stored = first && !program;
            assert_eq!(names_in(page).next().is_some(), stored, "{page:?}");
            let of_the_program = (first && program)
                || matches!(
                    page.holds(),
                    Holds::Program(_) | Holds::ProgramReference { nth: 0, .. }
                );
            assert_eq!(program_s(page), of_the_program, "{page:?}");
        }
    }

    #[test]
    fn every_name_in_a_page_has_the_same_writer_in_every_phase_but_a_stage_s_bytes() {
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
        for doing in Doing::all() {
            let stage = Name::Stage(doing);
            let page = stage.in_page().page();
            assert!(names_in(page).eq([stage]), "{doing:?}");
            let two = writers().filter(|by| stage.written_by(Phase::Work, *by));
            assert_eq!(two.count(), 2, "{doing:?}");
        }
    }

    #[test]
    fn a_page_of_an_instance_holds_names_of_that_instance_only() {
        for page in Page::all() {
            let Holds::Stored(Stored::Instance { row, instance }) = page.holds() else {
                continue;
            };
            for name in names_in(page) {
                let of = match name {
                    Name::Label { row, instance, .. } | Name::Bytes { row, instance, .. } => {
                        Some((row, instance))
                    }
                    _ => None,
                };
                assert_eq!(of, Some((row, instance)), "{page:?} {name:?}");
            }
            let of_its_slots = SlotId::ALL.into_iter().flat_map(|slot| {
                [
                    Name::Label {
                        row,
                        instance,
                        slot,
                    },
                    Name::Bytes {
                        row,
                        instance,
                        slot,
                    },
                ]
            });
            assert_eq!(names_in(page).count(), of_its_slots.count(), "{page:?}");
        }
    }

    #[test]
    fn both_slots_lie_at_the_same_places_in_all_five_instances() {
        for row in Row::all() {
            for slot in SlotId::ALL {
                let places = |instance| {
                    let label = Name::Label {
                        row,
                        instance,
                        slot,
                    };
                    let bytes = Name::Bytes {
                        row,
                        instance,
                        slot,
                    };
                    (label.in_page().offset(), bytes.in_page().offset())
                };
                let first = places(Instance::ALL[0]);
                for instance in Instance::ALL {
                    assert_eq!(places(instance), first, "{row:?} {slot:?} {instance:?}");
                }
            }
        }
    }

    #[test]
    fn a_round_number_and_a_stage_s_period_are_one_word_alone_at_the_start_of_a_page() {
        let alone = Hart::ALL
            .map(Name::Round)
            .into_iter()
            .chain(Doing::all().map(Name::StagePeriod));
        for name in alone {
            let at = name.in_page();
            assert_eq!((at.offset(), at.length()), (0, WORD_LEN), "{name:?}");
            assert!(names_in(at.page()).eq([name]), "{name:?}");
        }
    }

    #[test]
    fn an_observer_s_two_answers_for_one_hart_share_a_page_the_first_at_its_start() {
        for by in Seat::ALL {
            for copy in Hart::ALL {
                let first = Name::First { by, copy };
                let second = Name::Second { by, copy };
                let page = first.in_page().page();
                assert_eq!(first.in_page().offset(), 0);
                assert_eq!(second.in_page().page(), page);
                assert!(names_in(page).eq([first, second]), "{by:?} {copy:?}");
            }
        }
    }

    /// Every name's offset in its page, written out, as `types` holds its layouts with
    /// literal bytes: an assembly store or a linker script that writes a place a second
    /// time is held to these. The slots' offsets are those of the kernel's part, the one
    /// part, whose label takes three words and whose bytes eight; a part of another size adds
    /// its own here.
    #[test]
    fn each_name_lies_at_the_offset_written_out_here() {
        assert_eq!(
            Row::all().count(),
            1,
            "the offsets below are the kernel's part's"
        );
        for name in Name::all() {
            let offset = match name {
                Name::Round(_)
                | Name::StagePeriod(_)
                | Name::First { .. }
                | Name::Vote { .. }
                | Name::Fixed(_)
                | Name::Reference { .. }
                | Name::Stage(_)
                | Name::Input(_)
                | Name::Label {
                    slot: SlotId::Zero, ..
                } => 0,

                Name::Second { .. }
                | Name::Bytes {
                    slot: SlotId::Zero, ..
                } => 24,
                Name::Label {
                    slot: SlotId::One, ..
                } => 96,
                Name::Bytes {
                    slot: SlotId::One, ..
                } => 120,
            };
            assert_eq!(name.in_page().offset(), offset, "{name:?}");
        }
    }

    #[test]
    fn a_vote_a_stage_a_real_thing_and_a_reference_are_each_alone_at_the_start_of_a_page() {
        for name in Name::all() {
            if matches!(
                name,
                Name::Vote { .. } | Name::Fixed(_) | Name::Reference { .. } | Name::Stage(_)
            ) {
                let at = name.in_page();
                assert_eq!(at.offset(), 0, "{name:?}");
                assert!(names_in(at.page()).eq([name]), "{name:?}");
            }
        }
    }
}
