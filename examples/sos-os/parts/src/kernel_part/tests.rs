extern crate alloc;

use super::*;
use crate::input::{CopyId, Count, InputCopy, COPIES, END_KEY, INPUT_LEN};
use crate::menu::{Choice, ProgramAt, Shown};
use crate::program::PROGRAMS;
use alloc::vec;
use alloc::vec::Vec;
use sos_types::{Tick, PATTERN};

/// A small generator, apart from the code.
struct Draw(u64);

impl Draw {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn byte(&mut self) -> u8 {
        self.next().to_le_bytes()[0]
    }

    /// An input of a drawn count, its bytes drawn, the end key among them now and then.
    fn input(&mut self) -> Input {
        let count = usize::try_from(self.next() % 17).unwrap();
        let mut typed = [0; TYPED];
        for byte in &mut typed {
            *byte = match self.next() % 8 {
                0 => END_KEY,
                _ => self.byte(),
            };
        }
        Input::new(Count::new(count).unwrap(), &typed)
    }
}

/// The length of the part's byte form, written out here: eight words and the last bytes.
const LEN: usize = 72;

/// What is shown, as a word, written out here apart from the code: the menu, 1, with its
/// mark on the counter, 0, or on `exit`, 1; or the counter shown, 2 and 0.
const MENU_ON_COUNTER: [u8; 8] = [1, 0, 0, 0, 0, 0, 0, 0];
const MENU_ON_EXIT: [u8; 8] = [1, 1, 0, 0, 0, 0, 0, 0];
const COUNTER_SHOWN: [u8; 8] = [2, 0, 0, 0, 0, 0, 0, 0];

/// The byte form of a value with the menu shown, its mark on the counter, as at boot.
fn by_hand(counter: u64, typed: u64, last: [u8; 32], end: u64) -> [u8; LEN] {
    by_hand_shown(counter, typed, last, end, MENU_ON_COUNTER)
}

/// The byte form of a value, written out here apart from the code: the counter and its
/// complement, little-endian words; the count typed, a word; the last bytes; the end, a
/// word; and what is shown, a word.
fn by_hand_shown(counter: u64, typed: u64, last: [u8; 32], end: u64, shown: [u8; 8]) -> [u8; LEN] {
    let mut form = [0; LEN];
    form[..8].copy_from_slice(&counter.to_le_bytes());
    form[8..16].copy_from_slice(&(!counter).to_le_bytes());
    form[16..24].copy_from_slice(&typed.to_le_bytes());
    form[24..56].copy_from_slice(&last);
    form[56..64].copy_from_slice(&end.to_le_bytes());
    form[64..].copy_from_slice(&shown);
    form
}

/// Whether `form` is a value, by the page's words, apart from the code: the counter's
/// complement holds, the end is 0 or 1, where fewer than thirty-two bytes were typed the
/// last bytes begin with a zero for each not yet typed, and what is shown is one of the
/// three the machine's table of one program gives.
fn is_a_value(form: &[u8; LEN]) -> bool {
    let word = |at: usize| u64::from_le_bytes(form[at..at + 8].try_into().unwrap());
    let typed = word(16);
    let not_yet = 32_u64.saturating_sub(typed);
    word(8) == !word(0)
        && word(56) <= 1
        && form[24..24 + usize::try_from(not_yet).unwrap()]
            .iter()
            .all(|byte| *byte == 0)
        && [MENU_ON_COUNTER, MENU_ON_EXIT, COUNTER_SHOWN].contains(&form[64..].try_into().unwrap())
}

/// Values a run can reach: from the start, a few hundred rounds of drawn input.
fn some_values() -> Vec<KernelPart> {
    let mut draw = Draw(0x9e37_79b9_7f4a_7c15);
    let mut value = KernelPart::START;
    let mut values = vec![value];
    for _ in 0..300 {
        value = value.next(&draw.input()).unwrap();
        values.push(value);
    }
    values
}

/// Copies of `input` of `period`, three alike.
fn copies_of(input: &Input, period: u64) -> [[u8; INPUT_LEN]; COPIES] {
    [InputCopy::new(input.count(), input.bytes(), Tick::new(period)).encode(); COPIES]
}

