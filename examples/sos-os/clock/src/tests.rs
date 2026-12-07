//! The tests of where a reading is in time: each build's clock held to its lengths and to
//! `period`'s slices, every count of a period in one slice, and periods, slices and their
//! edges at readings spread over the whole counter, by this build's clock and by clocks of
//! lengths made here; and what each slice is for and what each hart runs in it, held to
//! `period`'s slices.

extern crate alloc;

use super::*;
use alloc::format;
use alloc::vec::Vec;
use sos_period::{slices, SliceFor};
use sos_types::Hart;

/// How many slices the table of `programs.md`, "A period, with a program", has, with today's
/// one row, four harts and one program.
const FOURTEEN: u64 = 14;

/// Lengths made here, each kind's its own and none a round number, and none dividing
/// another: so a clock that cut a period into equal slices, or gave one kind another's
/// length, would not be this one.
const ODD: Lengths = Lengths {
    input: 8_009,
    first_look: 7_919,
    program_first_look: 9_007,
    work: 1_009,
    program_work: 1_013,
    out: 6_007,
    second_look: 2_003,
    program_second_look: 2_011,
    vote: 3_001,
    record: 4_007,
    repair: 5_003,
};

/// The clock of [`ODD`].
fn odd() -> Clock {
    Clock::of(ODD).unwrap()
}

/// The clocks the tests hold: each build's, and one of lengths made here.
fn clocks() -> [Clock; 3] {
    [OPTIMISED, UNOPTIMISED, odd()]
}

/// How long a period lasts, by this build's clock.
fn len() -> u64 {
    THIS_BUILD.period_len()
}

/// The slice at place `k` of a period.
fn nth(k: u64) -> Slice {
    Slice::every().nth(usize::try_from(k).unwrap()).unwrap()
}

/// The first reading of slice `k` of `period`, by `clock`.
fn first_by(clock: &Clock, period: u64, k: u64) -> u64 {
    period * clock.period_len() + clock.start(nth(k))
}

/// The reading at which slice `k` of `period` ends, by `clock`.
fn end_by(clock: &Clock, period: u64, k: u64) -> u64 {
    period * clock.period_len() + clock.end(nth(k))
}

/// The first reading of slice `k` of `period`, by this build's clock.
fn first(period: u64, k: u64) -> u64 {
    first_by(&THIS_BUILD, period, k)
}

/// The reading at which slice `k` of `period` ends, by this build's clock.
fn end(period: u64, k: u64) -> u64 {
    end_by(&THIS_BUILD, period, k)
}

/// Where the counter's reading `count` is in time: the clock's `at`, handed the reading the
/// counter's read would make of it. The tests hold the clock at numbers.
fn at(count: u64) -> When {
    super::at(Reading::from_counter(count))
}

/// The edge after the counter's reading `count`: the clock's `start_after`.
fn start_after(count: u64) -> EdgeAt {
    super::start_after(Reading::from_counter(count))
}

/// How far the counter's reading `count` is past its slice's start: the clock's
/// `past_start`.
fn past_start(count: u64) -> u64 {
    super::past_start(Reading::from_counter(count))
}

/// Each clock's table is held to its lengths: in `period`'s order, each slice is the slice
/// for what `period` gives at its place, it starts where the one before ends, the first at
/// the period's start and the last ending at its end, and it is as long as its kind; and
/// the period is as long as its slices together.
#[test]
fn every_slice_of_a_clock_is_as_long_as_its_kind_in_period_s_order_and_a_period_as_all_of_them() {
    for clock in clocks() {
        let lengths = clock.lengths();
        let mut at = 0;
        let mut every = 0;
        for (slice, is) in Slice::every().zip(slices()) {
            assert_eq!(slice.is(), is, "{clock:?}");
            assert_eq!(clock.start(slice), at, "{slice:?} of {clock:?}");
            assert_eq!(
                clock.end(slice) - clock.start(slice),
                kind(&lengths, is),
                "{slice:?}"
            );
            at = clock.end(slice);
            every += 1;
        }
        assert_eq!(every, SLICES);
        assert_eq!(at, clock.period_len(), "{clock:?}");
        let sum: u64 = slices().map(|is| kind(&lengths, is)).sum();
        assert_eq!(clock.period_len(), sum, "{clock:?}");
        assert_eq!(lengths.period(), Some(sum), "{clock:?}");
    }
}

/// The length of the kind of slice `is` is, in `lengths`, said here, by the field that
/// names that kind, and apart from the crate's own saying, `Lengths::at_place`, which the
/// tests hold to it.
fn kind(lengths: &Lengths, is: SliceFor) -> u64 {
    match is {
        SliceFor::In => lengths.input,
        SliceFor::FirstLook => lengths.first_look,
        SliceFor::ProgramFirstLook => lengths.program_first_look,
        SliceFor::Work(_) => lengths.work,
        SliceFor::ProgramWork => lengths.program_work,
        SliceFor::Out => lengths.out,
        SliceFor::SecondLook => lengths.second_look,
        SliceFor::ProgramSecondLook => lengths.program_second_look,
        SliceFor::Vote => lengths.vote,
        SliceFor::Record => lengths.record,
        SliceFor::Repair(_) => lengths.repair,
    }
}

