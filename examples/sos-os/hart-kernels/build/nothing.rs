//! The rule that the kernels' files make nothing from nothing (`records/briefs/71`, decided
//! 4): no value of any type without its maker. It is a rule of spellings: the package may
//! hold `unsafe`, and the language's ways to make a value from bits are ordinary names.
//!
//! In every file of the kernels' sources, `handed.rs` and the programs among them,
//! [`check`] refuses:
//!
//! - every name in [`NAMES`]: `transmute` and its kin, a zeroed or uninitialised value, a
//!   union, and every way to make a pointer of the file's own or read or write through one;
//!   so no pointer is made, and nothing is read through one;
//! - every name in [`MAKERS`], the making of a pointer from an address by `invalid` and
//!   `invalid_mut`, where it makes or is brought in to make: called, named by a path, given
//!   another name, or named in a `use`. The name alone is no making, so a local variable, an
//!   argument or a field named `invalid` builds (`records/briefs/83`, decided 8);
//! - a raw pointer's type, `*const` and `*mut`, and a raw borrow, `&raw`;
//! - `static mut`, whose value is read with no maker;
//! - a block of foreign items, `extern "C" { ... }`, whose functions give back any type
//!   from registers, and `extern crate`;
//! - assembly, which writes any bits to a register a value is read from: `asm!` and
//!   `naked_asm!` in every file but those the rule of assembly lets name each,
//!   `assembly::FILES`, the read of the counter and of the timer's flag the one and the
//!   routines of the first code page the other, and `global_asm!` in all; and a naked
//!   function that its attributes place in no section of
//!   the first code page ([`FIRST_PAGE`]): one placed there changes the page, which boot's
//!   build reads byte for byte, so no naked function past the page gives back a value its
//!   assembly made.
//!
//! The source is read as text, so a name a macro makes is not seen.

use crate::assembly;
use crate::tokens::Token;

/// The names refused in every file: the ways to make a value from bits, or from nothing,
/// and the ways to make a pointer or to read or write through one.
pub const NAMES: [&str; 44] = [
    // Bits made a value of another type.
    "transmute",
    "transmute_copy",
    "transmute_unchecked",
    "union",
    // A value with no maker.
    "zeroed",
    "uninitialized",
    "uninit",
    "uninit_array",
    "MaybeUninit",
    "assume_init",
    // A pointer made.
    "as_ptr",
    "as_mut_ptr",
    "as_ptr_range",
    "as_mut_ptr_range",
    "addr_of",
    "addr_of_mut",
    "from_ref",
    "from_mut",
    "null",
    "null_mut",
    "dangling",
    "dangling_mut",
    "NonNull",
    "without_provenance",
    "without_provenance_mut",
    "with_exposed_provenance",
    "with_exposed_provenance_mut",
    "from_exposed_addr",
    "from_exposed_addr_mut",
    "cast",
    "cast_mut",
    "cast_const",
    "slice_from_raw_parts",
    "slice_from_raw_parts_mut",
    "from_raw_parts",
    "from_raw_parts_mut",
    // A read or a write through a pointer.
    "read_volatile",
    "read_unaligned",
    "write_volatile",
    "write_unaligned",
    "write_bytes",
    "copy_nonoverlapping",
    // Assembly that is no item of a file's own.
    "global_asm",
    "llvm_asm",
];

/// The makers of a pointer from an address whose names are also plain words a file may give
/// a variable: refused where they make, not where they are a name alone ([`makes`]).
pub const MAKERS: [&str; 2] = ["invalid", "invalid_mut"];

/// The sections of a kernel's first code page, which `hart.ld` places in that page, each
/// at its place, and which boot's build reads byte for byte: a naked function lies in one
/// of them, so none lies past the page.
pub const FIRST_PAGE: [&str; 12] = [
    ".text.entry",
    ".text.trap",
    ".text.wait",
    ".text.afresh",
    ".text.way_in",
    ".text.open",
    ".text.close",
    ".text.line",
    ".text.timer",
    ".text.end",
    ".text.silent",
    ".text.read",
];

