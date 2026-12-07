//! Where a program's sources take a file from: only from inside its own `src/`. `harts.md`,
//! "The harts": what boot and the kernels share is a library of its own, so no file of one
//! package is taken by its path into another.
//!
//! The language takes a file by its path in two ways: a module declared with the attribute
//! `path`, read from that path relative to the folder of the file that declares it; and the
//! three macros `include!`, `include_str!` and `include_bytes!`, each read from its path
//! relative to the file that names it. Nothing in the language keeps either inside the
//! package. So each program's build hands [`check`] every source file of its own, by its
//! path from `src/`, with `/` between folders, and refuses a program whose sources take a
//! file from outside `src/`: a path that climbs past `src/` by `..`, or that is written from
//! the root or a drive.
//!
//! What decides is what the compiler says it read (`records/briefs/69`, decided 6):
//! [`listed`] holds the compiler's own list of every file it read for a program to the
//! program's own folders, and boot's build holds every program's list, boot's among them.
//! [`check`] is the reading of the source as text that is still needed: for assembly text,
//! whose files the assembler reads and no list names, and as a first look in every build,
//! the library for the machine's among them, before anything is compiled.
//!
//! The check reads each file as the compiler reads it, token by token (`tokens`), so the
//! attribute is found in the spellings the compiler takes that this reading knows: inside
//! `cfg_attr`, at any depth, with spaces, line breaks or comments between its parts, as an
//! inner attribute, or with its name written raw. Text in quotes and comments is no code.
//! Only a path written in plain quotes, with no escape, is read; an attribute or a macro
//! whose path is anything else is refused, among them a path made from pieces, from where a
//! build writes, or handed by a macro, and so is any attribute a macro fills in, which holds
//! a `$`. Any other use of the three macros' names, such as one taken under another name, is
//! refused too. The attribute is held to lie on a module of a file of its own, `mod name;`,
//! outside every module written in the file, where the compiler reads its path from the
//! folder of the file that declares it, as this reading does; on a module written in the
//! file, inside one, as an inner attribute, or on anything else, it is refused. Every quoted
//! text, and the text `concat!` joins, is held to name no file for the assembler
//! (`assembly`), and `concat!` to join quoted text alone. A macro of a library, which this
//! reading never sees expanded, is the compiler's list's to hold.
//!
//! No build writes a file for a program to include: boot's build lays boot's first code page
//! by its link, from the library's `boot_page`, and no program's source names it. A path
//! inside `src/`, as each of the four kernels takes the machine half they share, is no
//! refusal.

mod assembly;
pub mod listed;
mod tokens;

use tokens::{Quoted, Token, Tokens};

/// Why a program's sources are refused: this file takes a file by this path from outside
/// its own `src/`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outside<'a> {
    /// The file that takes it, by its path from `src/`.
    pub file: &'a str,
    /// The path it takes it by, as written in its quotes, or, where no path is written in
    /// plain quotes, the text of its line from where the attribute's or the macro's part
    /// that is not one begins.
    pub path: &'a str,
}

/// Holds `files`, every source file of a program as its path from `src/`, with `/` between
/// folders, and its text, to taking no file by its path from outside `src/`: the first file
/// that does is refused, with the path.
pub fn check<'a>(files: impl IntoIterator<Item = (&'a str, &'a str)>) -> Result<(), Outside<'a>> {
    for (file, text) in files {
        one(file, text)?;
    }
    Ok(())
}

/// The names of the three macros that take a file's text into a program by its path.
const INCLUDES: [&str; 3] = ["include", "include_str", "include_bytes"];

/// The name of the attribute that takes a module's file by its path.
const PATH: &str = "path";

/// The tokens of one file, each with the text from where it begins.
type Read<'a> = core::iter::Peekable<Tokens<'a>>;

/// The name of the macro that joins quoted text, which assembly text may be made with.
const CONCAT: &str = "concat";

/// The name of the assembler's directive that reads a file's bytes, which is never a name in
/// a program's code: a macro that writes its tokens as text, `stringify!`, would make it
/// assembly text.
const INCBIN: &str = "incbin";

