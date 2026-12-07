//! A line printed whole: never cut into another hart's. `harts.md`, "A hart that stops":
//! four harts share one console, and a line from one could fall in the middle of a line
//! from another.
//!
//! The kernel does not write the console a byte at a time. [`Whole`] takes the text of a
//! line into a buffer of its own, and only when the line's newline comes does it hand the
//! whole line, newline and all, to its way [`Out`], which gives it to the firmware in one
//! call. So what decides whether two harts' lines can meet is how the firmware writes one
//! call, not how the kernel's formatting is cut up. A line longer than the buffer, [`LINE_LEN`],
//! is refused whole: nothing of it is written, and the writer gets an error, as it does for
//! a line the firmware refuses. Text after the last newline is held until its newline
//! comes; every line the kernel writes ends with one, but boot's last, which [`Ends`]
//! ends with the code that clears the screen in its newline's place. The buffer is boot's
//! and a stop's alone: H0's send hands out rows, never lines (`records/briefs/100`).

use core::fmt::{self, Write};

/// The longest line, newline and all, in bytes. Every line the kernel writes is far
/// shorter.
pub const LINE_LEN: usize = 512;

/// The way out for a whole line: one call to the firmware.
pub trait Out {
    /// Writes `line`, a whole line with its newline, at once, or refuses it.
    fn line(&mut self, line: &[u8]) -> Result<(), Refused>;
}

/// The way out did not write the whole line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused;

/// Text taken a line at a time and handed out whole, each line once, when its newline
/// comes.
pub struct Whole<O: Out> {
    out: O,
    bytes: [u8; LINE_LEN],
    held: Held,
}

/// What a [`Whole`] holds of the line it is taking.
#[derive(Clone, Copy)]
enum Held {
    /// The first so many bytes of the line, in its buffer.
    Line(usize),
    /// A line that ran past [`LINE_LEN`]: refused, and dropped to its newline.
    TooLong,
}

impl<O: Out> Whole<O> {
    /// Nothing held yet, with `out` the way out for each whole line.
    pub fn new(out: O) -> Whole<O> {
        Whole {
            out,
            bytes: [0; LINE_LEN],
            held: Held::Line(0),
        }
    }

    /// Takes one byte of a line, and hands the line out if it is the newline. A byte past
    /// [`LINE_LEN`] refuses the line: what is held is dropped, and so is every byte after it
    /// to its newline, each refused.
    fn take(&mut self, byte: u8) -> fmt::Result {
        let newline = byte == b'\n';
        let len = match self.held {
            Held::Line(len) => len,
            Held::TooLong => {
                if newline {
                    self.held = Held::Line(0);
                }
                return Err(fmt::Error);
            }
        };
        let Some(place) = self.bytes.get_mut(len) else {
            self.held = if newline {
                Held::Line(0)
            } else {
                Held::TooLong
            };
            return Err(fmt::Error);
        };
        *place = byte;
        let len = len.checked_add(1).ok_or(fmt::Error)?;
        if !newline {
            self.held = Held::Line(len);
            return Ok(());
        }
        self.held = Held::Line(0);
        let line = self.bytes.get(..len).ok_or(fmt::Error)?;
        self.out.line(line).map_err(|Refused| fmt::Error)
    }
}

impl<O: Out> Write for Whole<O> {
    /// Takes `text`, handing out each line it ends whole. The first line refused, by its
    /// length or by the way out, ends the writing with an error.
    fn write_str(&mut self, text: &str) -> fmt::Result {
        text.bytes().try_for_each(|byte| self.take(byte))
    }
}

/// Text taken a line at a time whose last line can end with a code of the terminal in
/// place of its newline: boot's lines, the last of which ends with the code that clears
/// the screen and hides the cursor (`edge.md`, "The device, and its hart";
/// `records/briefs/122`).
pub trait Ends: Write {
    /// Hands out the line held, ended by `code` in place of a newline, whole, in one call,
    /// or refuses it.
    fn end_with(&mut self, code: &[u8]) -> fmt::Result;
}

