//! The rule of a kernel's assembly text (`records/briefs/106`, item 3): no assembly of a
//! kernel reaches a place of its first code page but the page's own, and no file holds an
//! instruction it is not allowed. It is a rule of spellings: the compiler hands assembly text
//! to the assembler as it is, so what it holds is read here, as text, before it is built.
//!
//! [`FILES`] says once, for each file of the kernels' sources that may hold assembly, which
//! of the macros that take or make assembly text it may name, [`MACROS`]; the first word of
//! every statement its text may hold, each an instruction or a directive of the assembler;
//! and the labels of the first code page its text may name. In every file of the kernels'
//! sources, [`check`] refuses:
//!
//! - a name of [`MACROS`] in a file that [`FILES`] does not allow it, wherever it stands,
//!   called, brought in by a `use` or given another name;
//! - in a file of [`FILES`], a statement of its assembly text whose first word is not one of
//!   that file's, and a string that is not assembly text, a section's name or a foreign
//!   function's convention, so assembly handed to a macro under another name is not passed
//!   over;
//! - in every file, a string that names a symbol of the first code page's places, as a word:
//!   one of the link's numbers of the page, which the build hands in from the library's
//!   `hart_layout`, or a label of [`FILES`]; but for the labels [`FILES`] gives that file.
//!
//! So a kernel's file cannot reach the write's place, or any other place of the first code
//! page, by its assembly text: the counter's file may hold `rdtime` and nothing else, and
//! no string names `kernel_line`. A name a macro makes is not seen, and a number is not
//! read as a place: an address built from numbers is held by the instructions each file may
//! hold, of which only the first code page's routines build one, and boot's build reads that
//! page byte for byte.

use crate::tokens::Token;

/// The macros that take assembly text or make it: the language's three, its old one, and
/// the library for the machine's three, whose text a kernel lays in its first code page.
pub const MACROS: [&str; 7] = [
    "asm",
    "naked_asm",
    "global_asm",
    "llvm_asm",
    "with_entry_list",
    "no_stack_stop",
    "silent_stop",
];

/// What one file of the kernels' sources may hold of assembly.
#[derive(Clone, Copy, Debug)]
pub struct Assembly {
    /// The file, from `src/`, folders joined by `/`.
    pub file: &'static str,
    /// The macros of [`MACROS`] it may name.
    pub macros: &'static [&'static str],
    /// The first word of every statement its assembly text may hold.
    pub words: &'static [&'static str],
    /// The labels of the first code page its text may name: those it lays, and those of
    /// another file's it goes to.
    pub labels: &'static [&'static str],
}

/// Every file of the kernels' sources that may hold assembly, and what each may hold: the
/// kernel's read of the counter and of the timer's flag, each one instruction in ordinary
/// code, and the routines of the first code page, each in a section of the page that
/// boot's build reads byte for byte.
pub const FILES: [Assembly; 10] = [
    Assembly {
        file: "machine/counter.rs",
        macros: &["asm"],
        words: &["rdtime"],
        labels: &[],
    },
    Assembly {
        file: "machine/fired.rs",
        macros: &["asm"],
        words: &["csrr"],
        labels: &[],
    },
    Assembly {
        file: "machine/routine.rs",
        macros: &["with_entry_list", "no_stack_stop"],
        words: &[
            ".option",
            ".globl",
            ".set",
            ".org",
            ".dword",
            ".if",
            ".endif",
            "li",
            "csrw",
            "csrr",
            "bne",
            "and",
            "fence",
            "sfence.vma",
            "j",
        ],
        labels: &[
            "routine_trap",
            "routine_code_end",
            "routine_read_only",
            "routine_stop",
            "routine_number",
            "routine_complement",
            "routine_on",
        ],
    },
    Assembly {
        file: "machine/trap_entry.rs",
        macros: &["with_entry_list", "no_stack_stop"],
        words: &[
            ".option",
            ".org",
            ".globl",
            ".set",
            "csrr",
            "li",
            "csrw",
            "sfence.vma",
            "call",
            "j",
        ],
        labels: &["kernel_trap_stop", "trap_entry_ordinary"],
    },
    Assembly {
        file: "machine/wait.rs",
        macros: &["naked_asm"],
        words: &[".option", "li", "csrw", "csrsi", "wfi", "j"],
        labels: &[],
    },
    Assembly {
        file: "machine/afresh.rs",
        macros: &["with_entry_list"],
        words: &[".option", "csrci", "li", "csrw", "sfence.vma", "call", "j"],
        labels: &["kernel_trap_stop"],
    },
    Assembly {
        file: "machine/way_in.rs",
        macros: &["with_entry_list"],
        words: &[
            ".option",
            ".if",
            ".endif",
            "csrci",
            "li",
            "csrw",
            "sfence.vma",
            "sc.d",
            "mv",
            "fence.i",
            "sret",
        ],
        labels: &[],
    },
    Assembly {
        file: "machine/interrupts.rs",
        macros: &["naked_asm"],
        words: &[".option", "csrci", "csrsi", "li", "csrw", "ret"],
        labels: &[],
    },
    Assembly {
        file: "machine/firmware.rs",
        macros: &["naked_asm", "no_stack_stop"],
        words: &[".option", ".if", ".else", ".endif", "li", "ecall", "ret"],
        labels: &[],
    },
    Assembly {
        file: "machine/silent.rs",
        macros: &["silent_stop"],
        words: &[],
        labels: &[],
    },
];

