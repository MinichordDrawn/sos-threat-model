//! A period asked for as a number: the cautious shape, scaled. `records/briefs/103`,
//! decided 3: each kind's length is that build's cautious length times the asked period
//! over the cautious period, rounded down to a whole thousand counts, and the period is
//! their sum, so never longer than asked.
//!
//! [`scaled`] is a total `const fn` of the lengths and the asked period, in counts: it
//! gives lengths, or `None` where a kind would be no counts. [`PER_MILLISECOND`] turns the
//! asked number of milliseconds into counts. The reading, `asked`, refuses a number the
//! scaling gives no lengths for.

use crate::lengths::{Lengths, RATE};

/// How many counts the counter makes in a millisecond.
pub const PER_MILLISECOND: u64 = RATE / 1_000;

/// What each scaled length is rounded down to a whole number of: a thousand counts, a
/// tenth of a millisecond.
pub const ROUNDED_TO: u64 = 1_000;

/// The lengths of `shape` scaled to a period of `asked` counts: each kind's length times
/// `asked` over the period `shape` makes, rounded down to a whole [`ROUNDED_TO`] counts.
/// `None` where a kind would be no counts, or `shape` makes no period.
pub const fn scaled(shape: Lengths, asked: u64) -> Option<Lengths> {
    let Some(period) = shape.period() else {
        return None;
    };
    // Each kind in turn; a kind of no counts gives no lengths.
    let Some(input) = kind(shape.input, period, asked) else {
        return None;
    };
    let Some(first_look) = kind(shape.first_look, period, asked) else {
        return None;
    };
    let Some(program_first_look) = kind(shape.program_first_look, period, asked) else {
        return None;
    };
    let Some(work) = kind(shape.work, period, asked) else {
        return None;
    };
    let Some(program_work) = kind(shape.program_work, period, asked) else {
        return None;
    };
    let Some(out) = kind(shape.out, period, asked) else {
        return None;
    };
    let Some(second_look) = kind(shape.second_look, period, asked) else {
        return None;
    };
    let Some(program_second_look) = kind(shape.program_second_look, period, asked) else {
        return None;
    };
    let Some(vote) = kind(shape.vote, period, asked) else {
        return None;
    };
    let Some(record) = kind(shape.record, period, asked) else {
        return None;
    };
    let Some(repair) = kind(shape.repair, period, asked) else {
        return None;
    };
    Some(Lengths {
        input,
        first_look,
        program_first_look,
        work,
        program_work,
        out,
        second_look,
        program_second_look,
        vote,
        record,
        repair,
    })
}

/// One kind's `length` in a period of `period` counts, scaled to one of `asked`: `length`
/// times `asked` over `period`, rounded down to a whole [`ROUNDED_TO`], or `None` where that
/// is no counts or `period` is none.
///
/// The product is not made whole, since it may pass the counter's width: `asked` is
/// `period` times its quotient and a rest, so the scaled length is `length` times that
/// quotient, no more than `asked` where `length` is part of `period`, as a kind's length
/// is; and `length` times the rest, less than `period` times itself, over `period`. So
/// nothing overflows where `period` times itself is within the counter's width, as it is
/// for every preset, some millions of counts, which a test holds; and the answer is the exact
/// one rounded down. Where something would overflow it gives `None`, so it stays total.
const fn kind(length: u64, period: u64, asked: u64) -> Option<u64> {
    let (Some(whole), Some(rest)) = (asked.checked_div(period), asked.checked_rem(period)) else {
        return None;
    };
    let (Some(of_whole), Some(of_rest)) = (length.checked_mul(whole), length.checked_mul(rest))
    else {
        return None;
    };
    let Some(part) = of_rest.checked_div(period) else {
        return None;
    };
    let Some(exact) = of_whole.checked_add(part) else {
        return None;
    };
    let Some(thousands) = exact.checked_div(ROUNDED_TO) else {
        return None;
    };
    match thousands.checked_mul(ROUNDED_TO) {
        Some(0) | None => None,
        Some(scaled) => Some(scaled),
    }
}