/// The crate's one saying of which kind lies at which place, `Lengths::at_place`, is held
/// to `period`'s own order of slices: at every place, of lengths whose kinds all differ, it
/// gives the length of the field that names the kind `period` gives there, and past the
/// last place none. So two kinds swapped in it do not pass (`records/briefs/103`, decided
/// 7), and nor would a second saying that agreed with it.
#[test]
fn each_place_of_a_period_lasts_the_length_of_the_kind_period_s_own_order_gives_there() {
    for lengths in [
        ODD,
        CAUTIOUS.lengths.optimised,
        CAUTIOUS.lengths.unoptimised,
    ] {
        let mut places = 0;
        for (place, is) in slices().enumerate() {
            assert_eq!(
                lengths.at_place(place),
                kind(&lengths, is),
                "{place} {is:?}"
            );
            places += 1;
        }
        assert_eq!(places, sos_period::SLICES);
        assert_eq!(lengths.at_place(places), 0);
        assert_eq!(lengths.at_place(usize::MAX), 0);
    }
    let kinds = [
        ODD.input,
        ODD.first_look,
        ODD.program_first_look,
        ODD.work,
        ODD.program_work,
        ODD.out,
        ODD.second_look,
        ODD.program_second_look,
        ODD.vote,
        ODD.record,
        ODD.repair,
    ];
    for (k, one) in kinds.iter().enumerate() {
        assert!(!kinds[k + 1..].contains(one), "ODD's kinds must all differ");
    }
}

/// The presets are the cautious and the fast, in that order, and their lengths are these,
/// count for count, each build's: this test is where every length and every period is said
/// a second time, to hold the presets to them (`records/briefs/145`, decided 4 and 5, and
/// `147`, decided 1). The tests below hold each cautious length to the figures it was worked
/// out from, and the fast lengths to the second host's figures they were measured to hold
/// over.
#[test]
fn the_presets_are_the_cautious_and_the_fast_and_their_lengths_and_periods_are_these() {
    assert_eq!(PRESETS, [CAUTIOUS, FAST]);
    assert_eq!(CAUTIOUS.name, "cautious");
    assert_eq!(FAST.name, "fast");
    assert_eq!(
        CAUTIOUS.lengths.optimised,
        Lengths {
            input: 120_000,
            first_look: 550_000,
            program_first_look: 380_000,
            work: 350_000,
            program_work: 190_000,
            out: 330_000,
            second_look: 120_000,
            program_second_look: 130_000,
            vote: 290_000,
            record: 120_000,
            repair: 480_000,
        }
    );
    assert_eq!(
        CAUTIOUS.lengths.unoptimised,
        Lengths {
            input: 460_000,
            first_look: 1_260_000,
            program_first_look: 1_160_000,
            work: 1_480_000,
            program_work: 720_000,
            out: 680_000,
            second_look: 330_000,
            program_second_look: 410_000,
            vote: 1_340_000,
            record: 410_000,
            repair: 1_220_000,
        }
    );
    assert_eq!(
        FAST.lengths.optimised,
        Lengths {
            input: 33_000,
            first_look: 169_000,
            program_first_look: 169_000,
            work: 95_000,
            program_work: 95_000,
            out: 220_000,
            second_look: 37_000,
            program_second_look: 52_000,
            vote: 52_000,
            record: 27_000,
            repair: 120_000,
        }
    );
    assert_eq!(FAST.lengths.unoptimised, CAUTIOUS.lengths.unoptimised);
    assert_eq!(CAUTIOUS.lengths.optimised.period(), Some(4_500_000));
    assert_eq!(CAUTIOUS.lengths.unoptimised.period(), Some(13_130_000));
    assert_eq!(FAST.lengths.optimised.period(), Some(1_429_000));
    assert_eq!(FAST.lengths.unoptimised.period(), Some(13_130_000));
}

/// What a measure saw of one kind of slice, in counts: its longest entry, from the edge's
/// reading to the entry's end, and its latest trap, the edge's reading past its slice's
/// start. The latest trap is taken kind-wise: the latest of every row of that kind in the
/// measure's table, H0's and the members', both halves, in the periods the length is made
/// from, not only of the row the longest entry is in.
type Seen = (u64, u64);

/// The rule of the cautious lengths: the longest entry and the latest trap, added, doubled
/// and rounded up to ten thousand counts.
fn by_the_rule((longest, latest): Seen) -> u64 {
    (2 * (longest + latest)).div_ceil(10_000) * 10_000
}

/// A cautious length: the rule's of the longest its kind was seen to take in any measure of
/// it on the first host (`records/briefs/145`, decided 2), the rule taken of each measure
/// apart and the largest of them (`records/briefs/147`, decided 5): the rule's of `before`,
/// `records/briefs/87`'s or `125`'s where the kind was measured then, and of `now`, brief
/// 145's, the larger. An earlier measure's longest entry is not added to a later measure's
/// latest trap. So nothing measured before gets shorter.
fn cautious(before: Option<Seen>, now: Seen) -> u64 {
    let now = by_the_rule(now);
    before.map_or(now, |before| by_the_rule(before).max(now))
}

