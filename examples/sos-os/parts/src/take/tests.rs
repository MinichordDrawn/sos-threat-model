use super::*;
use crate::input::{Count, TYPED};

/// What one copy can be, for the taking: no copy at all; a copy of another period; or a copy
/// of the period taken in, holding one input or another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// Bytes that are no copy.
    NoCopy,
    /// A copy of the period before, holding the first input.
    Before,
    /// A copy of the period before, holding another input.
    BeforeOther,
    /// A copy of the period after, holding the first input.
    After,
    /// A copy of the period, holding the first input.
    This,
    /// A copy of the period, holding another input.
    ThisOther,
}

const KINDS: [Kind; 6] = [
    Kind::NoCopy,
    Kind::Before,
    Kind::BeforeOther,
    Kind::After,
    Kind::This,
    Kind::ThisOther,
];

/// The period taken in, in these tests.
const NOW: u64 = 41;

/// The first input, and another that differs from it in one byte.
fn inputs() -> (Input, Input) {
    let one = Input::of(b"ab\x04d").unwrap();
    let other = Input::of(b"ab\x04e").unwrap();
    (one, other)
}

/// The bytes of a copy of `kind`.
fn bytes(kind: Kind) -> [u8; INPUT_LEN] {
    let (one, other) = inputs();
    let copy = |input: Input, period: u64| {
        InputCopy::new(input.count(), input.bytes(), Tick::new(period)).encode()
    };
    match kind {
        // A count of seventeen: no copy, whatever else it holds.
        Kind::NoCopy => {
            let mut bytes = copy(one, NOW);
            bytes[0] = 17;
            bytes
        }
        Kind::Before => copy(one, NOW - 1),
        Kind::BeforeOther => copy(other, NOW - 1),
        Kind::After => copy(one, NOW + 1),
        Kind::This => copy(one, NOW),
        Kind::ThisOther => copy(other, NOW),
    }
}

/// What the page says is taken, written out here apart from the code: the first pair in the
/// order (0, 1), (0, 2), (1, 2) of which both are of this period and alike.
fn by_the_page(kinds: [Kind; 3]) -> Option<Input> {
    let (one, other) = inputs();
    for (a, b) in [(0, 1), (0, 2), (1, 2)] {
        match (kinds[a], kinds[b]) {
            (Kind::This, Kind::This) => return Some(one),
            (Kind::ThisOther, Kind::ThisOther) => return Some(other),
            _ => {}
        }
    }
    None
}

#[test]
fn every_way_three_copies_can_each_be_none_of_another_period_or_of_this_one_alike_or_not_is_taken_as_the_page_says(
) {
    let (mut taken, mut nothing) = (0, 0);
    for a in KINDS {
        for b in KINDS {
            for c in KINDS {
                let kinds = [a, b, c];
                let got = take(Tick::new(NOW), &kinds.map(bytes));
                assert_eq!(got, by_the_page(kinds), "{kinds:?}");
                match got {
                    Some(_) => taken += 1,
                    None => nothing += 1,
                }
            }
        }
    }
    assert_eq!(taken + nothing, 216);
    assert!(taken > 0 && nothing > 0);
}

#[test]
fn the_first_pair_in_order_is_taken_where_two_pairs_agree_on_two_inputs() {
    let (one, other) = inputs();
    // (0, 1) agree on one, (1, 2) cannot both agree with a different third: only (0, 2) and
    // (1, 2) can be met past a first pair that does not agree.
    let copies = [Kind::This, Kind::ThisOther, Kind::This].map(bytes);
    assert_eq!(take(Tick::new(NOW), &copies), Some(one));
    let copies = [Kind::ThisOther, Kind::This, Kind::This].map(bytes);
    assert_eq!(take(Tick::new(NOW), &copies), Some(one));
    let copies = [Kind::ThisOther, Kind::ThisOther, Kind::This].map(bytes);
    assert_eq!(take(Tick::new(NOW), &copies), Some(other));
    assert_eq!(
        PAIRS.map(|(a, b)| (a.index(), b.index())),
        [(0, 1), (0, 2), (1, 2)]
    );
}

#[test]
fn two_copies_alike_of_another_period_are_never_taken_in_this_one() {
    for kind in [Kind::Before, Kind::After] {
        let copies = [kind, kind, kind].map(bytes);
        assert_eq!(take(Tick::new(NOW), &copies), None, "{kind:?}");
    }
    // The same three, taken in the period they are of, are.
    let copies = [Kind::Before; 3].map(bytes);
    assert_eq!(take(Tick::new(NOW - 1), &copies), Some(inputs().0));
}

#[test]
fn three_copies_alike_of_every_count_give_that_input_and_one_byte_changed_in_any_one_still_gives_it(
) {
    let mut typed = [0; TYPED];
    for (byte, value) in typed.iter_mut().zip(0x30..) {
        *byte = value;
    }
    for count in Count::all() {
        let input = Input::new(count, &typed);
        let copy = InputCopy::new(count, &typed, Tick::new(NOW)).encode();
        assert_eq!(take(Tick::new(NOW), &[copy; 3]), Some(input), "{count:?}");
        for which in 0..3 {
            for place in 0..INPUT_LEN {
                let mut copies = [copy; 3];
                copies[which][place] ^= 0x01;
                assert_eq!(
                    take(Tick::new(NOW), &copies),
                    Some(input),
                    "{count:?} {which} {place}"
                );
            }
        }
    }
}

#[test]
fn the_period_is_compared_whole_and_a_copy_of_a_period_one_byte_apart_is_not_taken() {
    let (one, _) = inputs();
    for turn in 0..8 {
        let period = NOW ^ (1 << (8 * turn));
        let copy = InputCopy::new(one.count(), one.bytes(), Tick::new(period)).encode();
        assert_eq!(take(Tick::new(NOW), &[copy; 3]), None, "{turn}");
    }
    for period in [0, 1, u64::MAX] {
        let copy = InputCopy::new(one.count(), one.bytes(), Tick::new(period)).encode();
        assert_eq!(take(Tick::new(period), &[copy; 3]), Some(one), "{period}");
    }
}
