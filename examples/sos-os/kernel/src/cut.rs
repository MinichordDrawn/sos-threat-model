//! A stop's line: one line, whatever its reason holds, cut to fit the console's buffer.
//! `harts.md`, "A hart that stops": the stopping hart still prints its line, handed whole in
//! one call. `standards.md`, "Never past a fault": a stop that left no line would hide why.
//!
//! The console refuses a line longer than its buffer, `whole::LINE_LEN`, and ends a line at
//! every newline. A stop's reason can be any length and hold newlines: a panic's message
//! is the language's, and a name's form can be long. So a stop does not write its reason to
//! the console. It writes it into a [`Cut`], a buffer of its own, which never refuses: a
//! newline or a return in the text becomes a space, and text past the room it has is
//! dropped, a whole character at a time. Then [`Cut::end`] hands the console the text, and,
//! if any was dropped, [`CUT`], which says so, and the line's [`Ending`], with its one
//! newline. That is at most `LINE_LEN` bytes, so the console takes it whole, in one call.

use crate::whole::LINE_LEN;
use core::fmt::{self, Write};

/// What a line that was cut says, just before its ending.
pub const CUT: &str = " ... (cut to fit)";

/// How a stop's line ends: every one with "stopping" and its one newline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// After a reason: "; stopping".
    AfterReason,
    /// With no reason before it: "stopping" alone.
    Bare,
}

impl Ending {
    /// The ending's text, newline and all.
    pub const fn text(self) -> &'static str {
        match self {
            Ending::AfterReason => "; stopping\n",
            Ending::Bare => "stopping\n",
        }
    }
}

/// The longest ending, in bytes.
const ENDING_LEN: usize = Ending::AfterReason.text().len();

// The longest ending is the one after a reason.
const _: () = assert!(Ending::Bare.text().len() <= ENDING_LEN);

/// How many bytes of a line's text a [`Cut`] keeps: the console's buffer less the longest
/// ending and what a cut line says. So the text, [`CUT`] and any ending fit the buffer.
pub const ROOM: usize = LINE_LEN - ENDING_LEN - CUT.len();

/// The text of a stop's line before its ending, held whole until it is handed out, and cut
/// to [`ROOM`] bytes if it is longer.
pub struct Cut {
    bytes: [u8; ROOM],
    len: usize,
    cut: bool,
}

impl Cut {
    /// Nothing held yet.
    pub fn new() -> Cut {
        Cut {
            bytes: [0; ROOM],
            len: 0,
            cut: false,
        }
    }

    /// Whether text was dropped because it did not fit.
    pub fn was_cut(&self) -> bool {
        self.cut
    }

    /// Takes one character: a newline or a return as a space, and nothing once a character
    /// has not fitted, so the text kept is the line's beginning, whole characters only.
    fn take(&mut self, c: char) {
        if self.cut {
            return;
        }
        let c = match c {
            '\n' | '\r' => ' ',
            other => other,
        };
        let mut encoded = [0; 4];
        let bytes = c.encode_utf8(&mut encoded).as_bytes();
        let end = self.len.checked_add(bytes.len());
        match end.and_then(|end| Some((end, self.bytes.get_mut(self.len..end)?))) {
            Some((end, room)) => {
                room.copy_from_slice(bytes);
                self.len = end;
            }
            None => self.cut = true,
        }
    }

    /// Hands `out` the line: the text kept, [`CUT`] if any was dropped, and `ending`. The
    /// first refusal by `out` ends it, with the error.
    pub fn end(&self, out: &mut impl Write, ending: Ending) -> fmt::Result {
        let kept = self.bytes.get(..self.len).ok_or(fmt::Error)?;
        out.write_str(core::str::from_utf8(kept).map_err(|_| fmt::Error)?)?;
        if self.cut {
            out.write_str(CUT)?;
        }
        out.write_str(ending.text())
    }
}

impl Default for Cut {
    fn default() -> Cut {
        Cut::new()
    }
}

impl Write for Cut {
    /// Takes `text`. It never refuses: what does not fit is dropped, and the line says so.
    fn write_str(&mut self, text: &str) -> fmt::Result {
        text.chars().for_each(|c| self.take(c));
        Ok(())
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::text::Text;

    /// `text`, `times` times over, into a cut, ended with `ending`: what is handed out,
    /// and whether it was cut.
    fn ended(text: &str, times: usize, ending: Ending) -> (Text, bool) {
        let mut cut = Cut::new();
        for _ in 0..times {
            cut.write_str(text).unwrap();
        }
        let mut out = Text::new();
        cut.end(&mut out, ending).unwrap();
        (out, cut.was_cut())
    }

    #[test]
    fn text_that_fits_is_handed_out_as_it_is_with_its_ending() {
        assert_eq!(
            ended("a reason", 1, Ending::AfterReason).0.as_str(),
            "a reason; stopping\n"
        );
        assert_eq!(ended("", 1, Ending::Bare).0.as_str(), "stopping\n");
        let (out, cut) = ended("b", ROOM, Ending::AfterReason);
        assert!(!cut);
        assert_eq!(out.as_str().len(), ROOM + Ending::AfterReason.text().len());
        assert!(!out.as_str().contains(CUT));
    }

    #[test]
    fn a_newline_or_a_return_is_a_space_and_the_line_has_one_newline_at_its_end() {
        let (out, _) = ended("one\ntwo\r\nthree\n", 1, Ending::AfterReason);
        assert_eq!(out.as_str(), "one two  three ; stopping\n");
    }

    #[test]
    fn text_one_byte_too_long_is_cut_and_says_so_and_fits_the_console() {
        for ending in [Ending::AfterReason, Ending::Bare] {
            let (out, cut) = ended("c", ROOM + 1, ending);
            assert!(cut);
            let (kept, _) = ended("c", ROOM, ending);
            let kept = kept.as_str().strip_suffix(ending.text()).unwrap();
            let mut want = Text::new();
            write!(want, "{kept}{CUT}{}", ending.text()).unwrap();
            assert_eq!(out.as_str(), want.as_str());
            assert!(out.as_str().len() <= LINE_LEN);
        }
    }

    #[test]
    fn text_is_cut_at_a_whole_character() {
        // Two bytes each: one too many to fit whole at the end.
        let (out, cut) = ended("é", ROOM / 2 + 1, Ending::AfterReason);
        assert!(cut);
        let kept = out.as_str().strip_suffix("; stopping\n").unwrap();
        let kept = kept.strip_suffix(CUT).unwrap();
        assert_eq!(kept.len(), ROOM - ROOM % 2);
        assert_eq!(kept.chars().count(), ROOM / 2);
    }

    #[test]
    fn the_longest_line_fits_the_console_s_buffer_exactly() {
        assert_eq!(
            ROOM + CUT.len() + Ending::AfterReason.text().len(),
            LINE_LEN
        );
    }
}
