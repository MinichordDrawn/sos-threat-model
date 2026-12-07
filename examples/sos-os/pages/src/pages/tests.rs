//! The tests of the ways a place is read, compared and written, and of the one way to copy
//! one place to another.

extern crate alloc;

use super::*;
use crate::apart::Apart;
use crate::fake::{Fake, Short};
use crate::logged::Logged;
use alloc::vec;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU64, Ordering};
use sos_parts::domain::Domain;
use sos_parts::map::Name;
use sos_parts::page::PAGE_LEN;
use sos_parts::real::Real;
use sos_types::Third;

#[test]
fn each_name_put_reads_back_at_its_place_and_no_two_share_a_byte() {
    let mut pages = Fake::filled(0xEE);
    for (i, name) in Name::all().enumerate() {
        let place = Place::of(name);
        let bytes = vec![u8::try_from(i % 250 + 1).unwrap(); place.length()];
        assert_eq!(put(&mut pages, place, &bytes), Ok(()), "{name:?}");
    }
    for (i, name) in Name::all().enumerate() {
        let want = u8::try_from(i % 250 + 1).unwrap();
        assert!(pages.name(name).iter().all(|b| *b == want), "{name:?}");
        assert_eq!(pages.name(name).len(), Place::of(name).length());
    }
}

#[test]
fn a_whole_page_of_the_kernel_s_table_is_put_and_compared_where_it_lies() {
    let mut pages = Fake::filled(0);
    let place = Place::of_table(Domain::HartKernel(sos_types::Hart::H0), 3).unwrap();
    let bytes: [u8; PAGE_LEN] = core::array::from_fn(|i| u8::try_from(i % 256).unwrap());
    assert_eq!(put(&mut pages, place, &bytes), Ok(()));
    assert_eq!(equal_to(&pages, place, &bytes), Ok(true));
    let mut other = bytes;
    other[PAGE_LEN - 1] ^= 1;
    assert_eq!(equal_to(&pages, place, &other), Ok(false));
    assert_eq!(
        equal_to(&pages, place, &bytes[1..]),
        Err(Unread::Refused(place, Refused::NotItsLength))
    );
}

#[test]
fn bytes_not_of_the_place_s_length_are_refused_and_nothing_is_written() {
    let mut pages = Fake::filled(0xEE);
    let before = pages.clone();
    for name in Name::all() {
        let place = Place::of(name);
        for wrong in [0, place.length() - 1, place.length() + 1] {
            assert_eq!(
                put(&mut pages, place, &vec![7; wrong]),
                Err(Unput::Refused(place, Refused::NotItsLength)),
                "{name:?}"
            );
        }
    }
    assert_eq!(pages, before);
}

#[test]
fn a_place_past_the_memory_is_refused_by_the_routines_and_nothing_is_written_or_read() {
    let mut pages = Short::of(9, 0xEE);
    let before = pages.all();
    let place = Place::of_table(Domain::user(0).unwrap(), 0).unwrap();
    assert_eq!(
        put(&mut pages, place, &[7; PAGE_LEN]),
        Err(Unput::Refused(place, Refused::Outside))
    );
    assert_eq!(
        equal_to(&pages, place, &[0xEE; PAGE_LEN]),
        Err(Unread::Refused(place, Refused::Outside))
    );
    let answer = Place::of(Name::Vote {
        by: sos_types::Hart::H3,
        copy: sos_types::Hart::H3,
    });
    let mut into = [0; sos_types::VOTE_LEN];
    assert_eq!(
        twice(&pages, answer, &mut into),
        Err(Unread::Refused(answer, Refused::Outside))
    );
    assert_eq!(pages.all(), before);
}

