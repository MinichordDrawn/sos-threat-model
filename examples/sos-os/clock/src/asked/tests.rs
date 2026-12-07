//! The tests of the reading of the period a build is asked for: unset is the cautious
//! preset; a preset's name is its lengths; every whole number of milliseconds from the
//! smallest allowed to a large one, and the largest, is the cautious shape scaled; and every
//! other text is refused, for its own reason, with a sentence that says what is allowed
//! (`records/briefs/103`, decided 1 and 3).

extern crate alloc;

use super::*;
use crate::presets::{Builds, CAUTIOUS, FAST, PRESETS};
use crate::scale::{scaled, PER_MILLISECOND};
use alloc::format;
use alloc::string::ToString;

/// Each build's cautious lengths scaled to `ms` milliseconds, as the scaling gives them.
fn scaled_to(ms: u64) -> Builds {
    Builds {
        optimised: scaled(CAUTIOUS.lengths.optimised, ms * PER_MILLISECOND).unwrap(),
        unoptimised: scaled(CAUTIOUS.lengths.unoptimised, ms * PER_MILLISECOND).unwrap(),
    }
}

#[test]
fn unset_reads_as_the_cautious_preset_and_a_set_text_as_itself() {
    assert_eq!(said(None), "cautious");
    assert_eq!(said(None), CAUTIOUS.name);
    assert_eq!(read(said(None)), Ok(CAUTIOUS.lengths));
    for set in ["297", "", "cautious", "fast"] {
        assert_eq!(said(Some(set)), set);
    }
}

/// Asked for by its name, the fast preset gives its own lengths, which are not the
/// cautious ones in the optimised build.
#[test]
fn fast_reads_as_the_fast_preset_s_lengths() {
    assert_eq!(read("fast"), Ok(FAST.lengths));
    assert_ne!(FAST.lengths.optimised, CAUTIOUS.lengths.optimised);
}

#[test]
fn every_preset_s_name_reads_as_its_lengths() {
    for preset in PRESETS {
        assert_eq!(read(preset.name), Ok(preset.lengths), "{}", preset.name);
    }
}

/// The smallest number allowed is the least at which no kind of either build's cautious
/// shape is scaled to no counts, worked out here from the shapes' shortest kinds, and the
/// largest the most whose counts the counter counts to.
#[test]
fn the_numbers_allowed_run_from_the_least_that_gives_every_kind_counts_to_the_counter_s_last() {
    let least = [CAUTIOUS.lengths.optimised, CAUTIOUS.lengths.unoptimised]
        .iter()
        .map(|shape| {
            let period = shape.period().unwrap();
            let shortest = (0..sos_period::SLICES)
                .map(|place| shape.at_place(place))
                .min()
                .unwrap();
            // The least milliseconds whose counts give the shortest kind a thousand.
            (1_000 * period).div_ceil(shortest * PER_MILLISECOND)
        })
        .max()
        .unwrap();
    assert_eq!(SMALLEST, least);
    // Four since the lengths were measured (`records/briefs/145`): at three the unoptimised
    // second look, of 330,000 counts in a period of 13,130,000 the shortest kind for its
    // period, would be scaled to 753 counts, and the optimised in, second look and record,
    // 120,000 of 4,500,000, to 800, each below a thousand. It was six since the program's
    // three slices (`records/briefs/135`), five since the in slice (`records/briefs/104`),
    // and four before.
    assert_eq!(SMALLEST, 4);
    assert_eq!(LARGEST, u64::MAX / 10_000);
    assert_eq!(LARGEST, 1_844_674_407_370_955);
}

/// Every whole number of milliseconds from the smallest allowed to a hundred thousand, a
/// period of a hundred seconds, reads as each build's cautious lengths scaled to it, and so
/// does the largest; written with zeros before it, a number is the same number.
#[test]
fn every_number_from_the_smallest_allowed_to_a_large_one_and_the_largest_reads_as_the_cautious_shape_scaled(
) {
    for ms in SMALLEST..=100_000 {
        assert_eq!(read(&ms.to_string()), Ok(scaled_to(ms)), "{ms}");
    }
    assert_eq!(read(&LARGEST.to_string()), Ok(scaled_to(LARGEST)));
    assert_eq!(read("0297"), read("297"));
    assert_eq!(read("000006"), Ok(scaled_to(6)));
}

/// The cautious period of each build, asked for as a number of milliseconds, gives that
/// build the cautious lengths, count for count. The number is taken from the cautious
/// lengths, and not said here a second time.
#[test]
fn the_number_that_is_a_build_s_cautious_period_gives_that_build_the_cautious_lengths() {
    let ms = |lengths: crate::Lengths| (lengths.period().unwrap() / PER_MILLISECOND).to_string();
    assert_eq!(
        read(&ms(CAUTIOUS.lengths.optimised)).unwrap().optimised,
        CAUTIOUS.lengths.optimised
    );
    assert_eq!(
        read(&ms(CAUTIOUS.lengths.unoptimised)).unwrap().unoptimised,
        CAUTIOUS.lengths.unoptimised
    );
}

