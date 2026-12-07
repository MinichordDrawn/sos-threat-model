//! The tokens of a program's source file, as far as the check that it takes no file from
//! outside its own `src/` needs them: names, quoted text, and single marks. Comments and
//! white space are no token, so an attribute or a macro spelt with either between its parts
//! is read as the compiler reads it; and what lies in quotes is one token, so no text in
//! quotes or in a comment is read as code.
//!
//! [`Tokens`] reads a file's text from its start, one token at a time, and never fails:
//! text the language would refuse is read as some token, which can only make the check
//! refuse more. It needs nothing but the text, so it runs in a build with no allocator.

/// One token of a source file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token<'a> {
    /// A name, a keyword among them, without the `r#` a raw name is written with.
    Name(&'a str),
    /// Text in quotes, of any kind.
    Quoted(Quoted<'a>),
    /// One mark that is no part of a name, a number or quoted text: `#`, `!`, `[`, `$`, ...
    Mark(char),
    /// A number, a character in quotes, or a lifetime: nothing the check looks at.
    Other,
}

/// Text in quotes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quoted<'a> {
    /// The text between the quotes, as written.
    pub text: &'a str,
    /// Whether the text means what it spells: a string, plain or raw, with no escape in it.
    /// A byte string, a C string, or a string with a backslash in it is not.
    pub plain: bool,
    /// Whether it is raw, `r"..."` or `r#"..."#`, whose text holds no escape: what is
    /// written is what it is.
    pub raw: bool,
}

/// The tokens of a text, each with the text from where it begins to the end.
#[derive(Clone, Debug)]
pub struct Tokens<'a> {
    /// The text not yet read.
    rest: &'a str,
}

impl<'a> Tokens<'a> {
    /// The tokens of `text`, from its start.
    pub fn of(text: &'a str) -> Tokens<'a> {
        Tokens { rest: text }
    }
}

impl<'a> Iterator for Tokens<'a> {
    /// A token, and the text from where it begins.
    type Item = (Token<'a>, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let rest = self.rest.trim_start();
            if rest.is_empty() {
                self.rest = rest;
                return None;
            }
            if let Some(after) = rest.strip_prefix("//") {
                self.rest = after.split_once('\n').map_or("", |(_, next)| next);
                continue;
            }
            if rest.starts_with("/*") {
                self.rest = past_block_comment(rest);
                continue;
            }
            let (token, after) = quoted(rest)
                .or_else(|| character(rest))
                .or_else(|| name(rest))
                .or_else(|| number(rest))
                .unwrap_or_else(|| mark(rest));
            self.rest = after;
            return Some((token, rest));
        }
    }
}

/// The text after the block comment `text` begins with, comments inside it counted, so
/// that a comment ends where the compiler ends it; nothing, if it never ends.
fn past_block_comment(text: &str) -> &str {
    let mut depth: usize = 0;
    let mut rest = text;
    loop {
        if let Some(after) = rest.strip_prefix("/*") {
            depth = depth.saturating_add(1);
            rest = after;
        } else if let Some(after) = rest.strip_prefix("*/") {
            depth = depth.saturating_sub(1);
            rest = after;
            if depth == 0 {
                return rest;
            }
        } else {
            let mut chars = rest.chars();
            if chars.next().is_none() {
                return rest;
            }
            rest = chars.as_str();
        }
    }
}

/// Quoted text at the start of `text`, of any kind, and the text after it: `"..."`, raw
/// `r"..."` and `r#"..."#`, and each of those as a byte string, `b`, or a C string, `c`.
/// `None` if `text` does not begin with quoted text.
fn quoted(text: &str) -> Option<(Token<'_>, &str)> {
    let (kinded, after_kind) = match text.strip_prefix(['b', 'c']) {
        Some(after) => (true, after),
        None => (false, text),
    };
    if let Some(after_r) = after_kind.strip_prefix('r') {
        let body = after_r.trim_start_matches('#');
        let hashes = after_r.strip_suffix(body)?;
        let inside = body.strip_prefix('"')?;
        // How far into the quotes the search for the closing quote begins.
        let mut from: usize = 0;
        loop {
            let quote = from.checked_add(inside.get(from..)?.find('"')?)?;
            let past = quote.checked_add(1)?;
            if let Some(rest) = inside.get(past..)?.strip_prefix(hashes) {
                let token = Token::Quoted(Quoted {
                    text: inside.get(..quote)?,
                    plain: !kinded,
                    raw: true,
                });
                return Some((token, rest));
            }
            from = past;
        }
    }
    let inside = after_kind.strip_prefix('"')?;
    let mut escaped = false;
    let mut chars = inside.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '\\' => {
                escaped = true;
                chars.next();
            }
            '"' => {
                let token = Token::Quoted(Quoted {
                    text: inside.get(..at)?,
                    plain: !kinded && !escaped,
                    raw: false,
                });
                return Some((token, chars.as_str()));
            }
            _ => {}
        }
    }
    // Quotes that never close: the rest of the text is in them.
    let token = Token::Quoted(Quoted {
        text: inside,
        plain: false,
        raw: false,
    });
    Some((token, ""))
}

/// A character in quotes at the start of `text`, `'x'`, `'\n'` or `b'x'`, or a lifetime,
/// `'a`, and the text after it. `None` if `text` begins with neither.
fn character(text: &str) -> Option<(Token<'_>, &str)> {
    let after = text
        .strip_prefix('\'')
        .or_else(|| text.strip_prefix("b'"))?;
    if let Some(escape) = after.strip_prefix('\\') {
        let mut chars = escape.chars();
        chars.next();
        let rest = chars.as_str().split_once('\'').map_or("", |(_, rest)| rest);
        return Some((Token::Other, rest));
    }
    let mut chars = after.chars();
    chars.next();
    if let Some(rest) = chars.as_str().strip_prefix('\'') {
        return Some((Token::Other, rest));
    }
    // A lifetime or a label: the quote and the name after it.
    let rest = chars.as_str().trim_start_matches(continues_name);
    Some((Token::Other, rest))
}

/// A name at the start of `text`, raw or not, and the text after it. `None` if `text` does
/// not begin with one.
fn name(text: &str) -> Option<(Token<'_>, &str)> {
    let bare = match text.strip_prefix("r#") {
        Some(raw) if raw.starts_with(begins_name) => raw,
        _ => text,
    };
    if !bare.starts_with(begins_name) {
        return None;
    }
    let rest = bare.trim_start_matches(continues_name);
    let named = bare.strip_suffix(rest)?;
    Some((Token::Name(named), rest))
}

/// A number at the start of `text`, with its suffix, and the text after it. `None` if
/// `text` does not begin with a digit.
fn number(text: &str) -> Option<(Token<'_>, &str)> {
    if !text.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    Some((Token::Other, text.trim_start_matches(continues_name)))
}

/// The one mark at the start of `text`, which is not empty, and the text after it.
fn mark(text: &str) -> (Token<'_>, &str) {
    let mut chars = text.chars();
    match chars.next() {
        Some(c) => (Token::Mark(c), chars.as_str()),
        None => (Token::Other, text),
    }
}

/// Whether `c` can begin a name.
fn begins_name(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

/// Whether `c` can be in a name past its first character.
fn continues_name(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}
