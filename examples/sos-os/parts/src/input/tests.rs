use super::*;

/// The byte form of a copy, written out here apart from the code: the count as a
/// little-endian word, the sixteen bytes, and the period as a little-endian word, last.
fn by_hand(count: u64, bytes: [u8; 16], period: u64) -> [u8; 32] {
    let mut form = [0; 32];
    form[..8].copy_from_slice(&count.to_le_bytes());
    form[8..24].copy_from_slice(&bytes);
    form[24..].copy_from_slice(&period.to_le_bytes());
    form
}

/// Whether `form` is a copy, by the page's words, apart from the code: a count of sixteen
/// at most, and every byte past the count zero.
fn is_a_copy(form: &[u8; 32]) -> bool {
    let count = u64::from_le_bytes(form[..8].try_into().unwrap());
    count <= 16
        && form[8 + usize::try_from(count).unwrap()..24]
            .iter()
            .all(|byte| *byte == 0)
}

/// Some runs of sixteen typed bytes: none zero, all ones, rising, and the end key among
/// zeros.
fn some_typed() -> [[u8; 16]; 4] {
    let mut rising = [0; 16];
    for (byte, value) in rising.iter_mut().zip(1..) {
        *byte = value;
    }
    let mut end = [0; 16];
    end[3] = 0x04;
    [[0xA5; 16], [0xFF; 16], rising, end]
}

/// Some periods: boot's, the first that runs, a large one and the largest.
const SOME_PERIODS: [u64; 4] = [0, 1, 0x0102_0304_0506_0708, u64::MAX];

#[test]
fn every_count_from_none_to_sixteen_is_a_count_and_none_above_it_is() {
    for count in 0..=16 {
        assert_eq!(Count::new(count).map(Count::get), Some(count), "{count}");
    }
    for count in (17..=1000).chain([usize::MAX, usize::MAX / 2, 1 << 40]) {
        assert_eq!(Count::new(count), None, "{count}");
    }
    assert!(Count::all().map(Count::get).eq(0..=16));
    assert_eq!(Count::ZERO.get(), 0);
}

#[test]
fn a_copy_is_its_count_as_a_word_then_its_sixteen_bytes_then_its_period_last() {
    assert_eq!((TYPED, COUNT_LEN, INPUT_LEN, COPIES), (16, 8, 32, 3));
    for typed in some_typed() {
        for count in Count::all() {
            for period in SOME_PERIODS {
                let copy = InputCopy::new(count, &typed, Tick::new(period));
                let mut kept = [0; 16];
                kept[..count.get()].copy_from_slice(&typed[..count.get()]);
                assert_eq!(
                    copy.encode(),
                    by_hand(u64::try_from(count.get()).unwrap(), kept, period),
                    "{count:?} {period}"
                );
                assert_eq!(copy.count(), count);
                assert_eq!(copy.bytes(), &kept);
                assert!(copy.typed().eq(&typed[..count.get()]));
                assert_eq!(copy.period(), Tick::new(period));
            }
        }
    }
}

#[test]
fn a_copy_of_every_count_reads_back_as_itself() {
    for typed in some_typed() {
        for count in Count::all() {
            for period in SOME_PERIODS {
                let copy = InputCopy::new(count, &typed, Tick::new(period));
                assert_eq!(
                    InputCopy::decode(&copy.encode()),
                    Some(copy),
                    "{count:?} {period}"
                );
            }
        }
    }
}

#[test]
fn boot_s_copy_is_count_zero_zeros_and_period_0_and_all_its_bytes_are_zero() {
    assert_eq!(InputCopy::BOOT.encode(), [0; 32]);
    assert_eq!(InputCopy::BOOT.count(), Count::ZERO);
    assert_eq!(InputCopy::BOOT.typed().len(), 0);
    assert_eq!(InputCopy::BOOT.period(), Tick::BOOT);
    assert_eq!(InputCopy::decode(&[0; 32]), Some(InputCopy::BOOT));
}