/// Where the file being read has come to, as far as the module rule needs it: how many
/// brackets `{` are open, and the count at which the first module written in the file opened,
/// while one is open.
#[derive(Clone, Copy, Debug, Default)]
struct Depth {
    /// How many brackets `{` are open.
    open: usize,
    /// The count of brackets open when the first module written in the file that is open
    /// began: inside it, and inside any module in it, a module's path is read from another
    /// folder than the file's.
    inline: Option<usize>,
}

/// Holds one file, `file` by its path from `src/`, with its text, to taking no file from
/// outside `src/`: by a module's path, by an include macro, or by assembly text.
fn one<'a>(file: &'a str, text: &'a str) -> Result<(), Outside<'a>> {
    let mut read = Tokens::of(text).peekable();
    let mut depth = Depth::default();
    // The tokens just read were `mod` and a name: a `{` now begins a module written here.
    let mut after_mod: u8 = 0;
    while let Some((token, at)) = read.next() {
        let named_mod = after_mod;
        after_mod = 0;
        match token {
            Token::Mark('#') => {
                let inner = matches!(read.peek(), Some((Token::Mark('!'), _)));
                if attribute(file, &mut read)? {
                    on_a_module_file(file, at, inner, depth, &mut read)?;
                }
            }
            Token::Name(name) if INCLUDES.contains(&name) => include(file, at, &mut read)?,
            Token::Name(INCBIN) => return Err(refused(file, at)),
            Token::Name(CONCAT) => concat(file, at, &mut read)?,
            Token::Quoted(quoted) => {
                if assembly::Text::new().quoted(quoted) {
                    return Err(refused(file, at));
                }
            }
            Token::Name("mod") => after_mod = 1,
            Token::Name(_) if named_mod == 1 => after_mod = 2,
            Token::Mark('{') => {
                if named_mod == 2 && depth.inline.is_none() {
                    depth.inline = Some(depth.open);
                }
                depth.open = depth.open.saturating_add(1);
            }
            Token::Mark('}') => {
                depth.open = depth.open.saturating_sub(1);
                if depth.inline == Some(depth.open) {
                    depth.inline = None;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// Holds the attribute that begins after a `#` in `read`, if one does, to taking no file from
/// outside `src/`: every `path` in it, at any depth, must be followed by `=` and a path in
/// plain quotes inside `src/`; it may hold no `$`, and every include macro in it is held as
/// anywhere else. Says whether it holds a `path`. A `#` that begins no attribute is let be.
fn attribute<'a>(file: &'a str, read: &mut Read<'a>) -> Result<bool, Outside<'a>> {
    if let Some((Token::Mark('!'), _)) = read.peek() {
        read.next();
    }
    let Some((Token::Mark('['), _)) = read.peek() else {
        return Ok(false);
    };
    read.next();
    let mut depth: usize = 1;
    let mut held = false;
    while let Some((token, at)) = read.next() {
        match token {
            Token::Mark('[' | '(' | '{') => depth = depth.saturating_add(1),
            Token::Mark(']' | ')' | '}') => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Ok(held);
                }
            }
            Token::Mark('$') => return Err(refused(file, at)),
            Token::Name(PATH) => {
                let Some((Token::Mark('='), _)) = read.next() else {
                    return Err(refused(file, at));
                };
                path(file, at, read.next())?;
                held = true;
            }
            Token::Name(name) if INCLUDES.contains(&name) => include(file, at, read)?,
            _ => {}
        }
    }
    Ok(held)
}

/// Holds an attribute that holds a `path`, which begins `at`, to lying on a module that is a
/// file of its own, declared outside every module written in the file, which the compiler
/// reads from the folder of the file that declares it, as [`inside`] reads the path: after
/// it, past any other attributes, which are held as anywhere else, and a visibility, come
/// `mod`, a name and `;`. An inner attribute, one inside a module written in the file
/// (`depth`), and one on anything else, are refused (`records/briefs/69`, decided 6).
fn on_a_module_file<'a>(
    file: &'a str,
    at: &'a str,
    inner: bool,
    depth: Depth,
    read: &mut Read<'a>,
) -> Result<(), Outside<'a>> {
    if inner || depth.inline.is_some() {
        return Err(refused(file, at));
    }
    while let Some((Token::Mark('#'), _)) = read.peek() {
        read.next();
        attribute(file, read)?;
    }
    if let Some((Token::Name("pub"), _)) = read.peek() {
        read.next();
        if let Some((Token::Mark('('), _)) = read.peek() {
            for (token, _) in read.by_ref() {
                if token == Token::Mark(')') {
                    break;
                }
            }
        }
    }
    match (read.next(), read.next(), read.next()) {
        (Some((Token::Name("mod"), _)), Some((Token::Name(_), _)), Some((Token::Mark(';'), _))) => {
            Ok(())
        }
        _ => Err(refused(file, at)),
    }
}

/// Holds the macro `concat!` whose name begins `at`, the rest of whose tokens are in `read`:
/// it must be the macro, `!`, a bracket, quoted text and commas alone, and the bracket that
/// closes the first, and the text it joins, read as one, may name no file for the assembler
/// (`assembly`). Anything else is refused: its name taken under another, or a piece that is no
/// quoted text, which could make assembly text the check does not read.
fn concat<'a>(file: &'a str, at: &'a str, read: &mut Read<'a>) -> Result<(), Outside<'a>> {
    let Some((Token::Mark('!'), _)) = read.next() else {
        return Err(refused(file, at));
    };
    let closes = match read.next() {
        Some((Token::Mark('('), _)) => ')',
        Some((Token::Mark('['), _)) => ']',
        Some((Token::Mark('{'), _)) => '}',
        _ => return Err(refused(file, at)),
    };
    let mut text = assembly::Text::new();
    for (token, _) in read.by_ref() {
        match token {
            Token::Quoted(quoted) => {
                if text.quoted(quoted) {
                    return Err(refused(file, at));
                }
            }
            Token::Mark(',') => {}
            Token::Mark(mark) if mark == closes => return Ok(()),
            _ => return Err(refused(file, at)),
        }
    }
    Err(refused(file, at))
}

