//! The reading of the period a build is asked for: the text of the one variable,
//! [`VARIABLE`], `SOS_PERIOD`, as the crate was compiled with it, made into the lengths of
//! each build, or refused. `records/briefs/103`, decided 1: it is a preset's name, or a whole
//! number of milliseconds; unset, it is the preset `cautious`; anything else fails the
//! build with a sentence that says what is allowed, and nothing is clamped and nothing falls
//! back.
//!
//! [`said`] is what a build reads, the variable's text or, where it is unset, the cautious
//! preset's name; [`read`] makes it into a preset's lengths, or the cautious shape scaled to
//! the number (`scale`), or a [`Refused`]; a [`Refusal`] says it as the sentence the build
//! prints, [`Refusal::sentence`]. All are `const fn`s: the crate reads the variable where it
//! is compiled, by the one macro that names it, [`variable!`], and works its lengths out
//! then, so a text that asks for no period fails the crate's compiling, with the sentence.
//!
//! The crate has no build of its own to read it: a build script, or a dependency of one,
//! changes how Cargo names the crate's compiled code, and so the bytes of every kernel that
//! holds the clock, which with the variable unset are to be the bytes they were.

use crate::presets::{Builds, Preset, CAUTIOUS, PRESETS};
use crate::scale::{scaled, PER_MILLISECOND};
use crate::wide;
use core::fmt;

/// The name of the variable the period is asked for by, as the literal the compiler's
/// reading of the variable takes: said once, here.
#[macro_export]
macro_rules! variable {
    () => {
        "SOS_PERIOD"
    };
}

/// The variable the period is asked for by, which only this crate reads, where it is
/// compiled.
pub const VARIABLE: &str = variable!();

/// How many bytes a refusal's sentence may take: room for the longest reason, the numbers
/// allowed, every preset's name, and a text of [`SHOWN`] bytes.
pub const SENTENCE_LEN: usize = 512;

/// The most bytes of the text asked for a sentence shows; a longer one it says by its
/// length.
pub const SHOWN: usize = 64;

/// Why the text a build read asks for no period.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The variable is set, to nothing.
    Empty,
    /// A name that is no preset's.
    NoPreset,
    /// A number with something after it.
    NotWhole,
    /// The number 0.
    Zero,
    /// A number so small that a kind's length, in a build, would be no counts.
    TooShort,
    /// A number too large for the counter: a period it could not count to.
    TooLong,
}

/// A refusal of the text `said`, for the reason `why`, which says itself as the sentence a
/// build prints: what was asked, why it is no period, and what is allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal<'a> {
    /// The text the build read.
    pub said: &'a str,
    /// Why it asks for no period.
    pub why: Refused,
}

/// The least whole number of milliseconds a build may be asked for: the least at which no
/// kind of the cautious shape, in either build, is scaled to no counts.
pub const SMALLEST: u64 = smallest();

/// The most whole milliseconds a build may be asked for: the most whose counts the counter
/// can count to.
pub const LARGEST: u64 = match u64::MAX.checked_div(PER_MILLISECOND) {
    Some(largest) => largest,
    None => 0,
};

/// The text a build reads: `set`, what the variable is set to, or where it is unset, the
/// cautious preset's name. So unset is the cautious preset, and nothing else is.
pub const fn said(set: Option<&str>) -> &str {
    match set {
        Some(set) => set,
        None => CAUTIOUS.name,
    }
}

/// The lengths of each build the text `said` asks for: a preset's, by its name; or, for a
/// whole number of milliseconds, each build's cautious lengths scaled to it; or why it asks
/// for none. A text that begins with a digit is read as a number, and any other as a name.
pub const fn read(said: &str) -> Result<Builds, Refused> {
    let text = said.as_bytes();
    let [first, ..] = text else {
        return Err(Refused::Empty);
    };
    if !first.is_ascii_digit() {
        return match named(text) {
            Some(preset) => Ok(preset.lengths),
            None => Err(Refused::NoPreset),
        };
    }
    let ms = match number(text) {
        Ok(ms) => ms,
        Err(why) => return Err(why),
    };
    if ms == 0 {
        return Err(Refused::Zero);
    }
    let Some(asked) = ms.checked_mul(PER_MILLISECOND) else {
        return Err(Refused::TooLong);
    };
    match scaled_both(asked) {
        Some(builds) => Ok(builds),
        None => Err(Refused::TooShort),
    }
}

/// The whole number `text`, all digits, says; why it is none where a byte is no digit, or
/// where it is past the counter's width, which a byte that is no digit is found before.
const fn number(text: &[u8]) -> Result<u64, Refused> {
    let mut value: Option<u64> = Some(0);
    let mut rest = text;
    while let [byte, tail @ ..] = rest {
        let Some(digit) = byte.checked_sub(b'0') else {
            return Err(Refused::NotWhole);
        };
        if digit > 9 {
            return Err(Refused::NotWhole);
        }
        let digit = u64::from_le_bytes([digit, 0, 0, 0, 0, 0, 0, 0]);
        value = match value {
            Some(value) => match value.checked_mul(10) {
                Some(tens) => tens.checked_add(digit),
                None => None,
            },
            None => None,
        };
        rest = tail;
    }
    match value {
        Some(value) => Ok(value),
        None => Err(Refused::TooLong),
    }
}

