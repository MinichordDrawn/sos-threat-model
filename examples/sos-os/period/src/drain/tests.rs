extern crate alloc;

use super::*;
use crate::plain::{now, refused_at_every_count, Plain, Stop};
use crate::{run_piece, Did, End, Piece};
use alloc::vec::Vec;
use sos_parts::map::Writer;

/// Bytes the plain store's way in leaves past what it answers, unless told otherwise: no
/// byte a drain may keep.
const LEFT: [u8; TYPED] = [0xC3; TYPED];

/// Some typed bytes, rising, every one not zero.
fn typed() -> [u8; TYPED] {
    let mut bytes = [0; TYPED];
    for (byte, value) in bytes.iter_mut().zip(0x41..) {
        *byte = value;
    }
    bytes
}

/// The copy a drain in period `period` answered `count` of `bytes` writes, worked out here
/// apart from the code: the bytes up to the count, zeros past it, the period last.
fn want(count: usize, bytes: [u8; TYPED], period: u64) -> [u8; INPUT_LEN] {
    let mut form = [0; INPUT_LEN];
    form[..8].copy_from_slice(&u64::try_from(count).unwrap().to_le_bytes());
    form[8..8 + count].copy_from_slice(&bytes[..count]);
    form[24..].copy_from_slice(&period.to_le_bytes());
    form
}

/// Runs the drain over `store` in period `period`, and gives back what it did and how it
/// ended.
fn drain(store: &mut Plain, period: u64) -> (Drained, End<Stop>) {
    let ran = run_piece(store, now(period), Piece::Drain);
    let Did::Drain(drained) = ran.did else {
        unreachable!("a drain gives back what it drained");
    };
    (drained, ran.end)
}

/// The three copies as the store holds them.
fn copies(store: &Plain) -> [Vec<u8>; 3] {
    CopyId::ALL.map(|one| store.read(Name::Input(one)).unwrap().to_vec())
}

#[test]
fn a_drain_whose_third_copy_is_not_of_this_period_asks_once_and_writes_the_three_in_order() {
    let mut store = Plain::boot().answering(5, typed());
    let (drained, end) = drain(&mut store, 1);
    assert_eq!(end, End::Ends);
    assert_eq!(
        drained,
        Drained {
            made: Some(false),
            answered: Some(5),
        }
    );
    assert_eq!(store.ins(), 1);
    let by = Writer::Kernel(Hart::H0);
    assert!(store
        .writes()
        .eq(CopyId::ALL.map(|one| (by, Name::Input(one)))));
    for copy in copies(&store) {
        assert_eq!(copy, want(5, typed(), 1));
    }
}

#[test]
fn every_count_from_none_to_sixteen_is_written_with_zeros_past_it_whatever_the_way_in_left() {
    for count in 0..=TYPED {
        let mut store = Plain::boot().answering(count, LEFT);
        let (drained, end) = drain(&mut store, 4);
        assert_eq!((drained.answered, end), (Some(count), End::Ends), "{count}");
        for copy in copies(&store) {
            assert_eq!(copy, want(count, LEFT, 4), "{count}");
        }
    }
}

#[test]
fn an_answer_of_more_than_was_asked_stops_the_drain_before_any_copy_is_written() {
    for answered in [TYPED + 1, TYPED + 2, 255, 1 << 40, usize::MAX] {
        let mut store = Plain::boot().answering(answered, typed());
        let before = copies(&store);
        let (drained, end) = drain(&mut store, 2);
        assert_eq!(
            end,
            End::Stopped(Stop::Fault(Fault::AnsweredMore { answered })),
            "{answered}"
        );
        assert_eq!(drained.answered, Some(answered));
        assert_eq!(store.writes().count(), 0, "{answered}");
        assert_eq!(copies(&store), before);
    }
}

#[test]
fn a_drain_whose_third_copy_is_of_this_period_does_nothing_and_asks_nothing() {
    let mut store = Plain::boot().answering(3, typed());
    let third = InputCopy::new(Count::ZERO, &[0; TYPED], Tick::new(6)).encode();
    store.put(Name::Input(CopyId::Third), &third);
    let before = copies(&store);
    let (drained, end) = drain(&mut store, 6);
    assert_eq!(end, End::Ends);
    assert_eq!(
        drained,
        Drained {
            made: Some(true),
            answered: None,
        }
    );
    assert_eq!((store.ins(), store.writes().count()), (0, 0));
    assert_eq!(copies(&store), before);
}

#[test]
fn a_third_copy_of_another_period_or_no_copy_or_not_there_is_drained_over() {
    let of = |period| InputCopy::new(Count::ZERO, &[0; TYPED], Tick::new(period)).encode();
    let mut no_copy = of(6);
    no_copy[0] = 17;
    let mut past_its_count = of(6);
    past_its_count[8] = 1;
    for third in [of(5), of(7), of(0), no_copy, past_its_count] {
        let mut store = Plain::boot();
        store.put(Name::Input(CopyId::Third), &third);
        let mut store = store.answering(2, typed());
        let (drained, _) = drain(&mut store, 6);
        assert_eq!(drained.made, Some(false), "{third:?}");
        assert_eq!(store.ins(), 1);
        assert_eq!(
            copies(&store),
            [0, 1, 2].map(|_| want(2, typed(), 6).to_vec())
        );
    }
    let mut store = Plain::boot()
        .not_there(Name::Input(CopyId::Third))
        .answering(1, typed());
    let (drained, _) = drain(&mut store, 6);
    assert_eq!(drained.made, Some(false));
    assert_eq!(store.writes().count(), 3);
}

#[test]
fn a_drain_begun_again_in_its_period_after_it_was_made_whole_does_nothing() {
    let mut store = Plain::boot().answering(4, typed());
    let (_, end) = drain(&mut store, 3);
    assert_eq!(end, End::Ends);
    let mut again = store.refusing_after(None).answering(9, LEFT);
    let (drained, _) = drain(&mut again, 3);
    assert_eq!(drained.made, Some(true));
    assert_eq!((again.ins(), again.writes().count()), (0, 0));
    for copy in copies(&again) {
        assert_eq!(copy, want(4, typed(), 3));
    }
}

#[test]
fn a_drain_cut_after_each_count_of_its_writes_has_made_the_first_so_many_in_order() {
    let before = Plain::boot().answering(7, typed());
    let writes = refused_at_every_count(&before, |store| {
        let ran = run_piece(store, now(2), Piece::Drain);
        match ran.end {
            End::Stopped(stop) => Err(stop),
            End::GoesOn | End::Ends => Ok(()),
        }
    });
    assert_eq!(writes, 3);
}

#[test]
fn the_rule_of_once_reads_a_copy_of_this_period_alone_as_made() {
    let of =
        |period| Out::There(InputCopy::new(Count::ZERO, &[0; TYPED], Tick::new(period)).encode());
    assert!(made(Tick::new(4), &of(4)));
    assert!(!made(Tick::new(4), &of(3)));
    assert!(!made(Tick::new(4), &of(5)));
    assert!(!made(Tick::new(4), &Out::NotThere));
    let mut no_copy = InputCopy::new(Count::ZERO, &[0; TYPED], Tick::new(4)).encode();
    no_copy[1] = 1;
    assert!(!made(Tick::new(4), &Out::There(no_copy)));
}