#[test]
fn a_wrong_byte_at_every_place_of_a_copy_of_every_count_is_no_copy_or_reads_as_what_it_holds() {
    let typed = some_typed()[2];
    let (mut copies, mut none) = (0, 0);
    for count in Count::all() {
        let form = InputCopy::new(count, &typed, Tick::new(7)).encode();
        for place in 0..32 {
            for turn in 1..=255_u8 {
                let mut changed = form;
                changed[place] ^= turn;
                match InputCopy::decode(&changed) {
                    Some(copy) => {
                        assert!(is_a_copy(&changed), "{count:?} {place} {turn}");
                        assert_eq!(copy.encode(), changed, "{count:?} {place} {turn}");
                        copies += 1;
                    }
                    None => {
                        assert!(!is_a_copy(&changed), "{count:?} {place} {turn}");
                        none += 1;
                    }
                }
            }
        }
    }
    // Every change is one of the two, and both are met: a byte past the count, or a count
    // above sixteen, is no copy; a byte of the bytes held or of the period is another copy.
    assert_eq!(copies + none, 17 * 32 * 255);
    assert!(copies > 0 && none > 0);
}

#[test]
fn a_byte_past_the_count_that_is_not_zero_and_a_count_above_sixteen_are_each_no_copy() {
    for count in 0..16_u64 {
        for place in usize::try_from(count).unwrap()..16 {
            let mut bytes = [0; 16];
            bytes[place] = 1;
            assert_eq!(
                InputCopy::decode(&by_hand(count, bytes, 3)),
                None,
                "{count} {place}"
            );
        }
    }
    for count in [17, 18, 255, 256, 1 << 32, u64::MAX] {
        assert_eq!(
            InputCopy::decode(&by_hand(count, [0; 16], 3)),
            None,
            "{count}"
        );
    }
}

#[test]
fn bytes_drawn_read_as_a_copy_exactly_where_the_page_says_they_are_one() {
    // A small generator, apart from the code: drawn bytes, and drawn with the count kept
    // low and the bytes past it zero most of the time, so both answers are met often.
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let (mut copies, mut none) = (0, 0);
    for draw in 0..200_000 {
        let mut form = [0_u8; 32];
        for byte in &mut form {
            *byte = next().to_le_bytes()[0];
        }
        if draw % 2 == 0 {
            let count = next() % 17;
            form[..8].copy_from_slice(&count.to_le_bytes());
            if draw % 4 == 0 {
                for byte in &mut form[8 + usize::try_from(count).unwrap()..24] {
                    *byte = 0;
                }
            }
        }
        match InputCopy::decode(&form) {
            Some(copy) => {
                assert!(is_a_copy(&form), "{form:?}");
                assert_eq!(copy.encode(), form);
                assert_eq!(copy.typed().len(), copy.count().get());
                copies += 1;
            }
            None => {
                assert!(!is_a_copy(&form), "{form:?}");
                none += 1;
            }
        }
    }
    assert!(copies > 40_000 && none > 40_000, "{copies} {none}");
}

#[test]
fn an_input_keeps_the_bytes_up_to_its_count_and_zeros_past_it_and_a_copy_holds_one() {
    for typed in some_typed() {
        for count in Count::all() {
            let input = Input::new(count, &typed);
            let mut kept = [0; 16];
            kept[..count.get()].copy_from_slice(&typed[..count.get()]);
            assert_eq!(input.bytes(), &kept);
            assert_eq!(input.count(), count);
            assert!(input.typed().eq(&typed[..count.get()]));
            assert_eq!(input.typed().len(), count.get());
            assert_eq!(Input::of(&typed[..count.get()]), Some(input));
            let copy = InputCopy::new(count, &typed, Tick::new(9));
            assert_eq!(copy.input(), input);
        }
    }
    assert_eq!(Input::of(&[1; 17]), None);
    assert_eq!(Input::of(&[]), Some(Input::NONE));
    assert_eq!(InputCopy::BOOT.input(), Input::NONE);
    assert_eq!(Input::NONE.bytes(), &[0; 16]);
}

#[test]
fn the_end_key_is_04() {
    assert_eq!(END_KEY, 0x04);
}

#[test]
fn the_three_copies_are_in_the_order_the_drain_writes_them_and_the_third_is_read_first() {
    assert_eq!(CopyId::ALL, [CopyId::First, CopyId::Second, CopyId::Third]);
    for (at, copy) in CopyId::ALL.into_iter().enumerate() {
        assert_eq!(copy.index(), at);
        assert_eq!(CopyId::from_index(at), Some(copy));
    }
    assert_eq!(CopyId::from_index(3), None);
    assert_eq!(CopyId::LAST, CopyId::Third);
    assert_eq!(DEVICE, Hart::H0);
}