/// The rule rounds up to ten thousand counts, and a cautious length is the larger of each
/// measure's rule apart: of an earlier longest entry and a later latest trap it makes
/// nothing.
#[test]
fn the_rule_adds_the_latest_trap_and_rounds_up_and_takes_each_measure_apart() {
    assert_eq!(by_the_rule((142_747, 20_313)), 330_000);
    assert_eq!(by_the_rule((5_000, 0)), 10_000);
    assert_eq!(by_the_rule((5_001, 0)), 20_000);
    assert_eq!(cautious(Some((5_001, 0)), (5_000, 0)), 20_000);
    assert_eq!(cautious(Some((5_000, 0)), (5_001, 0)), 20_000);
    assert_eq!(cautious(None, (5_000, 0)), 10_000);
    // Apart, 10,000 and 10,000; the earlier longest with the later trap would be 20,000.
    assert_eq!(cautious(Some((4_000, 1_000)), (1_000, 4_000)), 10_000);
}

/// Each cautious length is the rule's of its measure's figures on the first host, old or
/// new, whichever gave it, the larger (`records/briefs/145`, decided 2, 4 and 5): brief 87's
/// for the kernel's kinds, with the latest trap of any slice, brief 125's for the drain and
/// the send, and brief 145's for every kind, its latest trap taken kind-wise over both
/// periods. The program's first look is twice the rule's of its longer half on a member's
/// hart, with the kind's latest trap, no less than H0's whole (decided 3).
#[test]
fn each_cautious_length_is_the_rule_s_of_the_longest_its_kind_was_seen_to_take_on_the_first_host() {
    let o = CAUTIOUS.lengths.optimised;
    assert_eq!(o.input, cautious(Some((32_330, 21_493)), (37_178, 21_043)));
    assert_eq!(
        o.first_look,
        cautious(Some((246_002, 25_885)), (210_285, 24_053))
    );
    assert_eq!(o.program_first_look, 2 * cautious(None, (72_970, 21_779)));
    assert!(cautious(None, (65_070, 21_779)) <= o.program_first_look);
    assert_eq!(o.work, cautious(Some((125_335, 25_885)), (151_229, 22_473)));
    assert_eq!(o.program_work, cautious(None, (68_589, 22_352)));
    assert_eq!(o.out, cautious(Some((142_747, 20_313)), (100_639, 20_781)));
    assert_eq!(
        o.second_look,
        cautious(Some((32_051, 25_885)), (35_383, 22_344))
    );
    assert_eq!(o.program_second_look, cautious(None, (40_734, 21_963)));
    assert_eq!(o.vote, cautious(Some((55_637, 25_885)), (123_032, 21_696)));
    assert_eq!(o.record, cautious(Some((15_292, 25_885)), (33_355, 21_678)));
    assert_eq!(
        o.repair,
        cautious(Some((165_639, 25_885)), (210_562, 26_704))
    );

    let u = CAUTIOUS.lengths.unoptimised;
    assert_eq!(
        u.input,
        cautious(Some((115_565, 20_522)), (204_416, 23_449))
    );
    assert_eq!(
        u.first_look,
        cautious(Some((399_942, 36_536)), (606_549, 22_392))
    );
    assert_eq!(u.program_first_look, 2 * cautious(None, (263_324, 22_101)));
    assert!(cautious(None, (243_745, 22_101)) <= u.program_first_look);
    assert_eq!(u.work, cautious(Some((353_516, 36_536)), (714_130, 25_193)));
    assert_eq!(u.program_work, cautious(None, (335_783, 21_995)));
    assert_eq!(u.out, cautious(Some((195_705, 22_102)), (315_806, 22_336)));
    assert_eq!(
        u.second_look,
        cautious(Some((84_896, 36_536)), (134_876, 25_189))
    );
    assert_eq!(u.program_second_look, cautious(None, (179_621, 23_627)));
    assert_eq!(u.vote, cautious(Some((137_184, 36_536)), (643_920, 22_120)));
    assert_eq!(
        u.record,
        cautious(Some((35_964, 36_536)), (182_577, 22_098))
    );
    assert_eq!(
        u.repair,
        cautious(Some((346_750, 36_536)), (583_113, 22_525))
    );
}

/// Each kind's length of `lengths`, in the order of its fields.
fn each_kind(lengths: Lengths) -> [u64; 11] {
    [
        lengths.input,
        lengths.first_look,
        lengths.program_first_look,
        lengths.work,
        lengths.program_work,
        lengths.out,
        lengths.second_look,
        lengths.program_second_look,
        lengths.vote,
        lengths.record,
        lengths.repair,
    ]
}

/// The fast preset's optimised lengths are no rule's: they were measured to hold on the
/// second host (`records/briefs/147`, decided 1 and 2). None of them is longer than the
/// cautious preset's of its kind, and its unoptimised lengths are the cautious ones
/// (decided 4).
#[test]
fn no_fast_length_is_longer_than_the_cautious_and_its_unoptimised_lengths_are_the_cautious() {
    let fast = each_kind(FAST.lengths.optimised);
    let cautious = each_kind(CAUTIOUS.lengths.optimised);
    for (fast, cautious) in fast.into_iter().zip(cautious) {
        assert!(fast <= cautious, "{fast} {cautious}");
    }
    assert_eq!(FAST.lengths.unoptimised, CAUTIOUS.lengths.unoptimised);
}

