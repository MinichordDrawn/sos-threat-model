//! The kernel's acts that are not pieces, held to the row of the hart's kernel that makes
//! them: `harts.md`, "What each kernel can touch". `records/briefs/54-handback.md` held every
//! kernel piece to its hart's row and left these: the two comparisons before an entry, which
//! read a user domain's code, its page table and their references, and then its first
//! table; and H0's send, which reads H0's own copies of the votes and the answers, its round
//! number and the sides' slots for it (`edge.md`, "The send"). Each hart's kernel now makes
//! them itself, under its own table, so each must lie in its row.
//!
//! The pages here note every place asked of them, to read or to write, and hand everything on
//! to the memory below. For each hart, for every user domain that hart enters, the two
//! comparisons are made over them as the kernel makes them, `agreed::compared` and then
//! `first_table::compared`; and the send, `run::sent`, on H0, the hart that sends.
//! Every page of every place noted must be one that hart's kernel's row gives leave to read,
//! by `parts`' `Domain::leave`, and none is asked to be written.
//!
//! The hold is itself held. What it holds is taken from what was noted, so a place asked
//! and never held is left behind, and nothing may be; and the pages it held are counted
//! apart, from each place's length. It refuses a read made up to lie outside a row, and
//! any write. The send's hold refuses a read that another hart's row gives and the row of
//! the hart that sends does not.

extern crate alloc;

use crate::agreed::{self, Agreement};
use crate::begin::{at_edge, Edge, Out};
use crate::first_table::{self, Compared, Enters, Expected};
use crate::mode::User;
use crate::routine::Own;
use crate::run;
use alloc::vec::Vec;
use core::cell::RefCell;
use sos_clock::{start_of, Reading, Slice, THIS_BUILD};
use sos_pages::apart::Apart;
use sos_pages::fake::Fake;
use sos_pages::pages::{Key, Lying, Pages};
use sos_pages::place::Place;
use sos_pages::store::Memory;
use sos_parts::domain::Domain;
use sos_parts::map::Name;
use sos_parts::page::{Page, ProgramStored, PAGE_LEN};
use sos_period::{Period, SliceFor, OUT};
use sos_types::{First, Hart, Round, Seat, Tick, Verdict};

/// What was asked of the pages: a place to read, or a place to write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asked {
    Read(Place),
    Write(Place),
}

/// Pages that note every place asked of them and hand everything on to `pages`.
struct Noting<'f> {
    pages: &'f mut Fake,
    asked: RefCell<Vec<Asked>>,
}

impl<'f> Noting<'f> {
    fn over(pages: &'f mut Fake) -> Noting<'f> {
        Noting {
            pages,
            asked: RefCell::new(Vec::new()),
        }
    }

    /// Everything asked so far, and nothing kept.
    fn taken(&self) -> Vec<Asked> {
        self.asked.take()
    }
}

impl Pages for Noting<'_> {
    fn read(&self, place: Place) -> Option<Lying<'_>> {
        self.asked.borrow_mut().push(Asked::Read(place));
        self.pages.read(place)
    }

    fn place(&mut self, place: Place, key: Key) -> Option<Lying<'_>> {
        self.asked.borrow_mut().push(Asked::Write(place));
        self.pages.place(place, key)
    }

    fn pair(&mut self, apart: Apart, key: Key) -> Option<(Lying<'_>, Lying<'_>)> {
        self.asked.borrow_mut().push(Asked::Read(apart.from()));
        self.asked.borrow_mut().push(Asked::Write(apart.to()));
        self.pages.pair(apart, key)
    }
}

/// Every page `place` lies on: one, or a run of them for a real thing and a reference.
fn pages_of(place: Place) -> impl Iterator<Item = Page> {
    let first = place.page();
    let count = place.length().div_ceil(PAGE_LEN).max(1);
    Page::in_block(first.block(), first.number()..first.number() + count)
}

/// Memory as boot fills it.
fn booted() -> Fake {
    crate::boot::booted(Fake::filled(0))
}

/// What a hart's kernel asked of the pages that its row does not give it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outside {
    /// A place asked to be written: these acts write nothing.
    Written(Place),
    /// A page read that the row does not give to read.
    Read(Page),
}

