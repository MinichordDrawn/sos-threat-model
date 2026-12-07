//! The crate's tests, on the host.
//!
//! Through [`Shared`], over memory the host owns, as the pages: the bytes arrive at the
//! place and nowhere else, for a place of every length from none to three words; a place
//! not on a word, or not inside the pages, is refused and nothing is loaded or stored; a
//! copy out gives the thing; comparisons answer as the bytes are.
//!
//! Through the routines, over the double of `double`: every load, store and request for
//! order they ask, in order, so that the order of a write's stores and where it asks for
//! order are held; a store of another writer that lands between a reader's two copies,
//! which gives a thing not there; and one write under way landing in every way it can
//! among a reader's loads, which never gives two agreeing copies of what memory did not
//! hold.
//!
//! On the host order cannot fail, so no test here shows that the machine keeps the order
//! asked. That rests on the machine's rules and the language's, as `harts.md` says. That
//! `Shared` hands every load and store to the routines over the machine's `Atomic`, and
//! that the compiler emits them as asked, rests on reading the code.

extern crate alloc;

use super::*;
use crate::double::{Asked, Double, Landing, When};
use crate::routine;
use alloc::vec;
use alloc::vec::Vec;
use core::sync::atomic::AtomicU64;

/// What memory holds before a write.
const OLD: u8 = 0xEE;

/// How many words of memory the tests over `Shared` have: three of place, with two either
/// side.
const ROOM: usize = 7;

/// Memory the host owns, every byte `OLD`.
fn room() -> [AtomicU64; ROOM] {
    core::array::from_fn(|_| AtomicU64::new(u64::from_ne_bytes([OLD; WORD])))
}

/// The bytes of `room`, in order.
fn bytes_of(room: &[AtomicU64; ROOM]) -> Vec<u8> {
    room.iter()
        .flat_map(|word| {
            word.load(core::sync::atomic::Ordering::Relaxed)
                .to_ne_bytes()
        })
        .collect()
}

/// Three words' worth of bytes, each different, none [`OLD`].
fn new_bytes() -> [u8; 3 * WORD] {
    core::array::from_fn(|i| u8::try_from(i + 1).unwrap())
}

#[test]
fn the_bytes_arrive_at_the_place_and_nowhere_else_for_every_length_and_either_thing() {
    let bytes = new_bytes();
    for thing in [Thing::Small, Thing::Large] {
        for start in [0, WORD, 2 * WORD] {
            for length in 0..=3 * WORD {
                let room = room();
                let shared = Shared::over(&room);
                assert_eq!(shared.write(start, &bytes[..length], thing), Ok(()));
                let after = bytes_of(&room);
                let end = start + length;
                assert_eq!(after[start..end], bytes[..length], "{start} {length}");
                assert!(after[..start].iter().all(|b| *b == OLD), "{start} {length}");
                assert!(after[end..].iter().all(|b| *b == OLD), "{start} {length}");
            }
        }
    }
}

#[test]
fn a_place_not_on_a_word_or_not_inside_the_pages_is_refused_and_nothing_is_stored() {
    let bytes = new_bytes();
    for start in (1..WORD).chain(WORD + 1..2 * WORD) {
        let room = room();
        let shared = Shared::over(&room);
        assert_eq!(
            shared.write(start, &bytes[..WORD], Thing::Small),
            Err(Refused::NotOnAWord)
        );
        assert_eq!(shared.word(start), Err(Refused::NotOnAWord));
        assert_eq!(bytes_of(&room), vec![OLD; ROOM * WORD]);
    }
    for (start, length) in [(6 * WORD, WORD + 1), (7 * WORD, 1), (0, 7 * WORD + 1)] {
        let room = room();
        let shared = Shared::over(&room);
        assert_eq!(
            shared.write(start, &[1; 64][..length], Thing::Large),
            Err(Refused::Outside),
            "{start} {length}"
        );
        assert_eq!(bytes_of(&room), vec![OLD; ROOM * WORD]);
        let mut into = [0; 64];
        assert_eq!(
            shared.twice(start, &mut into[..length]),
            Err(Refused::Outside)
        );
        assert_eq!(
            shared.equal(0, &shared, start, length),
            Err(Refused::Outside)
        );
        assert_eq!(
            shared.copy(start, &shared, 0, length),
            Err(Refused::Outside)
        );
    }
    assert_eq!(
        Shared::over(&room()).word(usize::MAX - 7),
        Err(Refused::Outside)
    );
}