/// Every fast length in the optimised build but the repair's is no less than its kind's
/// longest entry and latest trap, added, of the second host's periods after a hart's first,
/// the latest trap taken kind-wise over every row of the kind (`records/briefs/147`, decided
/// 4; the second host's optimised table in the crate's README). The program's first look is
/// held whole, and each half to the longer half's figures. The repair's is less: 120,000
/// against 138,650 and 9,120, 147,770, the longest of 3,000 entries, on a member's hart;
/// and it held.
#[test]
fn every_fast_length_but_the_repair_s_is_no_less_than_its_kind_s_longest_entry_and_latest_trap_on_the_second_host(
) {
    let f = FAST.lengths.optimised;
    let holds = |length: u64, (longest, latest): Seen| {
        assert!(longest + latest <= length, "{longest} {latest} {length}");
    };
    holds(f.input, (5_161, 7_321));
    holds(f.first_look, (71_388, 7_367));
    holds(f.program_first_look, (23_697, 8_867));
    holds(f.program_first_look / 2, (23_697, 8_867));
    holds(f.work, (15_916, 7_699));
    holds(f.program_work, (49_941, 7_066));
    holds(f.out, (41_608, 6_987));
    holds(f.second_look, (14_394, 8_977));
    holds(f.program_second_look, (24_260, 9_926));
    holds(f.vote, (11_898, 7_186));
    holds(f.record, (10_097, 7_447));
    assert_eq!(f.repair, 120_000);
    assert!(f.repair < 138_650 + 9_120);
}

/// H0's drain and send may begin anywhere in the first half of their slice and are not
/// ended at its edge, so in every preset and build the longest of each twice over is no
/// longer than its slice: the in slice for the drain, the out slice for the send. The
/// figures are those the cautious lengths are made from, and for the fast preset's
/// optimised build the second host's of the periods after a hart's first.
#[test]
fn the_drain_s_and_the_send_s_longest_entry_twice_over_is_no_longer_than_its_slice() {
    let cautious_optimised: (&[u64], &[u64]) = (&[32_330, 37_178], &[142_747, 100_639]);
    let cautious_unoptimised: (&[u64], &[u64]) = (&[115_565, 204_416], &[195_705, 315_806]);
    for (lengths, (drains, sends)) in [
        (CAUTIOUS.lengths.optimised, cautious_optimised),
        (CAUTIOUS.lengths.unoptimised, cautious_unoptimised),
        (FAST.lengths.optimised, (&[5_161][..], &[41_608][..])),
        (FAST.lengths.unoptimised, cautious_unoptimised),
    ] {
        for drain in drains {
            assert!(2 * drain <= lengths.input, "{drain} {lengths:?}");
        }
        for send in sends {
            assert!(2 * send <= lengths.out, "{send} {lengths:?}");
        }
    }
}

/// Every preset has a name of its own, which is not empty and does not begin with a digit,
/// so no name is read as a number; and its lengths make a clock in each build, of a period
/// short enough that scaling it overflows nothing.
#[test]
fn every_preset_has_a_name_of_its_own_that_is_no_number_and_makes_a_clock_in_each_build() {
    for (k, preset) in PRESETS.iter().enumerate() {
        assert!(!preset.name.is_empty());
        assert!(!preset.name.starts_with(|c: char| c.is_ascii_digit()));
        assert!(PRESETS[k + 1..]
            .iter()
            .all(|other| other.name != preset.name));
        for lengths in [preset.lengths.optimised, preset.lengths.unoptimised] {
            assert!(Clock::of(lengths).is_some());
            // Scaling never overflows on its way: the period times itself is within the
            // counter's width.
            let period = lengths.period().unwrap();
            assert!(period.checked_mul(period).is_some(), "{}", preset.name);
        }
    }
}

/// One kind's length scaled, worked out here apart from the crate: `length` times `asked`
/// over `period`, in 128 bits so nothing overflows, rounded down to a whole thousand.
fn scaled_here(length: u64, period: u64, asked: u64) -> u64 {
    let exact = u128::from(length) * u128::from(asked) / u128::from(period);
    u64::try_from(exact).unwrap() / 1_000 * 1_000
}

/// `shape` scaled to `asked` counts, worked out here apart, kind by kind; `None` where a
/// kind would be no counts.
fn scaled_apart(shape: Lengths, asked: u64) -> Option<Lengths> {
    let period = shape.period().unwrap();
    let each = |length| Some(scaled_here(length, period, asked)).filter(|scaled| *scaled > 0);
    Some(Lengths {
        input: each(shape.input)?,
        first_look: each(shape.first_look)?,
        program_first_look: each(shape.program_first_look)?,
        work: each(shape.work)?,
        program_work: each(shape.program_work)?,
        out: each(shape.out)?,
        second_look: each(shape.second_look)?,
        program_second_look: each(shape.program_second_look)?,
        vote: each(shape.vote)?,
        record: each(shape.record)?,
        repair: each(shape.repair)?,
    })
}

/// The shapes the tests scale: each build's cautious lengths, and lengths made here.
const SHAPES: [Lengths; 3] = [
    CAUTIOUS.lengths.optimised,
    CAUTIOUS.lengths.unoptimised,
    ODD,
];