/// The preset named `name`, or `None`.
const fn named(name: &[u8]) -> Option<Preset> {
    let mut rest: &[Preset] = &PRESETS;
    while let [preset, tail @ ..] = rest {
        if same(preset.name.as_bytes(), name) {
            return Some(*preset);
        }
        rest = tail;
    }
    None
}

/// Whether `one` and `other` are the same bytes.
const fn same(one: &[u8], other: &[u8]) -> bool {
    let (mut one, mut other) = (one, other);
    loop {
        match (one, other) {
            ([], []) => return true,
            ([a, a_tail @ ..], [b, b_tail @ ..]) if *a == *b => {
                one = a_tail;
                other = b_tail;
            }
            _ => return false,
        }
    }
}

/// Each build's cautious lengths scaled to `asked` counts, or `None` where either has a kind
/// of no counts.
const fn scaled_both(asked: u64) -> Option<Builds> {
    match (
        scaled(CAUTIOUS.lengths.optimised, asked),
        scaled(CAUTIOUS.lengths.unoptimised, asked),
    ) {
        (Some(optimised), Some(unoptimised)) => Some(Builds {
            optimised,
            unoptimised,
        }),
        _ => None,
    }
}

/// The least whole number of milliseconds at which both builds' cautious lengths scale to
/// lengths. It is never more than the cautious periods, which scale to themselves; a larger
/// number never scales to a kind of no counts where a smaller one did not, so every number
/// from it up to [`LARGEST`] gives lengths.
const fn smallest() -> u64 {
    let mut ms: u64 = 1;
    while ms < LARGEST {
        if let Some(asked) = ms.checked_mul(PER_MILLISECOND) {
            if scaled_both(asked).is_some() {
                return ms;
            }
        }
        ms = ms.saturating_add(1);
    }
    LARGEST
}

impl Refused {
    /// Why the text asks for no period, as the middle of the build's sentence.
    const fn why(self) -> &'static str {
        match self {
            Refused::Empty => "which is empty",
            Refused::NoPreset => "which is no preset's name",
            Refused::NotWhole => "a number with something after it",
            Refused::Zero => "a period of no milliseconds",
            Refused::TooShort => {
                "a period so short that a kind of slice would last no counts in a build"
            }
            Refused::TooLong => "a period longer than the counter counts",
        }
    }
}

impl Refusal<'_> {
    /// The sentence the build prints, written into `into`: what was asked, why it is no
    /// period, and what is allowed, every preset by its name. A `const fn`, so a refusal
    /// met as the crate is compiled says it. A text asked longer than [`SHOWN`] bytes is
    /// said by its length.
    pub const fn sentence<'b>(&self, into: &'b mut [u8; SENTENCE_LEN]) -> &'b str {
        let mut out = Sentence { into, len: 0 };
        out.text(VARIABLE.as_bytes());
        if self.said.len() <= SHOWN {
            out.text(b" is \"");
            out.text(self.said.as_bytes());
            out.text(b"\", ");
        } else {
            out.text(b" is a text of ");
            out.number(wide(self.said.len()));
            out.text(b" bytes, ");
        }
        out.text(self.why.why().as_bytes());
        out.text(b". It may be unset, which is the preset ");
        out.text(CAUTIOUS.name.as_bytes());
        out.text(b"; or a preset's name:");
        let mut rest: &[Preset] = &PRESETS;
        while let [preset, tail @ ..] = rest {
            out.text(b" ");
            out.text(preset.name.as_bytes());
            rest = tail;
        }
        out.text(b"; or a whole number of milliseconds from ");
        out.number(SMALLEST);
        out.text(b" to ");
        out.number(LARGEST);
        out.text(b".");
        let Sentence { into, len } = out;
        let written: &[u8] = match into.split_at_checked(len) {
            Some((written, _)) => written,
            None => &[],
        };
        match core::str::from_utf8(written) {
            Ok(sentence) => sentence,
            Err(_) => "",
        }
    }
}

impl fmt::Display for Refusal<'_> {
    /// The sentence the build prints, [`Refusal::sentence`].
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut into = [0; SENTENCE_LEN];
        out.write_str(self.sentence(&mut into))
    }
}

/// A sentence being written into a buffer of fixed length: what is written past its end is
/// left out, which the tests hold no sentence comes to.
struct Sentence<'b> {
    /// The buffer.
    into: &'b mut [u8; SENTENCE_LEN],
    /// How many of its bytes are written.
    len: usize,
}

impl Sentence<'_> {
    /// Writes the bytes of `text` after what is written.
    const fn text(&mut self, text: &[u8]) {
        let mut rest = text;
        while let [byte, tail @ ..] = rest {
            if let Some((_, [slot, ..])) = self.into.split_at_mut_checked(self.len) {
                *slot = *byte;
                self.len = self.len.saturating_add(1);
            }
            rest = tail;
        }
    }

    /// Writes `number` in decimal digits after what is written.
    const fn number(&mut self, number: u64) {
        let mut digits = [0_u8; 20];
        let mut from = digits.len();
        let mut left = number;
        loop {
            from = from.saturating_sub(1);
            if let Some((_, [slot, ..])) = digits.split_at_mut_checked(from) {
                let [digit, ..] = (left % 10).to_le_bytes();
                *slot = b'0'.saturating_add(digit);
            }
            left /= 10;
            if left == 0 || from == 0 {
                break;
            }
        }
        if let Some((_, written)) = digits.split_at_checked(from) {
            self.text(written);
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