#[test]
fn pages_said_to_begin_off_a_word_are_not_made() {
    // SAFETY: nothing is loaded or stored: pages that begin off a word are not made.
    let made = unsafe { Shared::at(1, WORD) };
    assert!(made.is_none());
    // SAFETY: the same, for pages that would run past the last address.
    let made = unsafe { Shared::at(WORD, usize::MAX) };
    assert!(made.is_none());
}

#[test]
fn a_copy_out_made_twice_of_memory_no_one_changes_is_the_thing() {
    let room = room();
    let shared = Shared::over(&room);
    let bytes = new_bytes();
    shared.write(WORD, &bytes, Thing::Small).unwrap();
    for length in (0..=3 * WORD).filter(|length| *length != WORD) {
        let mut into = vec![0; length];
        assert_eq!(shared.twice(WORD, &mut into), Ok(Seen::There), "{length}");
        assert_eq!(into, bytes[..length], "{length}");
    }
    assert_eq!(
        shared.word(2 * WORD),
        Ok(bytes[WORD..2 * WORD].try_into().unwrap())
    );
}

#[test]
fn a_thing_of_one_word_is_read_once_and_never_twice() {
    let room = room();
    let shared = Shared::over(&room);
    let mut into = [0; WORD];
    assert_eq!(shared.twice(0, &mut into), Err(Refused::OneWord));
    let double = Double::filled(4 * WORD, OLD);
    assert_eq!(routine::word(&double, WORD), [OLD; WORD]);
    assert_eq!(double.asked(), vec![Asked::Load(WORD, WORD)]);
}

#[test]
fn places_are_equal_exactly_where_their_bytes_are_and_a_changed_byte_anywhere_is_seen() {
    let bytes = new_bytes();
    for length in 0..=3 * WORD {
        for changed in (0..length).map(Some).chain([None]) {
            let room = room();
            let shared = Shared::over(&room);
            let mut other = bytes;
            if let Some(at) = changed {
                other[at] ^= 0x40;
            }
            shared.write(0, &bytes[..length], Thing::Large).unwrap();
            shared
                .write(4 * WORD, &other[..length], Thing::Large)
                .unwrap();
            let want = changed.is_none();
            assert_eq!(
                shared.equal(0, &shared, 4 * WORD, length),
                Ok(want),
                "{length}"
            );
            assert_eq!(shared.equal_to(0, &other[..length]), Ok(want), "{length}");
        }
    }
}

#[test]
fn a_large_thing_begins_with_its_first_bytes_and_with_no_others() {
    let room = room();
    let shared = Shared::over(&room);
    shared.write(0, &new_bytes(), Thing::Large).unwrap();
    assert_eq!(shared.starts_with(0, 3 * WORD, &[1, 2]), Ok(true));
    assert_eq!(shared.starts_with(0, 3 * WORD, &[]), Ok(true));
    assert_eq!(shared.starts_with(0, 3 * WORD, &[1, 3]), Ok(false));
    assert_eq!(shared.starts_with(0, 3 * WORD, &[0, 2]), Ok(false));
    assert_eq!(
        shared.starts_with(0, 3 * WORD, &[1; WORD + 1]),
        Err(Refused::NotItsLength)
    );
    assert_eq!(
        shared.starts_with(0, WORD - 1, &[1]),
        Err(Refused::NotItsLength)
    );
}