/// For every whole number of milliseconds from 1 to a hundred thousand, a period of a
/// hundred seconds, each kind of each shape is its length times the asked period over the
/// shape's, rounded down to a whole thousand counts, as worked out here apart; there are no
/// lengths where a kind would be no counts; and where there are, each is a whole thousand,
/// none is no counts, and the period they make is never longer than asked and makes a
/// clock (`records/briefs/103`, decided 3).
#[test]
fn a_number_scales_each_kind_of_the_shape_rounded_down_to_a_thousand_and_never_longer_than_asked() {
    for shape in SHAPES {
        let mut made = 0;
        for ms in 1..=100_000_u64 {
            let asked = ms * PER_MILLISECOND;
            let got = scaled(shape, asked);
            assert_eq!(got, scaled_apart(shape, asked), "{ms} ms of {shape:?}");
            let Some(lengths) = got else { continue };
            made += 1;
            for place in 0..sos_period::SLICES {
                let length = lengths.at_place(place);
                assert!(
                    length >= ROUNDED_TO && length % ROUNDED_TO == 0,
                    "{ms} {place}"
                );
            }
            assert!(lengths.period().unwrap() <= asked, "{ms} ms of {shape:?}");
            assert!(Clock::of(lengths).is_some());
        }
        assert!(made > 99_000, "{shape:?}: {made}");
    }
}

/// At its ends: no asked period, and one too short for the shortest kind's thousand counts,
/// give no lengths; the shortest that gives a thousand to every kind gives lengths, and so
/// does the counter's last reading, with no overflow, a period never longer than it.
#[test]
fn a_period_scaled_has_no_lengths_where_a_kind_would_be_none_and_has_them_up_to_the_counter_s_end()
{
    for shape in SHAPES {
        let period = shape.period().unwrap();
        assert_eq!(scaled(shape, 0), None);
        assert_eq!(scaled(shape, 1), None);
        let shortest = (0..sos_period::SLICES)
            .map(|place| shape.at_place(place))
            .min()
            .unwrap();
        // The least asked period at which the shortest kind reaches a thousand counts.
        let least = (1_000 * u128::from(period)).div_ceil(u128::from(shortest));
        let least = u64::try_from(least).unwrap();
        assert_eq!(scaled(shape, least - 1), None, "{shape:?}");
        let at_least = scaled(shape, least).unwrap();
        assert!((0..sos_period::SLICES).all(|place| at_least.at_place(place) >= 1_000));
        let largest = scaled(shape, u64::MAX).unwrap();
        assert_eq!(Some(largest), scaled_apart(shape, u64::MAX));
        assert!(largest.period().is_some());
        assert!(Clock::of(largest).is_some());
    }
}

/// The cautious period, asked for, gives the cautious lengths, count for count, in each
/// build: the period each build's cautious lengths make, which is a whole number of
/// milliseconds, so a number asked for gives them too. The number is taken from the
/// lengths, and not said here a second time.
#[test]
fn the_cautious_period_scaled_gives_the_cautious_lengths_in_each_build() {
    for shape in [CAUTIOUS.lengths.optimised, CAUTIOUS.lengths.unoptimised] {
        let period = shape.period().unwrap();
        assert_eq!(scaled(shape, period), Some(shape));
        assert_eq!(period % PER_MILLISECOND, 0, "{shape:?}");
    }
}

/// Every count of a whole period lies in one slice and no count in two or in none, by each
/// clock: the one slice whose start is at or before it and whose end is after it, which is
/// the slice the clock's `at` gives, in a period far from the first too, with its end.
#[test]
fn every_count_of_a_whole_period_is_in_one_slice_and_none_in_two_or_none() {
    for clock in clocks() {
        let len = clock.period_len();
        let spans: Vec<(Slice, u64, u64)> = Slice::every()
            .map(|slice| (slice, clock.start(slice), clock.end(slice)))
            .collect();
        for into in 0..len {
            let mut holding = spans
                .iter()
                .filter(|(_, start, end)| *start <= into && into < *end);
            let (slice, _, end) = holding.next().unwrap();
            assert!(holding.next().is_none(), "{into} of {clock:?}");
            for period in [0, 1_000] {
                let it = clock.at(Reading::from_counter(period * len + into));
                assert_eq!(it.slice, *slice, "{period} {into}");
                assert_eq!(it.period, Tick::new(period));
                assert_eq!(it.ends.count(), period * len + end);
            }
        }
    }
}

/// A length of no counts makes no clock, and nor do lengths whose period the counter could
/// not count to.
#[test]
fn a_slice_of_no_counts_or_a_period_past_the_counter_makes_no_clock() {
    assert_eq!(Clock::of(Lengths { vote: 0, ..ODD }), None);
    assert_eq!(Clock::of(Lengths { out: 0, ..ODD }), None);
    assert_eq!(Clock::of(Lengths { input: 0, ..ODD }), None);
    assert_eq!(
        Clock::of(Lengths {
            repair: u64::MAX / 4,
            ..ODD
        }),
        None
    );
    assert!(Clock::of(ODD).is_some());
}

/// Each build's clock is made from the lengths the text the crate was compiled with asks
/// for, which is a text the reading takes: so the clocks are what `SOS_PERIOD` asked for.
#[test]
fn each_build_s_clock_is_made_from_the_lengths_the_text_the_build_read_asks_for() {
    assert_eq!(read(SAID), Ok(ASKED));
    assert_eq!(OPTIMISED.lengths(), ASKED.optimised);
    assert_eq!(UNOPTIMISED.lengths(), ASKED.unoptimised);
}

/// The clock this build runs by is the optimised build's where debug assertions are off,
/// and the unoptimised build's where they are on, which the build alone chooses.
#[test]
fn the_clock_this_build_runs_by_is_the_one_its_debug_assertions_choose() {
    let want = if cfg!(debug_assertions) {
        UNOPTIMISED
    } else {
        OPTIMISED
    };
    assert_eq!(THIS_BUILD, want);
}