/// Holds `asked`, taken from what was noted, to `hart`'s kernel's row: every page of every
/// place read is one it may read, and nothing is asked to be written. Gives back how many
/// pages were held, or the first thing outside the row.
fn held(asked: Vec<Asked>, hart: Hart) -> Result<usize, Outside> {
    let kernel = Domain::HartKernel(hart);
    let mut pages = 0;
    for asked in asked {
        let place = match asked {
            Asked::Read(place) => place,
            Asked::Write(place) => return Err(Outside::Written(place)),
        };
        for page in pages_of(place) {
            if !kernel.leave(page).reads() {
                return Err(Outside::Read(page));
            }
            pages += 1;
        }
    }
    Ok(pages)
}

/// How many pages the places of `asked` lie on, from each place's length and apart from
/// the hold: what the hold must have held.
fn pages_asked(asked: &[Asked]) -> usize {
    asked
        .iter()
        .map(|asked| match asked {
            Asked::Read(place) | Asked::Write(place) => place.length().div_ceil(PAGE_LEN).max(1),
        })
        .sum()
}

/// The hold of what the send asked: to the row of the hart that sends.
fn send_held(asked: Vec<Asked>) -> Result<usize, Outside> {
    held(asked, OUT)
}

/// Every user domain `hart` enters: its observer, and the steps it does.
fn entered_by(hart: Hart) -> impl Iterator<Item = User> {
    User::all().filter(move |user| user.domain().entered_by() == Some(hart))
}

#[test]
fn every_place_the_two_comparisons_before_an_entry_read_is_held_to_the_entering_hart_s_row() {
    let mut memory = booted();
    let mut entered = [0; 4];
    for (hart, count) in Hart::ALL.into_iter().zip(entered.iter_mut()) {
        let own = Own::of(hart).unwrap();
        for user in entered_by(hart) {
            let enters = Enters::of(&own, user).unwrap();
            let mut noting = Noting::over(&mut memory);
            let agreement = agreed::compared(&Memory::without_device(&mut noting), &enters);
            assert!(
                matches!(agreement, Agreement::Agreed(_)),
                "{user:?} was not agreed on booted memory: {agreement:?}"
            );
            let Agreement::Agreed(agreed) = agreement else {
                continue;
            };
            // The domain's code, its page table and three references of each, each a run of
            // pages: every page of each run held.
            let references = noting.taken();
            assert!(!references.is_empty(), "{user:?}");
            assert_eq!(
                held(references.clone(), hart),
                Ok(pages_asked(&references)),
                "{user:?}: the references"
            );
            let expected = Expected::of(agreed);
            let compared = first_table::compared(&noting, &expected);
            assert!(matches!(compared, Compared::Same(_) | Compared::Differs));
            // One place, on one page.
            assert_eq!(
                held(noting.taken(), hart),
                Ok(1),
                "{user:?}: the first table"
            );
            // Whatever was asked and not held is still noted.
            assert_eq!(noting.taken(), Vec::new(), "{user:?}: asked and not held");
            *count += 1;
        }
    }
    // H0 enters the coordinator, side A's step and the program's coordinator, H2 member 1,
    // side B's step, the program's step and its member 1, H1 and H3 their members and the
    // program's.
    assert_eq!(entered, [3, 2, 4, 2]);
}

/// The send's leave, as the edge at the start of period 1's out slice makes it on H0.
fn out_of_period_1() -> Out {
    let slice = Slice::every()
        .find(|slice| slice.is() == SliceFor::Out)
        .unwrap();
    let reading = start_of(Tick::new(1)) + THIS_BUILD.start(slice);
    match at_edge(OUT, Reading::from_counter(reading)) {
        Edge::Send { out, .. } => out,
        other => unreachable!("{other:?}"),
    }
}