#[test]
fn a_copy_where_both_lie_writes_the_one_from_the_other_and_two_that_meet_are_refused() {
    let bytes = new_bytes();
    for length in 0..=2 * WORD {
        let room = room();
        let shared = Shared::over(&room);
        shared.write(0, &bytes[..length], Thing::Large).unwrap();
        assert_eq!(
            shared.copy(0, &shared, 4 * WORD, length),
            Ok(()),
            "{length}"
        );
        let after = bytes_of(&room);
        assert_eq!(after[4 * WORD..4 * WORD + length], bytes[..length]);
        assert!(after[4 * WORD + length..].iter().all(|b| *b == OLD));
    }
    let room = room();
    let shared = Shared::over(&room);
    assert_eq!(shared.copy(0, &shared, WORD, 2 * WORD), Err(Refused::Meet));
    assert_eq!(shared.copy(WORD, &shared, 0, 2 * WORD), Err(Refused::Meet));
    assert_eq!(shared.copy(0, &shared, 0, WORD), Err(Refused::Meet));
    assert_eq!(bytes_of(&room), vec![OLD; ROOM * WORD]);
}

#[test]
fn a_word_is_written_in_one_store_with_order_asked_after_it_and_a_place_off_the_pages_is_refused() {
    let double = Double::filled(ROOM * WORD, OLD);
    let shared = Shared::recorded(&double);
    assert_eq!(shared.write_word(2 * WORD, [5; WORD]), Ok(()));
    assert_eq!(
        double.asked(),
        vec![Asked::Store(2 * WORD, WORD), Asked::Order]
    );
    let mut want = vec![OLD; ROOM * WORD];
    want[2 * WORD..3 * WORD].fill(5);
    assert_eq!(double.bytes(), want);
    assert_eq!(
        shared.write_word(WORD + 1, [6; WORD]),
        Err(Refused::NotOnAWord)
    );
    assert_eq!(
        shared.write_word(ROOM * WORD, [6; WORD]),
        Err(Refused::Outside)
    );
    assert_eq!(double.asked().len(), 2);
    assert_eq!(double.bytes(), want);
}

#[test]
fn a_comparison_of_a_place_with_itself_or_with_one_it_meets_is_refused_and_nothing_is_loaded() {
    let double = Double::filled(ROOM * WORD, OLD);
    let shared = Shared::recorded(&double);
    for (a, b, length) in [
        (0, 0, WORD),
        (WORD, WORD, 3 * WORD),
        (0, WORD, 2 * WORD),
        (2 * WORD, WORD, 2 * WORD),
        (0, 0, 1),
    ] {
        assert_eq!(
            shared.equal(a, &shared, b, length),
            Err(Refused::Meet),
            "{a} {b} {length}"
        );
    }
    assert_eq!(double.asked(), vec![]);
    // Two that touch and do not share a byte are compared, and so are two of no bytes.
    assert_eq!(shared.equal(0, &shared, WORD, WORD), Ok(true));
    assert_eq!(shared.equal(0, &shared, 0, 0), Ok(true));
}

/// Two memories, each its own pages: a place of one is compared with and copied to a place
/// of the other where each lies, at the same offset in each, which is no meeting.
#[test]
fn places_in_two_pages_are_compared_and_copied_where_each_lies() {
    let bytes = new_bytes();
    for length in 0..=3 * WORD {
        let (one, two) = (room(), room());
        let (a, b) = (Shared::over(&one), Shared::over(&two));
        a.write(WORD, &bytes[..length], Thing::Large).unwrap();
        let want = length == 0;
        assert_eq!(a.equal(WORD, &b, WORD, length), Ok(want), "{length}");
        assert_eq!(a.copy(WORD, &b, WORD, length), Ok(()), "{length}");
        assert_eq!(a.equal(WORD, &b, WORD, length), Ok(true), "{length}");
        assert_eq!(bytes_of(&one), bytes_of(&two), "{length}");
        assert_eq!(b.equal(WORD, &a, 0, length), Ok(want), "{length}");
    }
    let (one, short) = (room(), [AtomicU64::new(0)]);
    let (a, b) = (Shared::over(&one), Shared::over(&short));
    assert_eq!(a.copy(0, &b, 0, 2 * WORD), Err(Refused::Outside));
    assert_eq!(a.equal(0, &b, 0, 2 * WORD), Err(Refused::Outside));
    assert_eq!(bytes_of(&one), vec![OLD; ROOM * WORD]);
}