#[test]
fn the_part_is_seventy_two_bytes_the_counter_its_complement_the_count_the_last_bytes_the_end_and_what_is_shown(
) {
    assert_eq!((KERNEL_PART_LEN, LAST), (LEN, 32));
    let mut last = [0; 32];
    last[29..].copy_from_slice(b"a\x04c");
    let value = KernelPart::START
        .next(&Input::of(b"a\x04c").unwrap())
        .unwrap();
    assert_eq!(value.encode(), by_hand(1, 3, last, 1));
    assert_eq!(
        (value.counter(), value.typed(), value.last(), value.end()),
        (Counter::new(1), 3, &last, true)
    );
    let chosen = value.next(&Input::of(b"s \x04").unwrap()).unwrap();
    last.copy_within(3.., 0);
    last[29..].copy_from_slice(b"s \x04");
    assert_eq!(chosen.encode(), by_hand_shown(2, 6, last, 1, MENU_ON_EXIT));
    let shown = KernelPart::START.next(&Input::of(b" ").unwrap()).unwrap();
    let mut last = [0; 32];
    last[31] = b' ';
    assert_eq!(shown.encode(), by_hand_shown(1, 1, last, 0, COUNTER_SHOWN));
    assert_eq!(shown.shown(), Shown::Program(ProgramAt::FIRST));
}

#[test]
fn at_boot_the_part_is_counter_0_nothing_typed_no_end_and_the_menu_marked_on_the_counter() {
    assert_eq!(KernelPart::START.shown(), Shown::Menu(Choice::FIRST));
    assert_eq!(Choice::<PROGRAMS>::FIRST, Choice::Program(ProgramAt::FIRST));
    assert_eq!(
        <KernelPart as Part<KERNEL_PART_LEN>>::START,
        by_hand(0, 0, [0; 32], 0)
    );
    assert_eq!(
        KernelPart::decode(&<KernelPart as Part<KERNEL_PART_LEN>>::START),
        Some(KernelPart::START)
    );
    assert_eq!(KernelPart::START.counter(), Counter::new(0));
    assert_eq!(KernelPart::START.typed(), 0);
    assert_eq!(KernelPart::START.last(), &[0; 32]);
    assert!(!KernelPart::START.end());
    assert_eq!(KernelPart::untyped(Counter::new(0)), KernelPart::START);
}

#[test]
fn the_end_key_is_one_byte_04() {
    assert_eq!(END_KEY, 0x04);
}

#[test]
fn every_value_a_run_reaches_reads_back_as_itself() {
    for value in some_values() {
        assert_eq!(
            KernelPart::decode(&value.encode()),
            Some(value),
            "{value:?}"
        );
        assert!(is_a_value(&value.encode()), "{value:?}");
    }
    for counter in [0, 1, 7, u64::MAX] {
        let value = KernelPart::untyped(Counter::new(counter));
        assert_eq!(value.encode(), by_hand(counter, 0, [0; 32], 0));
        assert_eq!(KernelPart::decode(&value.encode()), Some(value));
    }
}

#[test]
fn the_pattern_all_zero_and_all_ff_are_not_values() {
    assert_eq!(KernelPart::decode(&[PATTERN; LEN]), None);
    assert_eq!(KernelPart::decode(&[0; LEN]), None);
    assert_eq!(KernelPart::decode(&[0xFF; LEN]), None);
}

#[test]
fn bytes_are_a_value_exactly_where_the_page_says_and_then_have_that_one_form() {
    let mut draw = Draw(0x2545_f491_4f6c_dd1d);
    let (mut values, mut none) = (0, 0);
    for one in 0..200_000 {
        let mut form = [0_u8; LEN];
        for byte in &mut form {
            *byte = draw.byte();
        }
        // Most of the time make the parts that are drawn rarely right: the complement, a
        // small count, the zeros before it, the end.
        if one % 2 == 0 {
            let counter = u64::from_le_bytes(form[..8].try_into().unwrap());
            form[8..16].copy_from_slice(&(!counter).to_le_bytes());
            let typed = draw.next() % 40;
            form[16..24].copy_from_slice(&typed.to_le_bytes());
            if one % 4 == 0 && typed < 32 {
                for byte in &mut form[24..24 + usize::try_from(32 - typed).unwrap()] {
                    *byte = 0;
                }
            }
            form[56..64].copy_from_slice(&(draw.next() % 3).to_le_bytes());
            let shown = [
                MENU_ON_COUNTER,
                MENU_ON_EXIT,
                COUNTER_SHOWN,
                [2, 1, 0, 0, 0, 0, 0, 0],
            ];
            form[64..].copy_from_slice(&shown[usize::try_from(draw.next() % 4).unwrap()]);
        }
        match KernelPart::decode(&form) {
            Some(value) => {
                assert!(is_a_value(&form), "{form:02x?}");
                assert_eq!(value.encode(), form);
                values += 1;
            }
            None => {
                assert!(!is_a_value(&form), "{form:02x?}");
                none += 1;
            }
        }
    }
    assert!(values > 10_000 && none > 10_000, "{values} {none}");
}