/// Refuses `file`, read as `tokens`, where it makes a value without its maker by any way
/// this rule knows.
pub fn check(file: &str, tokens: &[Token<'_>]) -> Result<(), String> {
    let refused = |what: &str| {
        Err(format!(
            "{file} makes a value without its maker, `{what}`, where a kernel's file makes \
             each value only by its type's own maker"
        ))
    };
    for (at, token) in tokens.iter().enumerate() {
        match token {
            Token::Name(name) if NAMES.contains(name) => return refused(name),
            Token::Name(name) if MAKERS.contains(name) && makes(tokens, at) => {
                return refused(name)
            }
            Token::Name(name @ ("asm" | "naked_asm")) if !assembly::may_use(file, name) => {
                return refused(name)
            }
            _ => {}
        }
    }
    for window in tokens.windows(3) {
        match window {
            [Token::Mark('*'), Token::Name("const"), _] => return refused("*const"),
            [Token::Mark('*'), Token::Name("mut"), _] => return refused("*mut"),
            [Token::Mark('&'), Token::Name("raw"), Token::Name("const" | "mut")] => {
                return refused("&raw")
            }
            [Token::Name("static"), Token::Name("mut"), _] => return refused("static mut"),
            [Token::Name("extern"), Token::Text(_), Token::Mark('{')]
            | [Token::Name("extern"), Token::Mark('{'), _] => return refused("extern { }"),
            [Token::Name("extern"), Token::Name("crate"), _] => return refused("extern crate"),
            _ => {}
        }
    }
    if !every_naked_one_in_the_page(tokens) {
        return refused("a naked function past the first code page");
    }
    Ok(())
}

/// Whether the name at `at` in `tokens` makes, or is brought in to make: the last name of a
/// path, `ptr::invalid`; called, `invalid(`, or named with its types, `invalid::<`; given
/// another name, `invalid as`; or named anywhere in a `use` item, from its `use` to its `;`.
/// A name with none of these about it is a variable's, an argument's or a field's, and makes
/// nothing.
fn makes(tokens: &[Token<'_>], at: usize) -> bool {
    let before = tokens.get(..at).unwrap_or_default();
    let after = tokens.get(at.saturating_add(1)..).unwrap_or_default();
    let in_a_path = before.ends_with(&[Token::Mark(':'), Token::Mark(':')]);
    let called_or_renamed = matches!(
        after,
        [Token::Mark('('), ..] | [Token::Mark(':'), Token::Mark(':'), ..] | [Token::Name("as"), ..]
    );
    let in_a_use = before
        .iter()
        .rev()
        .take_while(|token| **token != Token::Mark(';'))
        .any(|token| *token == Token::Name("use"));
    in_a_path || called_or_renamed || in_a_use
}

/// Whether every naked function in `tokens` is placed, by its `link_section`, in a
/// section of [`FIRST_PAGE`]: among its attributes, from the end of the item before it to
/// its `fn`, one names such a section.
fn every_naked_one_in_the_page(tokens: &[Token<'_>]) -> bool {
    tokens.iter().enumerate().all(|(at, token)| {
        if *token != Token::Name("naked") {
            return true;
        }
        let before = tokens.get(..at).unwrap_or_default();
        let after = tokens.get(at..).unwrap_or_default();
        let from = before
            .iter()
            .rposition(|token| matches!(token, Token::Mark(';' | '}')))
            .unwrap_or(0);
        let to = after
            .iter()
            .position(|token| *token == Token::Name("fn"))
            .map_or(tokens.len(), |past| at.saturating_add(past));
        tokens
            .get(from..to)
            .unwrap_or_default()
            .windows(3)
            .any(|window| {
                matches!(
                    window,
                    [Token::Name("link_section"), Token::Mark('='), Token::Text(section)]
                        if FIRST_PAGE.contains(section)
                )
            })
    })
}