/// Holds the include macro whose name begins `at`, the rest of whose tokens are in `read`:
/// it must be the macro, `!`, a bracket, a path in plain quotes inside `src/`, at most a
/// comma, and the bracket that closes the first. Anything else is refused.
fn include<'a>(file: &'a str, at: &'a str, read: &mut Read<'a>) -> Result<(), Outside<'a>> {
    let Some((Token::Mark('!'), _)) = read.next() else {
        return Err(refused(file, at));
    };
    let closes = match read.next() {
        Some((Token::Mark('('), _)) => ')',
        Some((Token::Mark('['), _)) => ']',
        Some((Token::Mark('{'), _)) => '}',
        _ => return Err(refused(file, at)),
    };
    path(file, at, read.next())?;
    if let Some((Token::Mark(','), _)) = read.peek() {
        read.next();
    }
    match read.next() {
        Some((Token::Mark(mark), _)) if mark == closes => Ok(()),
        _ => Err(refused(file, at)),
    }
}

/// Holds `token`, what follows an attribute's `path =` or an include macro's bracket, whose
/// name begins `at`: a path in plain quotes inside `src/`. A path in plain quotes outside it
/// is refused with that path, and anything else with the text from `at`.
fn path<'a>(
    file: &'a str,
    at: &'a str,
    token: Option<(Token<'a>, &'a str)>,
) -> Result<(), Outside<'a>> {
    match token {
        Some((Token::Quoted(Quoted { text, plain, .. }), _)) => {
            if plain && inside(file, text) {
                Ok(())
            } else {
                Err(Outside { file, path: text })
            }
        }
        _ => Err(refused(file, at)),
    }
}

/// The refusal of `file` where what it takes cannot be read as a path in plain quotes: the
/// text of the line from `at`.
fn refused<'a>(file: &'a str, at: &'a str) -> Outside<'a> {
    let line = at.split_once('\n').map_or(at, |(line, _)| line);
    Outside { file, path: line }
}

/// Whether `path`, taken by `file`, both as written, lies inside `src/`: it is relative,
/// written with `/` alone and no drive, and from the folder of `file` it never climbs past
/// `src/`.
fn inside(file: &str, path: &str) -> bool {
    if path.starts_with('/') || path.contains(['\\', ':']) {
        return false;
    }
    // How many folders below `src/` the path has reached: at first, the folder of `file`.
    let mut depth = file.split('/').count().saturating_sub(1);
    for part in path.split('/') {
        depth = match part {
            ".." => match depth.checked_sub(1) {
                Some(depth) => depth,
                None => return false,
            },
            "." | "" => depth,
            _ => depth.saturating_add(1),
        };
    }
    true
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