#[test]
fn every_single_changed_byte_of_the_counter_or_its_complement_is_not_a_value() {
    for value in some_values().into_iter().step_by(37) {
        let bytes = value.encode();
        for at in 0..16 {
            for change in 1..=255_u8 {
                let mut changed = bytes;
                changed[at] ^= change;
                assert_eq!(KernelPart::decode(&changed), None, "{changed:02x?}");
            }
        }
    }
}

#[test]
fn an_end_word_other_than_0_or_1_and_a_byte_before_what_was_typed_are_each_not_a_value() {
    for end in [2, 3, 0x100, u64::MAX] {
        assert_eq!(
            KernelPart::decode(&by_hand(5, 3, [0; 32], end)),
            None,
            "{end}"
        );
    }
    for typed in 0..32_u64 {
        for place in 0..usize::try_from(32 - typed).unwrap() {
            let mut last = [0; 32];
            last[place] = 1;
            assert_eq!(
                KernelPart::decode(&by_hand(5, typed, last, 0)),
                None,
                "{typed} {place}"
            );
        }
    }
    // Thirty-two or more typed: any last bytes.
    for typed in [32, 33, 1000, u64::MAX] {
        assert!(KernelPart::decode(&by_hand(5, typed, [0xA5; 32], 0)).is_some());
    }
}

#[test]
fn the_next_value_adds_one_grows_the_count_shifts_the_bytes_in_and_sets_the_end_for_every_count_of_input(
) {
    let mut draw = Draw(0x0123_4567_89ab_cdef);
    for before in some_values().into_iter().step_by(7) {
        for count in Count::all() {
            for _ in 0..4 {
                let mut typed = [0; TYPED];
                for byte in &mut typed {
                    *byte = draw.byte();
                }
                let input = Input::new(count, &typed);
                let after = before.next(&input).unwrap();
                let n = count.get();
                assert_eq!(after.counter().get(), before.counter().get() + 1);
                assert_eq!(after.typed(), before.typed() + u64::try_from(n).unwrap());
                let mut last = [0; 32];
                last[..32 - n].copy_from_slice(&before.last()[n..]);
                last[32 - n..].copy_from_slice(&typed[..n]);
                assert_eq!(after.last(), &last);
                let taken = before.shown().take(&typed[..n]);
                assert_eq!(after.shown(), taken.shown, "{count:?}");
                assert_eq!(after.end(), before.end() || taken.end, "{count:?}");
                assert!(KernelPart::allowed(&before, &after), "{before:?} {after:?}");
                assert_eq!(KernelPart::decode(&after.encode()), Some(after));
            }
        }
    }
}

#[test]
fn an_end_key_past_the_count_does_not_set_the_end() {
    let mut typed = [0x41; TYPED];
    typed[5] = END_KEY;
    for count in 0..=5 {
        let input = Input::new(Count::new(count).unwrap(), &typed);
        assert!(!KernelPart::START.next(&input).unwrap().end(), "{count}");
    }
    let input = Input::new(Count::new(6).unwrap(), &typed);
    assert!(KernelPart::START.next(&input).unwrap().end());
}

#[test]
fn nothing_typed_moves_the_counter_alone() {
    let value = some_values()[200];
    let after = value.next(&Input::NONE).unwrap();
    assert_eq!(after.counter().get(), value.counter().get() + 1);
    assert_eq!(
        (after.typed(), after.last(), after.end()),
        (value.typed(), value.last(), value.end())
    );
}

#[test]
fn at_the_largest_counter_or_count_there_is_no_next_value() {
    let one = Input::of(b"x").unwrap();
    let top = KernelPart::untyped(Counter::new(u64::MAX));
    assert_eq!(top.next(&Input::NONE), None);
    assert_eq!(top.next(&one), None);
    let full = KernelPart::decode(&by_hand(3, u64::MAX, [7; 32], 0)).unwrap();
    assert_eq!(full.next(&one), None);
    assert_eq!(
        full.next(&Input::NONE).map(|next| next.typed()),
        Some(u64::MAX)
    );
}

