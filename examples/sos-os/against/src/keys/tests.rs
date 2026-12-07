//! The keys typed and the copies held to them, on the emulator's double and on copies made
//! by hand.

use super::*;
use crate::double::Double;
use sos_parts::input::{Count, InputCopy, END_KEY};

/// The machine's memory as read, holding the three copies `copies`, each its bytes and its
/// period, and no other name.
fn holding(copies: [(&[u8], u64); COPIES]) -> Memory {
    Memory {
        names: CopyId::ALL
            .into_iter()
            .zip(copies)
            .map(|(id, (bytes, period))| {
                let mut typed = [0; TYPED];
                typed[..bytes.len()].copy_from_slice(bytes);
                let copy =
                    InputCopy::new(Count::new(bytes.len()).unwrap(), &typed, Tick::new(period));
                (Name::Input(id), copy.encode().to_vec())
            })
            .collect(),
        program: Vec::new(),
    }
}

/// Three copies alike, of `bytes` and `period`.
fn alike(bytes: &[u8], period: u64) -> Memory {
    holding([(bytes, period); COPIES])
}

/// Keys with `typed` typed after period 1, on a double held stopped.
fn typed(typed: &[u8]) -> Keys {
    let mut keys = Keys::default();
    keys.type_after(&mut Double::new(1, None), 1, typed)
        .unwrap();
    keys
}

/// The bytes typed are taken however many a drain takes, from none to all, so long as each
/// period's are the next typed: here two, none, and the last four, and a period whose
/// copies are of another period, a drain not made, takes none.
#[test]
fn bytes_taken_that_are_the_first_typed_in_order_are_held_however_many_a_drain_takes() {
    let mut keys = typed(b"abcdef");
    assert_eq!(keys.held(), 0);
    assert_eq!(keys.never_held(), b"abcdef");
    let taken = keys.take(&alike(b"ab", 2), 2).unwrap();
    assert_eq!((taken.period(), taken.bytes()), (2, &b"ab"[..]));
    assert_eq!(keys.take(&alike(b"", 3), 3).unwrap().bytes(), b"");
    assert_eq!(keys.take(&alike(b"cd", 3), 4).unwrap().bytes(), b"");
    assert_eq!(keys.held(), 2);
    assert_eq!(keys.take(&alike(b"cdef", 5), 5).unwrap().bytes(), b"cdef");
    assert_eq!(keys.held(), 6);
    assert_eq!(keys.never_held(), b"");
    assert_eq!(keys.typed(), b"abcdef");
}

/// A copy that is not the other two's, as one changed by a fault, leaves two that agree,
/// and those are taken; one copy of the period alone gives nothing.
#[test]
fn two_copies_of_three_that_agree_are_taken_and_one_alone_is_not() {
    for odd in 0..COPIES {
        let mut copies = [(&b"abc"[..], 2); COPIES];
        copies[odd] = (b"abX", 2);
        let mut keys = typed(b"abc");
        assert_eq!(
            keys.take(&holding(copies), 2).unwrap().bytes(),
            b"abc",
            "{odd}"
        );
        let mut copies = [(&b"abc"[..], 1); COPIES];
        copies[odd] = (b"abc", 2);
        let mut keys = typed(b"abc");
        assert_eq!(
            keys.take(&holding(copies), 2).unwrap().bytes(),
            b"",
            "{odd}"
        );
    }
}

/// Bytes taken that are not the bytes typed next, a byte changed, added, left out between
/// two taken or out of order, are a difference of the period, said with what the copies
/// held, how many were held before and what was typed next; nothing more is held.
#[test]
fn bytes_taken_that_are_not_the_bytes_typed_next_are_a_difference_of_their_period() {
    let cases: [(&[u8], &[u8], &[u8]); 6] = [
        (b"ab", b"aX", b"cdef"),
        (b"ab", b"cdefg", b"cdef"),
        (b"ab", b"ce", b"cdef"),
        (b"ab", b"dc", b"cdef"),
        (b"", b"b", b"abcdef"),
        (b"abcdef", &[END_KEY], b""),
    ];
    for (first, then, next) in cases {
        let mut keys = typed(b"abcdef");
        keys.take(&alike(first, 2), 2).unwrap();
        assert_eq!(
            keys.take(&alike(then, 3), 3),
            Err(Box::new(Difference::Taken {
                period: 3,
                taken: then.to_vec(),
                held: first.len(),
                typed: 6,
                next: next.to_vec(),
            })),
            "{then:x?}"
        );
        assert_eq!(keys.held(), first.len());
    }
}