#[test]
fn the_send_reads_only_what_the_hart_that_sends_may() {
    // Memory as boot fills it, with H0's own copies of the four first answers clear for
    // round 0 in period 1, as that period's first look writes them: so H0 has a permit.
    let mut memory = booted();
    let now = Period::new(Tick::new(1)).unwrap();
    let clear = First::new(now.tick(), Verdict::Clear { round: Round::ZERO }).encode();
    for by in Seat::ALL {
        memory.edit(Name::First { by, copy: OUT }, |held| {
            held.copy_from_slice(&clear);
        });
    }
    let mut noting = Noting::over(&mut memory);
    let out = out_of_period_1();
    assert_eq!(out.now(), now);
    let sent = run::sent(&Memory::without_device(&mut noting), out).unwrap();
    assert!(sent.rows().is_some_and(|rows| rows.value().is_some()));
    // H0's own copies of the four votes, the four second answers and the four first
    // answers; its round number; and, with the permit period 1 gives it, side A's and side
    // B's slot for the round, label and bytes: seventeen places, each of one page.
    let asked = noting.taken();
    assert_eq!(asked.len(), 17);
    assert_eq!(send_held(asked.clone()), Ok(pages_asked(&asked)));
    assert_eq!(noting.taken(), Vec::new(), "asked and not held");
}

/// `records/briefs/141`, decided 4: with Bonk shown and H0's permit for it, the send reads
/// the program's round number H0 holds, H0's own copies of the program's ring's first
/// answers and of the OS members' answers about it, and the slot for that round, its
/// label, its rows that changed and its bytes, in the value's page: every page of it within
/// H0's row, which gives the value's page to read, and nothing written.
#[test]
fn with_bonk_shown_the_send_reads_its_slot_and_only_what_the_hart_that_sends_may() {
    let mut memory = crate::send::tests::bonk_shown(true);
    let mut noting = Noting::over(&mut memory);
    let sent = run::sent(&Memory::without_device(&mut noting), out_of_period_1()).unwrap();
    let rows = sent.rows().unwrap();
    assert!(rows.program_rows().is_some());
    let asked = noting.taken();
    let value = Page::of_program_stored(ProgramStored::Value);
    let in_value = asked
        .iter()
        .filter(|asked| matches!(asked, Asked::Read(place) if place.page() == value))
        .count();
    // The label, read once by the one test of it and once more with the bytes, the rows
    // that changed, and the bytes: each a place of the value's page.
    assert!(in_value >= 3, "{asked:?}");
    assert_eq!(send_held(asked.clone()), Ok(pages_asked(&asked)));
    assert_eq!(noting.taken(), Vec::new(), "asked and not held");
}

/// A read of `hart`'s own copy of the coordinator's first answer, made up: a place that
/// hart's row gives to read, and no other hart's.
fn own_answer(hart: Hart) -> Asked {
    Asked::Read(Place::of(Name::First {
        by: Seat::Coordinator,
        copy: hart,
    }))
}

/// The one page of `hart`'s own copy of the coordinator's first answer.
fn own_answer_s_page(hart: Hart) -> Page {
    Place::of(Name::First {
        by: Seat::Coordinator,
        copy: hart,
    })
    .page()
}

#[test]
fn the_send_is_held_to_the_row_of_the_hart_that_sends_and_to_no_other_hart_s() {
    assert_eq!(send_held(Vec::from([own_answer(OUT)])), Ok(1));
    for hart in Hart::ALL.into_iter().filter(|hart| *hart != OUT) {
        assert_eq!(
            send_held(Vec::from([own_answer(hart)])),
            Err(Outside::Read(own_answer_s_page(hart))),
            "{hart:?}"
        );
    }
}

#[test]
fn a_page_read_outside_the_hart_s_row_is_refused() {
    for hart in Hart::ALL {
        assert_eq!(held(Vec::from([own_answer(hart)]), hart), Ok(1), "{hart:?}");
        for other in Hart::ALL.into_iter().filter(|other| *other != hart) {
            assert_eq!(
                held(Vec::from([own_answer(other)]), hart),
                Err(Outside::Read(own_answer_s_page(other))),
                "{hart:?} {other:?}"
            );
        }
    }
}

#[test]
fn a_place_asked_to_be_written_is_refused_though_the_row_gives_it_to_write() {
    for hart in Hart::ALL {
        let own_round = Place::of(Name::Round(hart));
        assert_eq!(
            held(Vec::from([Asked::Write(own_round)]), hart),
            Err(Outside::Written(own_round)),
            "{hart:?}"
        );
    }
}