#[test]
fn allowed_holds_the_counter_above_the_count_by_sixteen_at_most_the_bytes_shifted_and_the_end_kept()
{
    let mut typed = [0; 32];
    for (at, byte) in typed.iter_mut().enumerate() {
        *byte = b'A' + u8::try_from(at % 26).unwrap();
    }
    let before = KernelPart::decode(&by_hand(100, 40, typed, 0)).unwrap();
    let input = Input::of(b"0123456789abcdef").unwrap();
    let after = before.next(&input).unwrap();
    assert!(KernelPart::allowed(&before, &after));
    let with = |counter: u64, typed: u64, last: [u8; 32], end: u64| {
        KernelPart::decode(&by_hand(counter, typed, last, end)).unwrap()
    };
    let (c, t, l, e) = (
        after.counter().get(),
        after.typed(),
        *after.last(),
        u64::from(after.end()),
    );
    // Looser than the step: any greater counter, any bytes shifted in, an end set by them.
    assert!(KernelPart::allowed(&before, &with(c + 100, t, l, e)));
    let mut other = l;
    other[31] ^= 0x01;
    assert!(KernelPart::allowed(&before, &with(c, t, other, e)));
    assert!(KernelPart::allowed(&before, &with(c, t, l, 1)));
    // The counter not above.
    assert!(!KernelPart::allowed(&before, &with(c - 1, t, l, e)));
    assert!(!KernelPart::allowed(&before, &with(c - 2, t, l, e)));
    // The count below, or above by seventeen.
    assert!(!KernelPart::allowed(
        &before,
        &with(c, before.typed() - 1, l, e)
    ));
    let mut seventeen = [0x5A; 32];
    seventeen[..15].copy_from_slice(&before.last()[17..]);
    assert!(!KernelPart::allowed(
        &before,
        &with(c, before.typed() + 17, seventeen, e)
    ));
    // The bytes not the old ones shifted.
    let mut unshifted = l;
    unshifted[0] ^= 0x01;
    assert!(!KernelPart::allowed(&before, &with(c, t, unshifted, e)));
    // The end unset.
    let ended = with(5, 40, [1; 32], 1);
    assert!(!KernelPart::allowed(&ended, &with(6, 40, [1; 32], 0)));
    assert!(KernelPart::allowed(&ended, &with(6, 40, [1; 32], 1)));
}

/// `records/briefs/138`, decided 3: besides what the rule asked, from the menu any mark, any
/// program or the end may follow; from a program, that program or the menu with its mark on
/// it, and the end as it was. An end is never unset.
#[test]
fn allowed_lets_the_menu_be_followed_by_anything_and_a_program_by_itself_or_the_menu_on_it() {
    let value = |counter: u64, end: u64, shown: [u8; 8]| {
        KernelPart::decode(&by_hand_shown(counter, 40, [1; 32], end, shown)).unwrap()
    };
    let all = [MENU_ON_COUNTER, MENU_ON_EXIT, COUNTER_SHOWN];
    for before in all {
        for after in all {
            for (was, is) in [(0, 0), (0, 1), (1, 1), (1, 0)] {
                let want = if before == COUNTER_SHOWN {
                    is == was && (after == COUNTER_SHOWN || after == MENU_ON_COUNTER)
                } else {
                    is == 1 || was == 0
                };
                assert_eq!(
                    KernelPart::allowed(&value(5, was, before), &value(6, is, after)),
                    want,
                    "{before:?} {was} {after:?} {is}"
                );
            }
        }
    }
}

/// `records/briefs/138`, decided 2: every key of `programs.md`'s table, taken by the step's
/// one function in order, by what its value before says is shown, the count, the last
/// bytes and the counter kept as they are for every key.
#[test]
fn the_step_s_function_takes_the_period_s_keys_by_what_is_shown_and_keeps_the_rest_for_every_key() {
    let mut last = [0; 32];
    let mut value = KernelPart::START;
    let mut typed_so_far = 0;
    // (keys, what is shown after, the end after)
    let script: [(&[u8], [u8; 8], u64); 12] = [
        (b"abc", MENU_ON_COUNTER, 0),
        (b"w", MENU_ON_COUNTER, 0),
        (b"s", MENU_ON_EXIT, 0),
        (b"s", MENU_ON_EXIT, 0),
        (b"w", MENU_ON_COUNTER, 0),
        (b"\r", COUNTER_SHOWN, 0),
        (b"ws \n\rx", COUNTER_SHOWN, 0),
        (b"\x04\x04", MENU_ON_COUNTER, 0),
        (b"\n\x04 s", COUNTER_SHOWN, 0),
        (b"q\x04 ", MENU_ON_COUNTER, 0),
        (b"sws ", MENU_ON_EXIT, 1),
        (b"w", MENU_ON_COUNTER, 1),
    ];
    for (keys, shown, end) in script {
        value = value.next(&Input::of(keys).unwrap()).unwrap();
        last.copy_within(keys.len().., 0);
        last[32 - keys.len()..].copy_from_slice(keys);
        typed_so_far += keys.len();
        assert_eq!(
            value.encode(),
            by_hand_shown(
                value.counter().get(),
                u64::try_from(typed_so_far).unwrap(),
                last,
                end,
                shown
            ),
            "{keys:?}"
        );
    }
    assert_eq!(value.counter(), Counter::new(12));
    // The end key with the menu shown chooses exit wherever the mark is.
    let on_counter = KernelPart::START
        .next(&Input::of(b"\x04").unwrap())
        .unwrap();
    assert!(on_counter.end());
    assert_eq!(on_counter.shown(), Shown::Menu(Choice::FIRST));
}

