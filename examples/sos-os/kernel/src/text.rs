//! Text written into a fixed buffer, for the tests of what the kernel prints, since the
//! crate has no allocator. Built for the tests alone.

use core::fmt::{self, Write};

/// How many bytes of text a [`Text`] holds: enough for the parts of the linker's script the
/// images give, the longest text a test writes.
const TEXT_LEN: usize = 32768;

/// Text written into a fixed buffer.
pub struct Text {
    bytes: [u8; TEXT_LEN],
    len: usize,
}

impl Text {
    /// No text yet.
    pub fn new() -> Text {
        Text {
            bytes: [0; TEXT_LEN],
            len: 0,
        }
    }

    /// The text written so far.
    pub fn as_str(&self) -> &str {
        self.bytes
            .get(..self.len)
            .and_then(|bytes| core::str::from_utf8(bytes).ok())
            .unwrap_or("not text")
    }

    /// Line `number` of the text, from 0, or nothing if there is no such line.
    pub fn line(&self, number: usize) -> Option<&str> {
        self.as_str().lines().nth(number)
    }

    /// The cells of row `number` of the text, from 0, where the text is rows, each a row's
    /// bytes, without the spaces at their end; or nothing if there is no such row.
    pub fn row(&self, number: usize) -> Option<&str> {
        let row_len = sos_parts::screen::ROW_LEN;
        let start = number.checked_mul(row_len)?;
        let row = self.as_str().get(start..start.checked_add(row_len)?)?;
        Some(row.get(sos_parts::screen::PLACE_LEN..)?.trim_end())
    }
}

impl Write for Text {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let end = self.len.checked_add(text.len()).ok_or(fmt::Error)?;
        self.bytes
            .get_mut(self.len..end)
            .ok_or(fmt::Error)?
            .copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// A line ended by a code in place of its newline, as the tests have it: the code kept as
/// text after what was written.
impl crate::whole::Ends for Text {
    fn end_with(&mut self, code: &[u8]) -> fmt::Result {
        self.write_str(core::str::from_utf8(code).map_err(|_| fmt::Error)?)
    }
}

/// A line ended by a code, as the firmware that refuses one byte has it: each byte of the
/// code taken or refused as any other.
impl crate::whole::Ends for RefusingAt {
    fn end_with(&mut self, code: &[u8]) -> fmt::Result {
        self.write_str(core::str::from_utf8(code).map_err(|_| fmt::Error)?)
    }
}

/// The firmware's call of a row or the leaving, as the tests have it: the bytes kept as
/// text, a call after the last.
impl crate::send::Firmware for &mut Text {
    fn write<const N: usize>(&mut self, bytes: &[u8; N]) -> Result<(), crate::send::Refused> {
        let text = core::str::from_utf8(bytes).map_err(|_| crate::send::Refused)?;
        self.write_str(text).map_err(|_| crate::send::Refused)
    }
}

/// A writer that stands for the firmware when it refuses one byte only, the `n`th from 0,
/// and takes every other. It keeps nothing of what it takes.
pub struct RefusingAt {
    n: usize,
    seen: usize,
}

impl RefusingAt {
    /// A writer that refuses byte `n` only.
    pub fn new(n: usize) -> RefusingAt {
        RefusingAt { n, seen: 0 }
    }
}

impl Write for RefusingAt {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for _ in text.bytes() {
            let this = self.seen;
            self.seen = self.seen.checked_add(1).ok_or(fmt::Error)?;
            if this == self.n {
                return Err(fmt::Error);
            }
        }
        Ok(())
    }
}

/// A writer that stands for the firmware when it refuses every byte.
pub struct Refusing;

impl Write for Refusing {
    fn write_str(&mut self, _: &str) -> fmt::Result {
        Err(fmt::Error)
    }
}