/// Every text that asks for no period is refused, for its own reason: nothing at all, a
/// name that is no preset's, in any spelling but its own, the beginning of a preset's name
/// among them (`records/briefs/110-handback.md`, break 4), a number with anything after it,
/// zero, a number so small that a kind would be no counts, and one the counter cannot count
/// to, whether or not it fits the counter's width. Nothing is clamped and nothing falls
/// back.
#[test]
fn every_text_that_asks_for_no_period_is_refused_for_its_own_reason() {
    let too_short = (SMALLEST - 1).to_string();
    let too_long = (LARGEST + 1).to_string();
    let past_width = "18446744073709551616";
    let max = u64::MAX.to_string();
    for (said, why) in [
        ("", Refused::Empty),
        ("quick", Refused::NoPreset),
        ("Fast", Refused::NoPreset),
        ("fast ", Refused::NoPreset),
        (" fast", Refused::NoPreset),
        ("Cautious", Refused::NoPreset),
        ("cautious ", Refused::NoPreset),
        (" cautious", Refused::NoPreset),
        ("c", Refused::NoPreset),
        ("cautiou", Refused::NoPreset),
        ("f", Refused::NoPreset),
        ("fas", Refused::NoPreset),
        (" 297", Refused::NoPreset),
        ("-297", Refused::NoPreset),
        ("+297", Refused::NoPreset),
        ("297ms", Refused::NotWhole),
        ("297 ", Refused::NotWhole),
        ("2.5", Refused::NotWhole),
        ("297cautious", Refused::NotWhole),
        ("99999999999999999999999x", Refused::NotWhole),
        ("0", Refused::Zero),
        ("000", Refused::Zero),
        ("1", Refused::TooShort),
        (too_short.as_str(), Refused::TooShort),
        (too_long.as_str(), Refused::TooLong),
        (max.as_str(), Refused::TooLong),
        (past_width, Refused::TooLong),
    ] {
        assert_eq!(read(said), Err(why), "{said:?}");
    }
}

/// The sentence a refusal says: what was asked, why it asks for no period, and what is
/// allowed, every preset by its name and the numbers from the smallest to the largest.
#[test]
fn a_refusal_says_what_was_asked_why_it_is_no_period_and_what_is_allowed() {
    let sentence = format!(
        "{}",
        Refusal {
            said: "297ms",
            why: Refused::NotWhole
        }
    );
    assert_eq!(
        sentence,
        "SOS_PERIOD is \"297ms\", a number with something after it. It may be unset, which \
         is the preset cautious; or a preset's name: cautious fast; or a whole number of \
         milliseconds from 4 to 1844674407370955."
    );
    for (why, says) in [
        (Refused::Empty, "which is empty"),
        (Refused::NoPreset, "which is no preset's name"),
        (Refused::NotWhole, "a number with something after it"),
        (Refused::Zero, "a period of no milliseconds"),
        (
            Refused::TooShort,
            "a period so short that a kind of slice would last no counts in a build",
        ),
        (Refused::TooLong, "a period longer than the counter counts"),
    ] {
        let sentence = format!("{}", Refusal { said: "x", why });
        assert!(sentence.starts_with("SOS_PERIOD is \"x\", "), "{sentence}");
        assert!(sentence.contains(says), "{sentence}");
        assert!(
            sentence.ends_with("from 4 to 1844674407370955."),
            "{sentence}"
        );
    }
}

/// A text of up to [`SHOWN`] bytes is shown whole; a longer one is said by its length, so
/// the longest sentence, with the longest reason, fits its buffer with room left.
#[test]
fn a_long_text_is_said_by_its_length_and_the_longest_sentence_fits() {
    let shown = "9".repeat(SHOWN);
    let sentence = format!(
        "{}",
        Refusal {
            said: &shown,
            why: Refused::TooLong
        }
    );
    assert!(sentence.starts_with(&format!("SOS_PERIOD is \"{shown}\", a period longer")));
    assert!(sentence.len() < SENTENCE_LEN - 64, "{}", sentence.len());
    let long = "x".repeat(SHOWN + 1);
    let sentence = format!(
        "{}",
        Refusal {
            said: &long,
            why: Refused::NoPreset
        }
    );
    assert!(sentence.starts_with("SOS_PERIOD is a text of 65 bytes, which is no preset's"));
    assert!(sentence.ends_with("from 4 to 1844674407370955."));
}

#[test]
fn the_period_is_asked_for_by_one_variable_sos_period() {
    assert_eq!(VARIABLE, "SOS_PERIOD");
    assert_eq!(crate::variable!(), "SOS_PERIOD");
}