/// The last slice of each clock ends where the period does, and a reading past every other
/// slice's end is the last slice's, H3's repair.
#[test]
fn a_reading_past_every_other_slice_is_the_last_slice_s_h3_s_repair() {
    for clock in clocks() {
        let len = clock.period_len();
        let last = nth(FOURTEEN - 1);
        assert_eq!(clock.end(last), len);
        for into in [clock.start(last), len - 1] {
            let it = clock.at(Reading::from_counter(len + into));
            assert_eq!((it.slice.get(), it.slice.is()), (FOURTEEN - 1, LAST));
        }
    }
}

/// A slice numbered past the last of a period's slices takes what is left over in time, as
/// the last does: it is the last's, H3's repair, never a first look nor any other slice's.
/// No reading gives such a number, so the slice is made by its number here.
#[test]
fn a_slice_numbered_past_the_last_is_the_last_s_and_never_a_first_look() {
    assert_eq!(Slice::numbered(FOURTEEN - 1).is(), LAST);
    assert_eq!(LAST, SliceFor::Repair(Hart::H3));
    for number in [FOURTEEN, FOURTEEN + 1, 2 * FOURTEEN, u64::MAX] {
        let slice = Slice::numbered(number);
        assert_eq!((slice.get(), slice.is()), (number, LAST), "{number}");
        assert_eq!(THIS_BUILD.start(slice), len());
    }
}

#[test]
fn a_reading_is_the_count_the_counter_gave_and_says_it() {
    for count in [0, 1, len(), u64::MAX] {
        let reading = Reading::from_counter(count);
        assert_eq!(reading.count(), count);
        assert_eq!(super::at(reading), at(count));
        assert_eq!(format!("{reading}"), format!("{count}"));
    }
}

/// The slices walked in order are, at each place, the slice every reading at that place of
/// a period gives, in periods spread over the counter.
#[test]
fn every_slice_of_a_period_in_order_is_the_slice_a_reading_at_its_place_gives() {
    let every: Vec<Slice> = Slice::every().collect();
    assert_eq!(every.len(), usize::try_from(SLICES).unwrap());
    for (k, slice) in (0..).zip(&every) {
        assert_eq!(slice.get(), k);
        for period in [0, 1, 7, 1_000_000] {
            assert_eq!(at(first(period, k)).slice, *slice, "{period} {k}");
            assert_eq!(
                at(at(first(period, k)).ends.count() - 1).slice,
                *slice,
                "{period} {k}"
            );
        }
    }
}

/// A reading's period, its slice's number and the reading its slice ends at.
fn when(it: When) -> (u64, u64, u64) {
    (it.period.get(), it.slice.get(), it.ends.count())
}

/// The edge at `reading`, as the clock reckons one.
fn edge(reading: u64) -> EdgeAt {
    EdgeAt(reading)
}

#[test]
fn an_edge_is_handed_on_as_the_reading_the_clock_reckoned() {
    for reading in [0, 1, len(), first(7, 3), u64::MAX] {
        assert_eq!(edge(reading).count(), reading);
    }
    assert_eq!(at(len()).ends.count(), end(1, 0));
    assert_eq!(start_after(len()).count(), 2 * len());
}

/// A stop's edge is the counter's last reading, past every reading before it, and is its
/// own value: no slice of a period the kernel runs ends there, and no period it runs
/// starts after it.
#[test]
fn the_edge_that_never_comes_is_the_counter_s_last_reading_and_no_edge_of_a_period_that_runs() {
    assert_eq!(EdgeAt::NEVER.count(), u64::MAX);
    for period in 0..=8 {
        for k in 0..SLICES {
            let reading = first(period, k);
            assert_ne!(at(reading).ends, EdgeAt::NEVER, "{period} {k}");
            assert_ne!(start_after(reading), EdgeAt::NEVER, "{period} {k}");
        }
    }
}

#[test]
fn the_counter_makes_ten_million_counts_a_second() {
    assert_eq!(RATE, 10_000_000);
}

#[test]
fn a_period_has_one_slice_for_each_of_period_s_slices_fourteen() {
    assert_eq!(SLICES, u64::try_from(sos_period::SLICES).unwrap());
    assert_eq!(SLICES, u64::try_from(slices().count()).unwrap());
    assert_eq!(SLICES, FOURTEEN);
}

#[test]
fn every_slice_is_for_what_period_s_slices_give_at_its_place_and_the_last_is_h3_s_repair() {
    for period in [1, 2, 6, 123_456_789] {
        let mut k = 0;
        for want in slices() {
            let middle = (first(period, k) + end(period, k)) / 2;
            for reading in [first(period, k), middle] {
                let slice = at(reading).slice;
                assert_eq!(slice.get(), k, "{reading}");
                assert_eq!(slice.is(), want, "{reading}");
            }
            k += 1;
        }
        assert_eq!(k, SLICES);
        assert_eq!(at((period + 1) * len() - 1).slice.is(), LAST);
    }
    assert_eq!(at(0).slice.is(), SliceFor::In);
    assert_eq!(at(u64::MAX).slice.get(), at(u64::MAX % len()).slice.get());
}