/// What is said of what was typed next is sixteen bytes at most, as many as one copy holds.
#[test]
fn what_was_typed_next_is_said_to_sixteen_bytes() {
    let mut keys = typed(&[b'a'; 16]);
    keys.type_after(&mut Double::new(1, None), 2, &[b'b'; 16])
        .unwrap();
    let Err(difference) = keys.take(&alike(b"b", 2), 2) else {
        unreachable!();
    };
    let Difference::Taken { next, typed, .. } = *difference else {
        unreachable!();
    };
    assert_eq!((next, typed), (vec![b'a'; 16], 32));
}

/// What was typed is kept as it was typed, after which period, and nothing is kept of a
/// typing of no bytes.
#[test]
fn each_typing_is_kept_with_the_period_it_came_after() {
    let mut keys = typed(b"ab");
    let mut double = Double::new(1, None);
    keys.type_after(&mut double, 2, b"").unwrap();
    keys.type_after(&mut double, 3, &[END_KEY]).unwrap();
    assert_eq!(keys.typings(), [(1, &b"ab"[..]), (3, &[END_KEY][..])]);
    assert_eq!(keys.typed(), [b'a', b'b', END_KEY]);
}

/// What the emulator refuses to be typed is not kept: the double refuses while its machine
/// goes on.
#[test]
fn bytes_the_emulator_refuses_are_not_kept() {
    let mut double = Double::new(1, None);
    double.go_on().unwrap();
    let mut keys = Keys::default();
    assert!(keys.type_after(&mut double, 1, b"ab").is_err());
    assert_eq!(keys, Keys::default());
}

/// `records/briefs/123`, decided 2 and 3: with nothing put in, an end by the program is a
/// difference, saying the period and how many bytes were never held; an end by the key with
/// bytes never held is one in every run; an end by the program with a fault put in is not.
#[test]
fn an_end_is_held_to_what_was_typed() {
    let mut keys = typed(b"abc");
    let program = Ending::ByTheProgram { period: 6 };
    let key = Ending::ByTheKey { period: 6 };
    assert_eq!(
        keys.at_the_end(program, false),
        Some(Difference::NotByTheKey {
            period: 6,
            never: 3,
            typed: 3
        })
    );
    assert_eq!(keys.at_the_end(program, true), None);
    for fault in [false, true] {
        assert_eq!(
            keys.at_the_end(key, fault),
            Some(Difference::NeverHeld {
                period: 6,
                never: 3,
                typed: 3
            })
        );
    }
    keys.take(&alike(b"abc", 2), 2).unwrap();
    assert_eq!(
        keys.at_the_end(program, false),
        Some(Difference::NotByTheKey {
            period: 6,
            never: 0,
            typed: 3
        })
    );
    for fault in [false, true] {
        assert_eq!(keys.at_the_end(key, fault), None);
    }
}

/// An end by the key with one byte typed and never held, the end key itself, is a
/// difference in every run: the copies held every byte but the last, and the run ended all
/// the same.
#[test]
fn an_end_by_the_key_with_only_the_end_key_never_held_is_a_difference() {
    let mut keys = typed(b"abc");
    keys.type_after(&mut Double::new(1, None), 2, &[END_KEY])
        .unwrap();
    keys.take(&alike(b"abc", 2), 2).unwrap();
    assert_eq!(keys.never_held(), [END_KEY]);
    for fault in [false, true] {
        assert_eq!(
            keys.at_the_end(Ending::ByTheKey { period: 6 }, fault),
            Some(Difference::NeverHeld {
                period: 6,
                never: 1,
                typed: 4
            })
        );
    }
}
