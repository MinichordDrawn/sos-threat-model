//! The rule that a kernel's own files make no time of their own (`records/briefs/71`,
//! decided 3). The types hold the rest: the timer's routine and its act take the clock's
//! `EdgeAt`, which only the clock's reckoning makes, from a `Reading`, or a stop's never;
//! and the clock's reckoning takes a `Reading`, which only the clock's
//! `Reading::from_counter` makes. That only the kernel's one read of the counter,
//! [`COUNTER`], calls that maker is a rule of spellings, for the reason the rule of one hart
//! is one: the maker is the clock's, a package of its own, which the user programs' read
//! of the counter calls too, so it is public, and every file of the kernels' could name it.
//!
//! So in every file of the kernels' sources [`check`] refuses: any path into the clock but
//! its two types, by its name or by a name a `use` bound to it, so neither the clock's
//! reckoning nor its never is named, and an alias does not pass; the name `NEVER`; and the
//! name `from_counter` in any file but [`COUNTER`], which may name that path too. The
//! source is read as text, so a name a macro makes is not seen.

use crate::paths;
use crate::tokens::Token;

/// The kernel's one read of the counter, which alone makes a `Reading`.
pub const COUNTER: &str = "machine/counter.rs";

/// What every file of the kernels' may name of the clock: its two types.
pub const TYPES: [&str; 2] = ["sos_clock::EdgeAt", "sos_clock::Reading"];

/// The maker of a reading, which only [`COUNTER`] may name.
pub const MAKER: &str = "sos_clock::Reading::from_counter";

/// Refuses `file`, read as `tokens`, where it makes a time of its own, or a reading
/// anywhere but in the kernel's one read of the counter.
pub fn check(file: &str, tokens: &[Token<'_>]) -> Result<(), String> {
    let refused = |what: &str| {
        Err(format!(
            "{file} makes a time of its own, `{what}`, where a kernel sets its timer only to \
             the edge the library hands it, reckoned from the reading {COUNTER} alone makes"
        ))
    };
    let counter = file == COUNTER;
    for token in tokens {
        match token {
            Token::Name("NEVER") => return refused("NEVER"),
            Token::Name("from_counter") if !counter => return refused("from_counter"),
            _ => {}
        }
    }
    match paths::named(tokens, &["sos_clock"])
        .into_iter()
        .find(|path| !(TYPES.contains(&path.as_str()) || (counter && path == MAKER)))
    {
        Some(path) => refused(&path),
        None => Ok(()),
    }
}
