//! A source of the kernels' read as their build's rules of spellings read it: its names,
//! its marks and its literals, in order. `standards.md`, "Rules the build enforces": the
//! kernels' build reads their source as text.
//!
//! Comments are left out, doc comments among them, so a word in a sentence is no name. A
//! string is a [`Token::Text`], which holds what is between its quotes as written, escapes
//! and all, assembly text among them; any other literal, a raw or a byte string, a character
//! or a number, is one [`Token::Literal`], whose text is not read. So a name inside either
//! is no name. A raw identifier is its
//! name without its `r#`, so `r#Hart` is `Hart`. A name a macro makes from pieces is not
//! seen, as no reading of the text can see it.

/// One token of a source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token<'s> {
    /// A name: a keyword or an identifier, a raw identifier without its `r#`.
    Name(&'s str),
    /// One character of punctuation. `::` is two of `:`.
    Mark(char),
    /// A string, with what lies between its quotes, as written.
    Text(&'s str),
    /// Any other literal: a raw or a byte string, a character, a byte or a number.
    Literal,
    /// A lifetime or a label.
    Lifetime,
}

/// The characters of a source still to be read, each with where it begins.
type Chars<'s> = std::iter::Peekable<std::str::CharIndices<'s>>;

/// Every token of `text`, in order.
pub fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    let mut chars: Chars<'_> = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let next = chars.peek().map(|(_, next)| *next);
        match (c, next) {
            (c, _) if c.is_whitespace() => {}
            ('/', Some('/')) => line_comment(&mut chars),
            ('/', Some('*')) => block_comment(&mut chars),
            ('"', _) => {
                let start = chars.peek().map_or(text.len(), |(start, _)| *start);
                let end = string(&mut chars).unwrap_or(text.len());
                out.push(Token::Text(text.get(start..end).unwrap_or_default()));
            }
            ('\'', _) => out.push(quoted(&mut chars)),
            (c, _) if c.is_ascii_digit() => {
                number(&mut chars);
                out.push(Token::Literal);
            }
            (c, _) if starts_name(c) => {
                let name = name_from(text, at, &mut chars);
                out.push(after_name(text, name, &mut chars));
            }
            (c, _) => out.push(Token::Mark(c)),
        }
    }
    out
}

/// Whether `c` can begin a name.
fn starts_name(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

/// Whether `c` can be inside a name.
fn in_name(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

/// The name that begins at `at`, its first character read already.
fn name_from<'s>(text: &'s str, at: usize, chars: &mut Chars<'s>) -> &'s str {
    while chars.next_if(|(_, c)| in_name(*c)).is_some() {}
    let end = chars.peek().map_or(text.len(), |(end, _)| *end);
    text.get(at..end).unwrap_or_default()
}

/// What `name`, just read, begins: a string, a raw string or a byte with a prefix, a raw
/// identifier, or the name itself.
fn after_name<'s>(text: &'s str, name: &'s str, chars: &mut Chars<'s>) -> Token<'s> {
    let next = chars.peek().map(|(_, next)| *next);
    match (name, next) {
        ("b" | "c", Some('"')) => {
            chars.next();
            string(chars);
            Token::Literal
        }
        ("b", Some('\'')) => {
            chars.next();
            quoted(chars);
            Token::Literal
        }
        ("r" | "br" | "cr", Some('"' | '#')) => raw(text, name, chars),
        _ => Token::Name(name),
    }
}

/// A raw string, its prefix `prefix` read and its hashes next, or a raw identifier, `r#`
/// and a name.
fn raw<'s>(text: &'s str, prefix: &'s str, chars: &mut Chars<'s>) -> Token<'s> {
    let mut hashes = 0usize;
    while chars.next_if(|(_, c)| *c == '#').is_some() {
        hashes = hashes.saturating_add(1);
    }
    match chars.peek().copied() {
        Some((_, '"')) => {
            chars.next();
            raw_string(chars, hashes);
            Token::Literal
        }
        Some((at, c)) if prefix == "r" && hashes == 1 && starts_name(c) => {
            chars.next();
            Token::Name(name_from(text, at, chars))
        }
        _ => Token::Name(prefix),
    }
}

/// The rest of a line, a comment.
fn line_comment(chars: &mut Chars<'_>) {
    while chars.next_if(|(_, c)| *c != '\n').is_some() {}
}

/// A block comment, its `/` read and its `*` next, to its end, with any inside it.
fn block_comment(chars: &mut Chars<'_>) {
    chars.next();
    let mut depth = 1usize;
    while let Some((_, c)) = chars.next() {
        let next = chars.peek().map(|(_, next)| *next);
        match (c, next) {
            ('/', Some('*')) => {
                chars.next();
                depth = depth.saturating_add(1);
            }
            ('*', Some('/')) => {
                chars.next();
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return;
                }
            }
            _ => {}
        }
    }
}

/// A string, its first `"` read, to its last, past every escape; and where its last `"`
/// lies, if the text holds one.
fn string(chars: &mut Chars<'_>) -> Option<usize> {
    while let Some((at, c)) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '"' => return Some(at),
            _ => {}
        }
    }
    None
}

/// A raw string with `hashes` hashes, its first `"` read, to the `"` and as many hashes
/// that end it.
fn raw_string(chars: &mut Chars<'_>, hashes: usize) {
    while let Some((_, c)) = chars.next() {
        if c == '"' {
            let mut ahead = chars.clone();
            if (0..hashes).all(|_| ahead.next().map(|(_, c)| c) == Some('#')) {
                for _ in 0..hashes {
                    chars.next();
                }
                return;
            }
        }
    }
}

/// What follows a `'`: a character, to its closing `'`, or a lifetime or a label.
fn quoted(chars: &mut Chars<'_>) -> Token<'static> {
    match chars.next() {
        Some((_, '\\')) => {
            chars.next();
            while chars.next_if(|(_, c)| *c != '\'').is_some() {}
            chars.next();
            Token::Literal
        }
        Some((_, c)) => {
            if chars.next_if(|(_, next)| *next == '\'').is_some() {
                return Token::Literal;
            }
            if in_name(c) {
                while chars.next_if(|(_, c)| in_name(*c)).is_some() {}
            }
            Token::Lifetime
        }
        None => Token::Lifetime,
    }
}

/// A number, its first digit read: digits, letters and `_`, and a `.` only where a digit
/// follows it, so a range's `..` is not taken.
fn number(chars: &mut Chars<'_>) {
    loop {
        if chars.next_if(|(_, c)| in_name(*c)).is_some() {
            continue;
        }
        let mut ahead = chars.clone();
        let point = ahead.next().map(|(_, c)| c) == Some('.');
        let digit = ahead.next().is_some_and(|(_, c)| c.is_ascii_digit());
        if point && digit {
            chars.next();
        } else {
            return;
        }
    }
}