/// The stage after the step is handed `slot` as its slot for the round, `to_take`, and a
/// stage of the part's length filled with the pattern.
fn stage_after(slot: &[u8], to_take: &ToTake) -> [u8; LEN] {
    let mut stage = [PATTERN; LEN];
    step(&[slot], to_take, &mut stage);
    stage
}

#[test]
fn the_step_takes_its_stage_s_period_s_input_and_writes_the_next_value_whole() {
    let mut draw = Draw(0xfeed_beef_dead_cafe);
    for before in some_values().into_iter().step_by(31) {
        for _ in 0..8 {
            let input = draw.input();
            let period = draw.next() % 1000 + 1;
            let to_take = ToTake {
                period: Tick::new(period),
                copies: copies_of(&input, period),
            };
            assert_eq!(
                stage_after(&before.encode(), &to_take),
                before.next(&input).unwrap().encode()
            );
            for fill in [0x00, 0xFF, 0x5A] {
                let mut stage = [fill; LEN];
                step(&[&before.encode()], &to_take, &mut stage);
                assert_eq!(stage, before.next(&input).unwrap().encode());
            }
        }
    }
}

#[test]
fn with_no_two_copies_of_its_stage_s_period_that_agree_the_stage_is_still_the_pattern() {
    let value = some_values()[50].encode();
    let input = Input::of(b"hello").unwrap();
    let other = Input::of(b"hellp").unwrap();
    let of = |input: &Input, period: u64| {
        InputCopy::new(input.count(), input.bytes(), Tick::new(period)).encode()
    };
    let none = [
        [of(&input, 8); 3],
        [of(&input, 9), of(&other, 9), [0; 32]],
        [of(&input, 9), [0xFF; 32], of(&other, 9)],
        [[PATTERN; 32]; 3],
    ];
    for copies in none {
        let to_take = ToTake {
            period: Tick::new(9),
            copies,
        };
        assert_eq!(
            stage_after(&value, &to_take),
            [PATTERN; LEN],
            "{copies:02x?}"
        );
    }
    let one_pair = ToTake {
        period: Tick::new(9),
        copies: [of(&input, 9), of(&other, 9), of(&input, 9)],
    };
    assert_ne!(stage_after(&value, &one_pair), [PATTERN; LEN]);
    assert_eq!(CopyId::ALL.len(), 3);
}

#[test]
fn from_bytes_that_are_not_a_value_or_the_largest_the_stage_is_still_the_pattern_throughout() {
    let to_take = ToTake {
        period: Tick::new(3),
        copies: copies_of(&Input::of(b"k").unwrap(), 3),
    };
    for slot in [[PATTERN; LEN], [0; LEN], [0xFF; LEN]] {
        assert_eq!(stage_after(&slot, &to_take), [PATTERN; LEN]);
    }
    let value = some_values()[9].encode();
    for at in 0..16 {
        let mut changed = value;
        changed[at] ^= 0x10;
        assert_eq!(stage_after(&changed, &to_take), [PATTERN; LEN], "{at}");
    }
    let largest = KernelPart::untyped(Counter::new(u64::MAX)).encode();
    assert_eq!(stage_after(&largest, &to_take), [PATTERN; LEN]);
}

#[test]
fn a_slot_or_a_stage_of_another_length_is_not_a_value_and_the_stage_is_not_written() {
    let to_take = ToTake {
        period: Tick::new(3),
        copies: copies_of(&Input::NONE, 3),
    };
    let mut bytes = [0; 2 * LEN];
    bytes[..LEN].copy_from_slice(&KernelPart::START.encode());
    bytes[LEN..].copy_from_slice(&KernelPart::START.encode());
    for len in (0..=2 * LEN).filter(|len| *len != LEN) {
        assert_eq!(
            stage_after(&bytes[..len], &to_take),
            [PATTERN; LEN],
            "{len}"
        );
        let mut stage = [PATTERN; 2 * LEN];
        step(&[&KernelPart::START.encode()], &to_take, &mut stage[..len]);
        assert_eq!(stage, [PATTERN; 2 * LEN], "{len}");
    }
}