/// What `file` may hold of assembly, if it may hold any.
fn of(file: &str) -> Option<&'static Assembly> {
    FILES.iter().find(|each| each.file == file)
}

/// Whether `file` may name the macro `name`, one of [`MACROS`].
pub fn may_use(file: &str, name: &str) -> bool {
    of(file).is_some_and(|assembly| assembly.macros.contains(&name))
}

/// Refuses `file`, read as `tokens`, where it names an assembly macro it may not, holds an
/// instruction it may not, or names a symbol of the first code page's places it may not.
/// `page` is the link's numbers of the page, by their names, from the library's
/// `hart_layout`; the labels of [`FILES`] are the rest of the page's symbols.
pub fn check(file: &str, tokens: &[Token<'_>], page: &[&str]) -> Result<(), String> {
    if let Some(name) = tokens.iter().find_map(|token| match token {
        Token::Name(name) if MACROS.contains(name) && !may_use(file, name) => Some(*name),
        _ => None,
    }) {
        return Err(format!(
            "{file} names `{name}`, which takes assembly text: only the files of the kernels' \
             build's `assembly::FILES` hold assembly, each the macros it lists"
        ));
    }
    let own: &[&str] = of(file).map_or(&[], |assembly| assembly.labels);
    for (at, token) in tokens.iter().enumerate() {
        let Token::Text(text) = token else {
            continue;
        };
        if let Some(word) = named(text, own, page) {
            return Err(format!(
                "{file} names `{word}`, a place of the first code page, in a string: no \
                 kernel's text reaches a place of the page but the page's own routines"
            ));
        }
        let Some(assembly) = of(file) else {
            continue;
        };
        match kind(tokens, at) {
            Kind::Assembly => {
                if let Some(first) = statements(text)
                    .filter_map(first_word)
                    .find(|first| !assembly.words.contains(first))
                {
                    return Err(format!(
                        "{file} holds `{first}` in its assembly text, which it may not: it may \
                         hold {:?}, as the kernels' build's `assembly::FILES` says",
                        assembly.words
                    ));
                }
            }
            Kind::Section | Kind::Convention => {}
            Kind::Other => {
                return Err(format!(
                    "{file} holds a string, \"{text}\", that is no assembly text handed to a \
                     macro it may name, no section's name and no convention: in a file that \
                     holds assembly, every string is one of the three"
                ));
            }
        }
    }
    Ok(())
}

/// The first word of `text` that names a symbol of the first code page's places: one of the
/// link's numbers of the page, `page`, or a label of [`FILES`]; but none of `own`, the labels
/// the file may name.
fn named<'t>(text: &'t str, own: &[&str], page: &[&str]) -> Option<&'t str> {
    words(text).find(|word| {
        !own.contains(word)
            && (page.contains(word) || FILES.iter().any(|each| each.labels.contains(word)))
    })
}

/// What a string of a file that holds assembly is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// Assembly text: inside the brackets of a macro of [`MACROS`] called.
    Assembly,
    /// A section's name: `link_section = "..."`.
    Section,
    /// A foreign function's convention: `extern "C"`.
    Convention,
    /// Anything else.
    Other,
}

/// What the string at `at` in `tokens` is.
fn kind(tokens: &[Token<'_>], at: usize) -> Kind {
    let before = tokens.get(..at).unwrap_or_default();
    match before {
        [.., Token::Name("link_section"), Token::Mark('=')] => return Kind::Section,
        [.., Token::Name("extern")] => return Kind::Convention,
        _ => {}
    }
    if inside_a_macro(before) {
        Kind::Assembly
    } else {
        Kind::Other
    }
}

/// Whether the tokens `before` a string leave it inside the brackets of a call of a macro of
/// [`MACROS`]: read back to the bracket that opens what holds it, and on out, until a bracket
/// opened just after `NAME !` is found.
fn inside_a_macro(before: &[Token<'_>]) -> bool {
    let mut depth = 0usize;
    for (at, token) in before.iter().enumerate().rev() {
        match token {
            Token::Mark(')' | ']' | '}') => depth = depth.saturating_add(1),
            Token::Mark('(' | '[' | '{') => {
                if depth > 0 {
                    depth = depth.saturating_sub(1);
                    continue;
                }
                let called = at
                    .checked_sub(2)
                    .and_then(|from| before.get(from..at))
                    .is_some_and(|two| {
                        matches!(two, [Token::Name(name), Token::Mark('!')] if MACROS.contains(name))
                    });
                if called {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

/// The statements of assembly text as written in a string: cut at each newline, written as
/// the escape `\n` or as itself, and at each `;`.
fn statements(text: &str) -> impl Iterator<Item = &str> {
    text.split("\\n")
        .flat_map(|part| part.split(['\n', ';']))
        .map(str::trim)
}

/// The first word of `statement`, past any labels it begins with, or `None` if it holds no
/// more than labels.
fn first_word(statement: &str) -> Option<&str> {
    let mut rest = statement.trim();
    while let Some((label, after)) = rest.split_once(':') {
        if label.is_empty() || !label.chars().all(in_a_word) {
            break;
        }
        rest = after.trim_start();
    }
    rest.split(|c: char| c.is_whitespace() || c == ',')
        .find(|word| !word.is_empty())
}

/// Every word of `text` that could name a symbol: a run of letters, digits, `_`, `.` and
/// `$`, as the assembler reads a name.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !in_a_word(c))
        .filter(|word| !word.is_empty())
}

/// Whether `c` can be in a name the assembler reads.
fn in_a_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '$')
}