impl<O: Out> Ends for Whole<O> {
    /// Takes `code` after what is held of the line and hands the line out whole, as a
    /// newline would, held to the same length and refused the same way.
    fn end_with(&mut self, code: &[u8]) -> fmt::Result {
        let len = match self.held {
            Held::Line(len) => len,
            Held::TooLong => {
                self.held = Held::Line(0);
                return Err(fmt::Error);
            }
        };
        self.held = Held::Line(0);
        let end = len.checked_add(code.len()).ok_or(fmt::Error)?;
        self.bytes
            .get_mut(len..end)
            .ok_or(fmt::Error)?
            .copy_from_slice(code);
        let line = self.bytes.get(..end).ok_or(fmt::Error)?;
        self.out.line(line).map_err(|Refused| fmt::Error)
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

    /// A way out that keeps every line it is handed, each as one call, and refuses the
    /// call numbered `refuse`, from 0.
    struct Kept {
        text: Text,
        calls: usize,
        refuse: usize,
    }

    impl Kept {
        fn new(refuse: usize) -> Kept {
            Kept {
                text: Text::new(),
                calls: 0,
                refuse,
            }
        }
    }

    impl Out for &mut Kept {
        fn line(&mut self, line: &[u8]) -> Result<(), Refused> {
            let call = self.calls;
            self.calls += 1;
            if call == self.refuse {
                return Err(Refused);
            }
            // Each call is kept between bars, so a line cut over two calls would show.
            write!(self.text, "|{}|", core::str::from_utf8(line).unwrap()).unwrap();
            Ok(())
        }
    }

    #[test]
    fn a_line_written_in_pieces_is_handed_out_once_whole_when_its_newline_comes() {
        let mut kept = Kept::new(usize::MAX);
        let mut whole = Whole::new(&mut kept);
        write!(whole, "hart {} of the machine", 2).unwrap();
        whole.write_str(" carries ").unwrap();
        writeln!(whole, "{:?}", sos_types::Hart::H2).unwrap();
        assert_eq!(kept.text.as_str(), "|hart 2 of the machine carries H2\n|");
        assert_eq!(kept.calls, 1);
    }

    #[test]
    fn two_lines_in_one_write_are_handed_out_as_two() {
        let mut kept = Kept::new(usize::MAX);
        let mut whole = Whole::new(&mut kept);
        whole.write_str("one\ntwo\n").unwrap();
        assert_eq!(kept.text.as_str(), "|one\n||two\n|");
        assert_eq!(kept.calls, 2);
    }

    #[test]
    fn text_with_no_newline_yet_is_held_and_not_handed_out() {
        let mut kept = Kept::new(usize::MAX);
        let mut whole = Whole::new(&mut kept);
        whole.write_str("no newline").unwrap();
        assert_eq!(kept.calls, 0);
        assert_eq!(kept.text.as_str(), "");
    }

    #[test]
    fn a_line_as_long_as_the_buffer_is_handed_out_and_one_byte_longer_is_refused_whole() {
        let mut kept = Kept::new(usize::MAX);
        let mut whole = Whole::new(&mut kept);
        for _ in 0..LINE_LEN - 1 {
            whole.write_str("a").unwrap();
        }
        whole.write_str("\n").unwrap();
        assert_eq!(kept.calls, 1);
        assert_eq!(kept.text.as_str().len(), LINE_LEN + 2);

        let mut kept = Kept::new(usize::MAX);
        let mut whole = Whole::new(&mut kept);
        let mut refused = false;
        for _ in 0..LINE_LEN {
            refused |= whole.write_str("a").is_err();
        }
        refused |= whole.write_str("\n").is_err();
        assert!(refused);
        assert_eq!(kept.calls, 0, "nothing of a line too long is written");
    }

    #[test]
    fn the_rest_of_a_line_too_long_is_dropped_to_its_newline_and_the_next_line_is_its_own() {
        let mut kept = Kept::new(usize::MAX);
        let mut whole = Whole::new(&mut kept);
        for _ in 0..LINE_LEN {
            let _ = whole.write_str("a");
        }
        assert_eq!(whole.write_str("tail"), Err(fmt::Error));
        assert_eq!(whole.write_str("\n"), Err(fmt::Error));
        assert_eq!(whole.write_str("next\n"), Ok(()));
        assert_eq!(kept.text.as_str(), "|next\n|");
    }

    #[test]
    fn a_line_ended_by_a_code_in_place_of_its_newline_is_handed_out_whole_in_one_call() {
        let mut kept = Kept::new(usize::MAX);
        let mut whole = Whole::new(&mut kept);
        whole.write_str("first\nlast, ").unwrap();
        write!(whole, "of {}", 2).unwrap();
        // Boot's own code, `parts`' clear code, as boot ends its last line with it.
        let clear = sos_parts::screen::CLEAR;
        whole.end_with(&clear).unwrap();
        let mut want = Text::new();
        write!(
            want,
            "|first\n||last, of 2{}|",
            core::str::from_utf8(&clear).unwrap()
        )
        .unwrap();
        assert_eq!(kept.text.as_str(), want.as_str());
        assert_eq!(kept.calls, 2);
        // With nothing held, the code is handed out alone; and what follows is its own.
        let mut kept = Kept::new(usize::MAX);
        let mut whole = Whole::new(&mut kept);
        whole.end_with(b"\x1b[H").unwrap();
        whole.write_str("next\n").unwrap();
        assert_eq!(kept.text.as_str(), "|\x1b[H||next\n|");
    }

    #[test]
    fn a_line_ended_by_a_code_is_refused_whole_where_it_is_too_long_or_the_way_out_refuses() {
        let mut kept = Kept::new(usize::MAX);
        let mut whole = Whole::new(&mut kept);
        for _ in 0..LINE_LEN - 2 {
            whole.write_str("a").unwrap();
        }
        assert_eq!(whole.end_with(b"xyz"), Err(fmt::Error));
        whole.write_str("next\n").unwrap();
        assert_eq!(kept.text.as_str(), "|next\n|");
        assert_eq!(kept.calls, 1);
        let mut kept = Kept::new(0);
        let mut whole = Whole::new(&mut kept);
        whole.write_str("refused").unwrap();
        assert_eq!(whole.end_with(b"\x1b[H"), Err(fmt::Error));
        whole.write_str("next\n").unwrap();
        assert_eq!(kept.text.as_str(), "|next\n|");
    }

    #[test]
    fn a_line_the_way_out_refuses_is_an_error_and_the_next_line_is_its_own() {
        let mut kept = Kept::new(0);
        let mut whole = Whole::new(&mut kept);
        assert_eq!(whole.write_str("refused\n"), Err(fmt::Error));
        assert_eq!(whole.write_str("next\n"), Ok(()));
        assert_eq!(kept.text.as_str(), "|next\n|");
    }
}
