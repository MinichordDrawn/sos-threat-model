//! A program's rules, as pure functions, as the kernel's scope's are. `programs.md`, "The
//! bare ring": its ring's two looks, the OS member's entry for it, its gate, its vote, and
//! the record and the repair of its round numbers.
//!
//! - [`looks`]: the bare ring's first and second look, each a function of the ring's shape,
//!   and the OS member's answer about the program.
//! - [`once`]: each look about a program made once in a period.
//! - [`read`]: how the gate and the vote read the answers about a program.
//! - [`gate`]: a program's permit, a type of its own, made only of the kernel's permit and
//!   the seven answers.
//! - [`vote`]: a hart's vote for a program, which reads what is shown.
//! - [`record`] and [`numbers`]: the record and the repair of a program's round numbers, by
//!   the kernel's scope's one rule, each said once in `crate::record` and `crate::numbers`.
//!
//! Built for the host and the machine alike (`records/briefs/133`, decided 1).

pub mod gate;
pub mod looks;
pub mod numbers;
pub mod once;
pub mod read;
pub mod record;
pub mod vote;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