/// The stores a write of `length` bytes at `at` asks for, in order: each whole word, then
/// each byte left, in rising order of address.
fn stores(at: usize, length: usize) -> Vec<Asked> {
    let words = length / WORD;
    (0..words)
        .map(|n| Asked::Store(at + n * WORD, WORD))
        .chain((words * WORD..length).map(|k| Asked::Store(at + k, 1)))
        .collect()
}

#[test]
fn a_small_thing_s_write_asks_for_order_after_every_store_in_rising_order() {
    let bytes = new_bytes();
    for length in 0..=3 * WORD {
        let double = Double::filled(5 * WORD, OLD);
        routine::write(&double, WORD, &bytes[..length], Thing::Small);
        let want: Vec<Asked> = stores(WORD, length)
            .into_iter()
            .flat_map(|store| [store, Asked::Order])
            .collect();
        assert_eq!(double.asked(), want, "{length}");
        assert_eq!(double.bytes()[WORD..WORD + length], bytes[..length]);
    }
}

#[test]
fn a_large_thing_s_write_asks_for_order_once_when_it_is_whole() {
    let bytes = new_bytes();
    for length in 0..=3 * WORD {
        let double = Double::filled(5 * WORD, OLD);
        routine::write(&double, WORD, &bytes[..length], Thing::Large);
        let mut want = stores(WORD, length);
        want.push(Asked::Order);
        assert_eq!(double.asked(), want, "{length}");
    }
}

#[test]
fn a_copy_loads_and_stores_a_word_at_a_time_in_rising_order_and_asks_for_order_once_at_the_end() {
    for length in 0..=2 * WORD + 3 {
        let double = Double::filled(8 * WORD, OLD);
        routine::copy(&double, 0, &double, 4 * WORD, length);
        let words = length / WORD;
        let mut want: Vec<Asked> = (0..words)
            .flat_map(|n| {
                [
                    Asked::Load(n * WORD, WORD),
                    Asked::Store(4 * WORD + n * WORD, WORD),
                ]
            })
            .chain(
                (words * WORD..length)
                    .flat_map(|k| [Asked::Load(k, 1), Asked::Store(4 * WORD + k, 1)]),
            )
            .collect();
        want.push(Asked::Order);
        assert_eq!(double.asked(), want, "{length}");
    }
}

/// The loads one copy out of `length` bytes at `at` makes, in order.
fn loads(at: usize, length: usize) -> Vec<Asked> {
    let words = length / WORD;
    (0..words)
        .map(|n| Asked::Load(at + n * WORD, WORD))
        .chain((words * WORD..length).map(|k| Asked::Load(at + k, 1)))
        .collect()
}

#[test]
fn a_copy_out_made_twice_asks_for_order_between_the_two_copies_and_nowhere_else() {
    for length in (0..=3 * WORD).filter(|length| *length != WORD) {
        let double = Double::filled(5 * WORD, OLD);
        let mut into = vec![0; length];
        assert_eq!(routine::twice(&double, WORD, &mut into), Seen::There);
        let mut want = loads(WORD, length);
        want.push(Asked::Order);
        want.extend(loads(WORD, length));
        assert_eq!(double.asked(), want, "{length}");
    }
}

#[test]
fn comparisons_load_and_ask_for_no_order_and_store_nothing() {
    let double = Double::filled(8 * WORD, OLD);
    assert!(routine::equal(&double, 0, &double, 4 * WORD, 2 * WORD + 1));
    assert!(routine::equal_to(&double, 0, &[OLD; 2 * WORD + 1]));
    assert!(routine::starts_with(&double, 0, &[OLD; 2]));
    assert!(double
        .asked()
        .iter()
        .all(|asked| matches!(asked, Asked::Load(..))));
    assert_eq!(double.bytes(), vec![OLD; 8 * WORD]);
}