#[test]
fn a_word_is_read_once_a_small_thing_twice_and_neither_at_another_length_or_kind() {
    let mut pages = Fake::filled(0);
    for (i, name) in Name::all().enumerate() {
        let place = Place::of(name);
        let bytes = vec![u8::try_from(i % 250 + 1).unwrap(); place.length()];
        put(&mut pages, place, &bytes).unwrap();
    }
    let round = Place::of(Name::Round(sos_types::Hart::H1));
    assert_eq!(
        word(&pages, round).unwrap()[..],
        pages.name(Name::Round(sos_types::Hart::H1))
    );
    let vote = Name::Vote {
        by: sos_types::Hart::H1,
        copy: sos_types::Hart::H2,
    };
    let mut into = [0; sos_types::VOTE_LEN];
    assert_eq!(twice(&pages, Place::of(vote), &mut into), Ok(Seen::There));
    assert_eq!(into[..], pages.name(vote));
    assert_eq!(
        word(&pages, Place::of(vote)),
        Err(Unread::Refused(Place::of(vote), Refused::NotItsLength))
    );
    let mut short = [0; sos_types::VOTE_LEN - 1];
    assert_eq!(
        twice(&pages, Place::of(vote), &mut short),
        Err(Unread::Refused(Place::of(vote), Refused::NotItsLength))
    );
    let mut word_long = [0; 8];
    assert_eq!(
        twice(&pages, round, &mut word_long),
        Err(Unread::Refused(round, Refused::OneWord))
    );
    let (_, thing, _) = real_places().next().unwrap();
    let mut room = vec![0; thing.length()];
    assert_eq!(
        twice(&pages, thing, &mut room),
        Err(Unread::Refused(thing, Refused::NotItsKind))
    );
}

#[test]
fn a_comparison_of_a_small_place_is_refused_by_its_kind_and_nothing_is_loaded() {
    let logged = Logged::of(&Fake::filled(0));
    let (_, thing, references) = real_places().next().unwrap();
    let mut refused = 0;
    for name in Name::all().filter(|name| name.real().is_none()) {
        let small = Place::of(name);
        let kind = |place| Err(Unread::Refused(place, Refused::NotItsKind));
        let other = Place::of(Name::Round(sos_types::Hart::H0));
        assert_eq!(equal(&logged, small, other), kind(small), "{name:?}");
        assert_eq!(equal(&logged, thing, small), kind(small), "{name:?}");
        assert_eq!(equal(&logged, small, thing), kind(small), "{name:?}");
        let bytes = vec![0; small.length()];
        assert_eq!(equal_to(&logged, small, &bytes), kind(small), "{name:?}");
        assert_eq!(starts_with(&logged, small, &[]), kind(small), "{name:?}");
        refused += 1;
    }
    assert!(refused > 0);
    for stretch in crate::place::Stretch::ALL {
        assert_eq!(logged.double(stretch).asked(), vec![]);
    }
    // Two large things are compared.
    assert_eq!(equal(&logged, thing, references[0]), Ok(true));
}

#[test]
fn a_large_thing_begins_with_its_first_bytes() {
    let mut pages = Fake::filled(0);
    let (_, thing, _) = real_places().next().unwrap();
    let mut bytes = vec![0; thing.length()];
    bytes[0] = 0x17;
    put(&mut pages, thing, &bytes).unwrap();
    assert_eq!(starts_with(&pages, thing, &[0x17, 0]), Ok(true));
    assert_eq!(starts_with(&pages, thing, &[0, 0]), Ok(false));
}

/// Every real thing's place and the place of each member's reference of it.
fn real_places() -> impl Iterator<Item = (Real, Place, [Place; 3])> {
    Real::all().map(|real| {
        let reference = |member| {
            Place::of(Name::Reference {
                member,
                of: real.fixed(),
            })
        };
        (
            real,
            Place::of(Name::Fixed(real.fixed())),
            Third::ALL.map(reference),
        )
    })
}

#[test]
fn a_copy_writes_the_whole_place_from_its_source_where_it_lies_and_nothing_else() {
    let mut pages = Fake::filled(0);
    for (k, (_, thing, _)) in real_places().enumerate() {
        let bytes = vec![u8::try_from(k + 1).unwrap(); thing.length()];
        put(&mut pages, thing, &bytes).unwrap();
    }
    let before = pages.clone();
    for (real, thing, references) in real_places() {
        for reference in references {
            assert_eq!(copy(&mut pages, thing, reference), Ok(()), "{real:?}");
            assert_eq!(equal(&pages, reference, thing), Ok(true), "{real:?}");
        }
    }
    // Nothing but the references changed: put each back as it was, and the pages are as
    // they were.
    let mut undone = pages.clone();
    for (real, _, _) in real_places() {
        for member in Third::ALL {
            let name = Name::Reference {
                member,
                of: real.fixed(),
            };
            put(&mut undone, Place::of(name), &before.name(name)).unwrap();
        }
    }
    assert_eq!(undone, before);
    assert_ne!(pages, before);
}

