//! Assembly text that names a file for the assembler to read. `records/briefs/69`, decided
//! 6: assembly text in a program's source may name no file, by `.incbin` or `.include`. The
//! compiler's own list of what it read does not name a file the assembler reads, so this is
//! read from the source as text.
//!
//! [`Text`] is handed the characters of quoted text as the compiler makes them, one after
//! another, from one piece or from the pieces `concat!` joins: [`Text::quoted`] turns a
//! string's escapes into the characters they stand for, as the compiler does, and a raw
//! string's text is its characters. It keeps the last eight, in lower case, as the assembler
//! reads a directive's name in any case, and says when they end in a directive that reads a
//! file. It is a fixed step for each character, and keeps nothing else.

use super::tokens::Quoted;

/// The assembler's directives that read a file, in lower case: its bytes, and another file
/// of assembly.
const DIRECTIVES: [&[u8]; 2] = [b".incbin", b".include"];

/// How many characters are kept: as many as the longest directive has.
const KEPT: usize = 8;

/// The last characters of assembly text read, in lower case.
#[derive(Clone, Copy, Debug)]
pub struct Text {
    /// The last [`KEPT`] characters, the latest last; any that is not a letter of ASCII or a
    /// mark is kept as a zero, which no directive holds.
    kept: [u8; KEPT],
}

impl Text {
    /// Text with nothing read.
    pub const fn new() -> Text {
        Text { kept: [0; KEPT] }
    }

    /// Takes `c` after what was read, and says whether the text now ends in a directive
    /// that reads a file.
    fn push(&mut self, c: char) -> bool {
        self.kept.rotate_left(1);
        if let Some(last) = self.kept.last_mut() {
            *last = u8::try_from(c.to_ascii_lowercase()).unwrap_or(0);
        }
        DIRECTIVES
            .iter()
            .any(|directive| self.kept.ends_with(directive))
    }

    /// Takes the text of `quoted` after what was read, as the compiler makes it, and says
    /// whether a directive that reads a file ends anywhere in it.
    pub fn quoted(&mut self, quoted: Quoted<'_>) -> bool {
        let mut named = false;
        if quoted.raw {
            for c in quoted.text.chars() {
                named |= self.push(c);
            }
            return named;
        }
        let mut chars = quoted.text.chars().peekable();
        while let Some(c) = chars.next() {
            if c != '\\' {
                named |= self.push(c);
                continue;
            }
            match chars.next() {
                Some('n') => named |= self.push('\n'),
                Some('t') => named |= self.push('\t'),
                Some('r') => named |= self.push('\r'),
                Some('0') => named |= self.push('\0'),
                Some('x') => {
                    let high = chars.next().and_then(|digit| digit.to_digit(16));
                    let low = chars.next().and_then(|digit| digit.to_digit(16));
                    let value = high.zip(low).map(|(high, low)| (high << 4) | low);
                    named |= self.push(value.and_then(char::from_u32).unwrap_or('\0'));
                }
                Some('u') => {
                    let mut value: u32 = 0;
                    for digit in chars.by_ref() {
                        match digit {
                            '{' => {}
                            '}' => break,
                            _ => {
                                let digit = digit.to_digit(16).unwrap_or(0);
                                value = value.wrapping_shl(4) | digit;
                            }
                        }
                    }
                    named |= self.push(char::from_u32(value).unwrap_or('\0'));
                }
                // A line ended by a backslash: the line break and the white space after it
                // are no part of the text.
                Some('\n' | '\r') => while chars.next_if(|next| next.is_whitespace()).is_some() {},
                // `\\`, `\"`, `\'`, and anything the compiler would refuse: the character.
                Some(other) => named |= self.push(other),
                None => {}
            }
        }
        named
    }
}
