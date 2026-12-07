//! What the compiler says it read for a program, held to the program's own folders.
//! `records/briefs/69`, decided 6: what a program is built from is what the compiler says it
//! read. The compiler writes, beside each crate it builds, a list of every file it read for
//! that crate, in the form `make` reads: `target: file file ...`, a space inside a name
//! written `\ `. Each module's file is on it, by whatever path or attribute or macro it was
//! named, and each file an include macro read, so no spelling of the source is between the
//! list and the files.
//!
//! [`check`] holds every file a list names to lie inside one of a program's own folders: its
//! `src/`, and the folders its build wrote into for it. A name is read as the compiler wrote
//! it, from where the compiler ran or from the root of a drive, with `/` or `\` between its
//! parts; a `.` part is no folder, and a `..` part leaves the folder before it, so a name that
//! climbs past where it began, or that is deeper than [`DEEPEST`] folders, lies in none. A
//! part is compared as it is written, letter for letter, so a folder spelt in another case is
//! another folder and is refused. A file the assembler reads is on no list: `assembly` holds
//! the source's assembly text to naming none.

/// The deepest a name may be, in parts, before it is refused: deeper than any folder of the
/// tree, and a fixed bound on the one pass over its parts.
pub const DEEPEST: usize = 64;

/// Why a program is refused: its compiler read this file, which lies in none of the program's
/// own folders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unowned<'a> {
    /// The file, as the list names it.
    pub file: &'a str,
}

/// Holds every file `list`, a compiler's list of what it read, names, to lying inside one of
/// `roots`, each a folder named from where the compiler ran or from the root of a drive. The
/// first that does not is refused; a list that names no file is refused too, for the compiler
/// read at least the crate's first file.
pub fn check<'a>(list: &'a str, roots: &[&str]) -> Result<(), Unowned<'a>> {
    let mut named = false;
    for file in files(list) {
        named = true;
        if !roots.iter().any(|root| inside(file, root)) {
            return Err(Unowned { file });
        }
    }
    if named {
        Ok(())
    } else {
        Err(Unowned { file: list })
    }
}

/// Every file `list` names: after each rule's `: `, its names, each ended by a space or a line
/// break that no `\` is before. A line that begins with `#` says something else, and names
/// none.
pub fn files(list: &str) -> impl Iterator<Item = &str> {
    list.lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once(": ").map(|(_, names)| names))
        .flat_map(names)
}

/// The names of one rule, after its `: `, each ended by a space no `\` is before.
fn names(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    core::iter::from_fn(move || {
        rest = rest.trim_start_matches(' ');
        if rest.is_empty() {
            return None;
        }
        let mut end = rest.len();
        let mut escaped = false;
        for (at, c) in rest.char_indices() {
            match c {
                ' ' if !escaped => {
                    end = at;
                    break;
                }
                '\\' => escaped = !escaped,
                _ => escaped = false,
            }
        }
        let (name, after) = rest.split_at(end);
        rest = after;
        Some(name)
    })
}

/// The parts of a name as the list writes it, or of a folder: between `/` and `\`, but a `\`
/// before a space, which is the space; an empty part where the name begins with one, which is
/// the root, and no other empty part.
fn parts(name: &str) -> impl Iterator<Item = &str> {
    let mut rest = Some(name);
    let mut first = true;
    core::iter::from_fn(move || loop {
        let text = rest?;
        let mut end = None;
        let mut chars = text.char_indices().peekable();
        while let Some((at, c)) = chars.next() {
            if c == '/' || (c == '\\' && chars.peek().map(|(_, next)| *next) != Some(' ')) {
                end = Some(at);
                break;
            }
        }
        let (part, after) = match end {
            Some(at) => (text.get(..at)?, text.get(at.saturating_add(1)..)),
            None => (text, None),
        };
        rest = after;
        let begins = first;
        first = false;
        if !part.is_empty() || begins {
            return Some(part);
        }
    })
}

/// Whether two parts are one: `written`, as the list writes it, a space as `\ `, and `plain`,
/// as a folder is named, letter for letter.
fn same(written: &str, plain: &str) -> bool {
    let mut chars = written.chars().peekable();
    let mut unwritten = core::iter::from_fn(move || {
        let c = chars.next()?;
        if c == '\\' && chars.peek() == Some(&' ') {
            chars.next()
        } else {
            Some(c)
        }
    });
    let mut plain = plain.chars();
    loop {
        match (unwritten.next(), plain.next()) {
            (None, None) => return true,
            (Some(one), Some(other)) if one == other => {}
            _ => return false,
        }
    }
}

/// Whether the file `name`, as the list writes it, lies inside the folder `root`: its parts,
/// each `.` left out and each `..` taking back the part before, begin with the root's.
fn inside(name: &str, root: &str) -> bool {
    let mut kept: [&str; DEEPEST] = [""; DEEPEST];
    let mut deep: usize = 0;
    // How many parts no `..` takes back: the root, or a drive, a name may begin with.
    let mut floor: usize = 0;
    for part in parts(name) {
        match part {
            "." => {}
            ".." => match deep.checked_sub(1) {
                Some(back) if back >= floor => deep = back,
                _ => return false,
            },
            _ if deep == 0 && (part.is_empty() || part.ends_with(':')) => {
                if let Some(slot) = kept.first_mut() {
                    *slot = part;
                }
                deep = 1;
                floor = 1;
            }
            _ => match kept.get_mut(deep) {
                Some(slot) => {
                    *slot = part;
                    deep = deep.saturating_add(1);
                }
                None => return false,
            },
        }
    }
    let kept = kept.get(..deep).unwrap_or_default();
    let mut file = kept.iter();
    for folder in parts(root).filter(|part| *part != ".") {
        match file.next() {
            Some(part) if same(part, folder) => {}
            _ => return false,
        }
    }
    // The file is the folder's only if a part of it lies past the folder.
    file.next().is_some()
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