#[test]
fn what_a_hart_runs_in_a_slice_is_period_s_one_function_of_what_the_slice_is_for() {
    let mut entries = 0;
    for k in 0..SLICES {
        let slice = at(first(1, k)).slice;
        for hart in Hart::ALL {
            assert_eq!(slice.runs(hart), slice.is().runs(hart), "{k} {hart:?}");
            entries += slice.runs(hart).entries().count();
        }
    }
    assert_eq!(entries, sos_period::program::with_a_program().count());
}

#[test]
fn the_first_reading_is_the_first_slice_of_period_0() {
    assert_eq!(when(at(0)), (0, 0, end(0, 0)));
    assert_eq!(at(0).period, Tick::BOOT);
}

#[test]
fn the_last_reading_of_period_0_is_its_last_slice() {
    assert_eq!(when(at(len() - 1)), (0, SLICES - 1, len()));
}

#[test]
fn the_first_reading_of_a_period_is_its_first_slice() {
    assert_eq!(when(at(len())), (1, 0, end(1, 0)));
    assert_eq!(at(len()).period, Tick::new(1));
    assert_eq!(when(at(3 * len())), (3, 0, end(3, 0)));
}

#[test]
fn the_last_reading_of_a_period_is_its_last_slice_and_ends_where_the_next_starts() {
    assert_eq!(when(at(2 * len() - 1)), (1, SLICES - 1, 2 * len()));
    assert_eq!(at(2 * len() - 1).slice.is(), LAST);
}

#[test]
fn the_first_and_last_reading_of_a_slice_are_that_slice() {
    for clock in clocks() {
        for k in 0..SLICES {
            let start = first_by(&clock, 1, k);
            let stop = end_by(&clock, 1, k);
            let at = |count| when(clock.at(Reading::from_counter(count)));
            assert_eq!(at(start), (1, k, stop), "first reading of slice {k}");
            assert_eq!(at(stop - 1), (1, k, stop), "last reading of slice {k}");
        }
    }
}

/// Periods spread over the whole counter: the first few, each side of every power of two
/// that has a whole period, numbers with no pattern, and the last whole period.
fn spread() -> impl Iterator<Item = u64> {
    let last_whole = u64::MAX / len() - 1;
    let powers = (4..=40).flat_map(|k| [(1 << k) - 1, 1 << k, (1 << k) + 1]);
    (0..=16)
        .chain(powers)
        .chain([999_999, 1_000_000, 123_456_789, 987_654_321_012])
        .chain([last_whole - 1, last_whole])
}

#[test]
fn every_slice_s_first_and_last_reading_is_that_slice_in_periods_spread_over_the_counter() {
    for period in spread() {
        for k in 0..SLICES {
            let want = (period, k, end(period, k));
            assert_eq!(
                when(at(first(period, k))),
                want,
                "first reading of slice {k} of {period}"
            );
            assert_eq!(
                when(at(end(period, k) - 1)),
                want,
                "last reading of slice {k} of {period}"
            );
            assert_eq!(at(first(period, k)).slice.is(), at(first(1, k)).slice.is());
        }
    }
}

#[test]
fn the_last_slice_starts_where_the_others_leave_off() {
    let start = first(1, SLICES - 1);
    assert_eq!(when(at(start)), (1, SLICES - 1, 2 * len()));
    assert_eq!(at(start - 1).slice.get(), SLICES - 2);
}

#[test]
fn every_reading_in_a_slice_ends_at_that_slices_end() {
    for reading in len()..2 * len() {
        let it = at(reading);
        let slice_start = first(1, it.slice.get());
        assert!(
            reading < it.ends.count(),
            "reading {reading} is not before its end"
        );
        assert!(
            slice_start <= reading,
            "reading {reading} is before its slice"
        );
        assert_eq!(it.ends, at(slice_start).ends, "reading {reading}");
        assert_eq!(
            at(it.ends.count()).slice.get(),
            (it.slice.get() + 1) % SLICES
        );
    }
}

#[test]
fn the_largest_reading_has_an_answer_and_ends_at_the_counters_last_reading() {
    let it = at(u64::MAX);
    assert_eq!(it.period, Tick::new(u64::MAX / len()));
    assert_eq!(it.ends, edge(u64::MAX));
    assert!(it.slice.get() < SLICES);
}

#[test]
fn a_slice_has_every_slice_of_every_earlier_period_and_its_own_period_s_earlier_ones_before_it() {
    assert_eq!(at(0).slices_before(), 0);
    assert_eq!(at(first(0, 1)).slices_before(), 1);
    assert_eq!(at(len() - 1).slices_before(), FOURTEEN - 1);
    assert_eq!(at(len()).slices_before(), FOURTEEN);
    assert_eq!(at(first(1, 5) + 7).slices_before(), FOURTEEN + 5);
    assert_eq!(at(6 * len()).slices_before(), 6 * FOURTEEN);
    for period in spread() {
        for k in 0..SLICES {
            assert_eq!(
                at(first(period, k)).slices_before(),
                period * FOURTEEN + k,
                "{period} {k}"
            );
        }
    }
    // The largest reading's slice, with no overflow.
    assert_eq!(
        at(u64::MAX).slices_before(),
        u64::MAX / len() * FOURTEEN + at(u64::MAX).slice.get()
    );
}