/// Every place that is copied is large on the machine: a piece of code, a page table, or a
/// reference of one. A small place of one word is refused by its kind, from or to, and
/// nothing is written.
#[test]
fn a_copy_of_a_small_place_of_one_word_is_refused_by_its_kind_and_writes_nothing() {
    let mut pages = Fake::filled(0);
    let one = Place::of(Name::Round(sos_types::Hart::H0));
    let other = Place::of(Name::Round(sos_types::Hart::H1));
    put(&mut pages, one, &[5; 8]).unwrap();
    let before = pages.clone();
    assert_eq!(
        copy(&mut pages, one, other),
        Err(Unput::Refused(other, Refused::NotItsKind))
    );
    assert_eq!(pages, before);
}

#[test]
fn a_copy_between_places_that_meet_or_of_two_lengths_or_of_a_small_thing_is_refused() {
    let mut pages = Fake::filled(0);
    let (_, thing, references) = real_places().next().unwrap();
    put(&mut pages, thing, &vec![9; thing.length()]).unwrap();
    let before = pages.clone();
    assert_eq!(copy(&mut pages, thing, thing), Err(Unput::Meet(thing)));
    let round = Place::of(Name::Round(sos_types::Hart::H0));
    assert_eq!(
        copy(&mut pages, thing, round),
        Err(Unput::Refused(round, Refused::NotItsKind))
    );
    assert_eq!(
        copy(&mut pages, round, references[0]),
        Err(Unput::Refused(references[0], Refused::NotItsKind))
    );
    // Two kinds, each the length of the other's: a page of a page table and a real thing
    // of one page, were there one, are refused by their kinds before their lengths. A
    // table's page and a vote are refused by their kinds though their lengths differ too.
    let table = Place::of_table(Domain::HartKernel(sos_types::Hart::H0), 0).unwrap();
    let vote = Place::of(Name::Vote {
        by: sos_types::Hart::H1,
        copy: sos_types::Hart::H1,
    });
    assert_eq!(
        copy(&mut pages, table, vote),
        Err(Unput::Refused(vote, Refused::NotItsKind))
    );
    assert_eq!(
        copy(&mut pages, vote, table),
        Err(Unput::Refused(table, Refused::NotItsKind))
    );
    let vote = |copy| {
        Place::of(Name::Vote {
            by: sos_types::Hart::H0,
            copy,
        })
    };
    // Two small things of more than a word are refused by their kind, as every small thing.
    let (one, two) = (vote(sos_types::Hart::H0), vote(sos_types::Hart::H1));
    assert_eq!(
        copy(&mut pages, one, two),
        Err(Unput::Refused(two, Refused::NotItsKind))
    );
    assert_eq!(pages, before);
}

#[test]
fn a_copy_between_two_large_places_of_two_lengths_is_refused_either_way_and_nothing_is_written() {
    let mut pages = Fake::filled(0);
    for (k, (_, thing, _)) in real_places().enumerate() {
        put(
            &mut pages,
            thing,
            &vec![u8::try_from(k + 1).unwrap(); thing.length()],
        )
        .unwrap();
    }
    let before = pages.clone();
    let mut pairs = 0;
    for (one, thing, _) in real_places() {
        for (other, _, references) in
            real_places().filter(|(other, _, _)| other.length() != one.length())
        {
            let to = references[0];
            assert_eq!(
                copy(&mut pages, thing, to),
                Err(Unput::Refused(to, Refused::NotItsLength)),
                "{one:?} to {other:?}"
            );
            pairs += 1;
        }
    }
    // A page of a page table and a real thing longer than a page.
    let table = Place::of_table(Domain::HartKernel(sos_types::Hart::H0), 0).unwrap();
    let (_, thing, references) = real_places().next().unwrap();
    assert!(thing.length() > PAGE_LEN);
    assert_eq!(
        copy(&mut pages, thing, table),
        Err(Unput::Refused(table, Refused::NotItsLength))
    );
    assert_eq!(
        copy(&mut pages, table, references[0]),
        Err(Unput::Refused(references[0], Refused::NotItsLength))
    );
    assert!(pairs > 0);
    assert_eq!(pages, before);
}