/// The two forms of an answer, as stored: eighteen bytes, two words and two bytes, each
/// byte of the new unlike the old.
fn old_and_new() -> (Vec<u8>, Vec<u8>) {
    let old: Vec<u8> = (0..18).map(|k| 0x10 + k).collect();
    let new: Vec<u8> = (0..18).map(|k| 0x80 + k).collect();
    (old, new)
}

#[test]
fn a_store_of_another_writer_between_the_two_copies_gives_a_thing_not_there() {
    let (old, new) = old_and_new();
    let reads = loads(0, old.len()).len();
    // Every store of a word or a byte of the thing, landing just after the first copy's
    // last load, or just after the order between the copies.
    for (at, width) in [(0, WORD), (WORD, WORD), (16, 1), (17, 1)] {
        for after in [reads, reads + 1] {
            let landing = Landing {
                when: When::After(after),
                at,
                bytes: new[at..at + width].to_vec(),
            };
            let double = Double::of(&old).landing(vec![landing]);
            let mut into = vec![0; old.len()];
            assert_eq!(
                routine::twice(&double, 0, &mut into),
                Seen::NotThere,
                "{at} {after}"
            );
        }
    }
}

/// Every way `stores` stores of one write can land among `asks` asks of a reader, in the
/// order the writer makes them: for each store, how many of the reader's asks come before
/// it, never fewer than for the store before.
fn every_landing(stores: usize, asks: usize) -> Vec<Vec<usize>> {
    let mut all = vec![vec![]];
    for _ in 0..stores {
        all = all
            .into_iter()
            .flat_map(|before: Vec<usize>| {
                let least = before.last().copied().unwrap_or(0);
                (least..=asks).map(move |after| {
                    let mut more = before.clone();
                    more.push(after);
                    more
                })
            })
            .collect();
    }
    all
}

#[test]
fn one_write_under_way_never_gives_two_agreeing_copies_of_what_memory_did_not_hold() {
    let (old, new) = old_and_new();
    let length = old.len();
    // The writer's stores, in its order: the routine's own, read from the double.
    let writer = Double::of(&old);
    routine::write(&writer, 0, &new, Thing::Small);
    let writes: Vec<(usize, usize)> = writer
        .asked()
        .into_iter()
        .filter_map(|asked| match asked {
            Asked::Store(at, width) => Some((at, width)),
            _ => None,
        })
        .collect();
    assert_eq!(writes.len(), 4);
    // What memory holds once the first `k` of them have landed.
    let after = |k: usize| {
        let mut held = old.clone();
        for (at, width) in &writes[..k] {
            held[*at..*at + *width].copy_from_slice(&new[*at..*at + *width]);
        }
        held
    };
    let first_copy = loads(0, length).len();
    let asks = 2 * first_copy + 1;
    let (mut there, mut not_there) = (0, 0);
    for landing in every_landing(writes.len(), asks) {
        let landings = writes
            .iter()
            .zip(&landing)
            .map(|((at, width), after)| Landing {
                when: When::After(*after),
                at: *at,
                bytes: new[*at..*at + *width].to_vec(),
            })
            .collect();
        let double = Double::of(&old).landing(landings);
        double.begin();
        let mut into = vec![0; length];
        match routine::twice(&double, 0, &mut into) {
            Seen::There => {
                // What memory held at the instant the first copy ended: the stores landed
                // by then, and no other.
                let landed = landing.iter().filter(|after| **after <= first_copy).count();
                assert_eq!(into, after(landed), "{landing:?}");
                there += 1;
            }
            Seen::NotThere => not_there += 1,
        }
    }
    assert!(there > 0 && not_there > 0, "{there} {not_there}");
}