#[test]
fn a_slice_s_first_reading_is_none_past_its_start_and_its_last_is_one_short_of_its_length() {
    assert_eq!(past_start(0), 0);
    assert_eq!(past_start(1), 1);
    assert_eq!(past_start(len()), 0);
    for period in spread() {
        for k in 0..SLICES {
            let start = first(period, k);
            let stop = end(period, k);
            assert_eq!(past_start(start), 0, "{period} {k}");
            assert_eq!(past_start(start + 3), 3, "{period} {k}");
            assert_eq!(past_start(stop - 1), stop - 1 - start, "{period} {k}");
        }
    }
    let last = nth(SLICES - 1);
    assert_eq!(
        past_start(2 * len() - 1),
        THIS_BUILD.end(last) - THIS_BUILD.start(last) - 1
    );
    let fullest = Slice::every()
        .map(|slice| THIS_BUILD.end(slice) - THIS_BUILD.start(slice))
        .max()
        .unwrap();
    assert!(past_start(u64::MAX) < fullest);
}

#[test]
fn a_period_starts_at_its_number_times_its_length() {
    assert_eq!(start_of(Tick::BOOT), 0);
    assert_eq!(start_of(Tick::new(1)), len());
    assert_eq!(start_of(Tick::new(4)), 4 * len());
    assert_eq!(when(at(start_of(Tick::new(7)))), (7, 0, end(7, 0)));
    for clock in clocks() {
        assert_eq!(
            clock.start_of(Tick::new(5)),
            5 * clock.period_len(),
            "{clock:?}"
        );
    }
}

#[test]
fn a_period_past_the_counters_last_reading_starts_at_it() {
    assert_eq!(start_of(Tick::new(u64::MAX)), u64::MAX);
}

#[test]
fn after_any_reading_of_a_period_the_next_period_starts() {
    for period in spread() {
        let next = (period + 1) * len();
        for reading in [
            period * len(),
            period * len() + 1,
            period * len() + len() / 2,
            next - 1,
        ] {
            assert_eq!(
                start_after(reading),
                edge(next),
                "{reading} in period {period}"
            );
            assert_eq!(
                at(start_after(reading).count()).period,
                Tick::new(period + 1)
            );
            assert_eq!(at(start_after(reading).count()).slice.get(), 0);
        }
    }
    assert_eq!(start_after(0), edge(len()));
    assert_eq!(start_after(len() - 1), edge(len()));
    assert_eq!(start_after(len()), edge(2 * len()));
}

#[test]
fn after_a_reading_of_the_last_period_that_has_a_next_comes_that_next() {
    // The last period whose next starts at a reading the counter has.
    let last = u64::MAX / len() - 1;
    assert_eq!(start_after(last * len()), edge((last + 1) * len()));
    assert_eq!(
        start_after((last + 1) * len() - 1),
        edge((last + 1) * len())
    );
}

#[test]
fn after_a_reading_of_the_last_period_which_has_no_next_comes_the_counter_s_last_reading() {
    let last = u64::MAX / len();
    for reading in [last * len(), last * len() + 1, u64::MAX - 1, u64::MAX] {
        assert_eq!(start_after(reading), edge(u64::MAX), "{reading}");
    }
}

#[test]
fn what_comes_after_a_reading_is_later_than_it_but_at_the_counter_s_last_reading() {
    for period in spread() {
        for reading in [period * len(), period * len() + len() - 1] {
            assert!(start_after(reading).count() > reading, "{reading}");
        }
    }
    assert_eq!(start_after(u64::MAX), edge(u64::MAX));
}

/// A reading is in the first half of its slice where it is past the slice's start by less
/// than half the slice's length, in every slice of every clock, odd lengths among them, on
/// both sides of the half.
#[test]
fn a_reading_is_in_the_first_half_of_its_slice_where_it_is_less_than_half_its_length_past_its_start(
) {
    for clock in clocks() {
        for k in 0..SLICES {
            let start = first_by(&clock, 3, k);
            let long = end_by(&clock, 3, k) - start;
            let half = long / 2;
            for into in [0, 1, half - 1, half, half + 1, long - 1] {
                let reading = Reading::from_counter(start + into);
                assert_eq!(
                    clock.in_first_half(reading),
                    2 * into < long,
                    "{k} {into} of {long}"
                );
            }
        }
    }
    assert!(super::in_first_half(Reading::from_counter(first(1, 2))));
    assert!(!super::in_first_half(Reading::from_counter(end(1, 2) - 1)));
}

/// A slice's middle is the first reading past its first half: every reading of the slice
/// before it is in the first half and none from it, in every slice of every clock, odd
/// lengths among them; and a reading's `When` carries its slice's middle, as it carries
/// its end, the one edge a hart that runs two entries in the slice's two halves sets its
/// timer to in the first (`records/briefs/135`).
#[test]
fn a_slice_s_middle_is_the_first_reading_past_its_first_half_and_a_reading_carries_it() {
    for clock in clocks() {
        for k in 0..SLICES {
            let start = first_by(&clock, 3, k);
            let stop = end_by(&clock, 3, k);
            let middle = clock.at(Reading::from_counter(start)).middle.count();
            assert!(start < middle && middle < stop, "{k} of {clock:?}");
            for count in [start, middle - 1, middle, stop - 1] {
                let reading = Reading::from_counter(count);
                assert_eq!(clock.in_first_half(reading), count < middle, "{k} {count}");
                assert_eq!(clock.at(reading).middle.count(), middle, "{k} {count}");
            }
        }
    }
    let k = 2;
    assert_eq!(
        at(first(1, k)).middle.count(),
        first(1, k) + (end(1, k) - first(1, k)).div_ceil(2)
    );
}