/// Words for `stretch`, every byte zero.
fn words_for(stretch: Stretch) -> Vec<AtomicU64> {
    (0..stretch.length() / WORD)
        .map(|_| AtomicU64::new(0))
        .collect()
}

#[test]
fn each_stretch_is_made_from_itself_and_a_place_lies_in_the_one_made_for_its_own() {
    let words = Stretch::ALL.map(words_for);
    let mut asked = vec![];
    let stretches = Stretches::of(|stretch| {
        asked.push(stretch);
        let at = Stretch::ALL.iter().position(|s| *s == stretch).unwrap();
        Some(Shared::over(&words[at]))
    })
    .unwrap();
    assert_eq!(asked, Stretch::ALL);
    // A place of each stretch, written through where it lies: its bytes land in the words
    // made for its own stretch, at its span, and nowhere in another's. A hart's kernel's
    // page table is a place of block 0's stretch (`records/briefs/83`), a round number one
    // of block 1's, a hart's kernel's instructions one of its block's, and a user domain's
    // page table one of its hart's block's (`records/briefs/80`), H1's for member 0.
    let places = [
        Place::of_table(Domain::HartKernel(sos_types::Hart::H0), 0).unwrap(),
        Place::of(Name::Round(sos_types::Hart::H0)),
    ]
    .into_iter()
    .chain(
        sos_types::Hart::ALL
            .map(|hart| Place::of_hart_instructions(Domain::HartKernel(hart)).unwrap()),
    )
    .chain([Place::of_table(Domain::users().nth(1).unwrap(), 0).unwrap()])
    // A program's round number is a place of its block of stored things' stretch, and its
    // value one of its value's block's (`records/briefs/133`).
    .chain([
        Place::of_program(sos_parts::program::Name::Round(sos_types::Hart::H0)),
        Place::of_program(sos_parts::program::Name::Bytes(sos_types::SlotId::Zero)),
    ]);
    let mut seen = vec![];
    for place in places {
        let at = Stretch::ALL
            .iter()
            .position(|s| Some(*s) == place.stretch())
            .unwrap();
        seen.push(at);
        let lying = stretches.lying(place).unwrap();
        let bytes = vec![0x5A; place.length()];
        lying
            .pages
            .write(lying.at(), &bytes, place.thing())
            .unwrap();
        let (start, end) = place.span();
        let written = &words[at][start / WORD..end.div_ceil(WORD)];
        let five_a = u64::from_ne_bytes([0x5A; WORD]);
        assert!(written.iter().all(|w| w.load(Ordering::Relaxed) == five_a));
        for (other, words) in words.iter().enumerate().filter(|(other, _)| *other != at) {
            let zero = words.iter().all(|w| w.load(Ordering::Relaxed) == 0);
            assert!(zero, "{place:?} in stretch {other}");
        }
        written.iter().for_each(|w| w.store(0, Ordering::Relaxed));
    }
    // Member 0's table lies in H1's block's stretch, with H1's kernel's instructions.
    assert_eq!(seen[3], seen[6]);
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen, (0..Stretch::ALL.len()).collect::<Vec<_>>());
}

#[test]
fn stretches_whose_making_is_refused_are_none() {
    let words = words_for(Stretch::STORED);
    for refused in Stretch::ALL {
        let made = Stretches::of(|stretch| (stretch != refused).then(|| Shared::over(&words)));
        assert!(made.is_none(), "{refused:?}");
    }
}

/// Every place there is: every name's, the program's among them, and every page of every
/// domain's page table.
fn every_place() -> impl Iterator<Item = Place> {
    let tables = Domain::all().flat_map(|domain| {
        (0..sos_parts::page::PAGE_TABLE_PAGES).map(move |nth| Place::of_table(domain, nth).unwrap())
    });
    let program = sos_parts::program::Name::all().map(Place::of_program);
    Name::all().map(Place::of).chain(program).chain(tables)
}

/// Memory that notes how many times it is asked for a pair, and gives none.
struct Noting {
    asked: usize,
}

impl Pages for Noting {
    fn read(&self, _: Place) -> Option<Lying<'_>> {
        None
    }

    fn place(&mut self, _: Place, _: Key) -> Option<Lying<'_>> {
        None
    }

    fn pair(&mut self, _: Apart, _: Key) -> Option<(Lying<'_>, Lying<'_>)> {
        self.asked += 1;
        None
    }
}

#[test]
fn no_memory_is_asked_for_two_places_that_meet_and_a_copy_between_them_is_refused() {
    let mut met = 0;
    for from in every_place() {
        for to in every_place().filter(|to| from.meets(*to)) {
            let mut pages = Noting { asked: 0 };
            assert_eq!(
                copy(&mut pages, from, to),
                Err(Unput::Meet(to)),
                "{from:?} {to:?}"
            );
            assert_eq!(pages.asked, 0, "{from:?} {to:?}");
            met += 1;
        }
    }
    // Each place meets itself, and a page table's name meets each of its pages both ways:
    // the name of each real table, every user domain's, every program's piece's and every
    // hart's kernel's.
    let tables = Domain::all().count() * sos_parts::page::PAGE_TABLE_PAGES;
    assert_eq!(met, every_place().count() + 2 * tables);
}

#[test]
fn memory_is_asked_once_for_two_places_that_do_not_meet() {
    let (_, thing, references) = real_places().next().unwrap();
    for to in references {
        let mut pages = Noting { asked: 0 };
        assert_eq!(copy(&mut pages, thing, to), Err(Unput::NoPair(to)));
        assert_eq!(pages.asked, 1);
    }
}

/// A hart's kernel's instructions, read a word at a time, in order, each once, from its
/// first: 112 pages of 512 words (`records/briefs/63`, and `135`). What boot hands the reader of a
/// kernel as laid.
#[test]
fn a_kernel_s_instructions_are_read_a_word_at_a_time_in_order_from_the_first() {
    let mut pages = Fake::filled(0);
    let kernel = Domain::HartKernel(sos_types::Hart::H2);
    let place = Place::of_hart_instructions(kernel).unwrap();
    let bytes: Vec<u8> = (0..place.length())
        .map(|k| u8::try_from((k / 8 * 7 + k % 8) % 251).unwrap())
        .collect();
    put(&mut pages, place, &bytes).unwrap();
    let read: Vec<[u8; 8]> = words(&pages, place).unwrap().map(Result::unwrap).collect();
    assert_eq!(read.len(), 112 * 512);
    assert_eq!(read.concat(), bytes);
}

#[test]
fn only_a_kernel_s_instructions_are_read_a_word_at_a_time() {
    let pages = Fake::filled(0);
    let code = Place::of(Name::Fixed(Real::all().next().unwrap().fixed()));
    let table = Place::of_table(Domain::HartKernel(sos_types::Hart::H0), 0).unwrap();
    let small = Place::of(Name::all().find(|name| name.real().is_none()).unwrap());
    for place in [code, table, small] {
        assert_eq!(
            words(&pages, place).err(),
            Some(Unread::Refused(place, Refused::NotItsKind)),
            "{place:?}"
        );
    }
}

#[test]
fn a_word_of_a_kernel_s_instructions_the_memory_does_not_have_is_refused_and_none_after_it() {
    let place = Place::of_hart_instructions(Domain::HartKernel(sos_types::Hart::H0)).unwrap();
    // A kernel's instructions begin its stretch, so a memory of four words has their first
    // four, and not the fifth.
    assert_eq!(place.span().0, 0);
    let short = Short::of(4, 0x13);
    let mut read = words(&short, place).unwrap();
    for _ in 0..4 {
        assert_eq!(read.next(), Some(Ok([0x13; 8])));
    }
    assert!(matches!(
        read.next(),
        Some(Err(Unread::Refused(at, Refused::Outside))) if at == place
    ));
    assert!(read.next().is_none());
    // A memory with no place at all gives none of them.
    struct Nowhere;
    impl Pages for Nowhere {
        fn read(&self, _: Place) -> Option<Lying<'_>> {
            None
        }
        fn place(&mut self, _: Place, _: Key) -> Option<Lying<'_>> {
            None
        }
        fn pair(&mut self, _: Apart, _: Key) -> Option<(Lying<'_>, Lying<'_>)> {
            None
        }
    }
    assert_eq!(words(&Nowhere, place).err(), Some(Unread::NoPlace(place)));
}
