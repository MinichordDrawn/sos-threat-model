//! Where the kernel names `period`'s ways to run a piece. `spaces.md`, "Domains" and "A
//! piece runs in one domain, to its end, and nothing is kept": the kernel runs nothing but
//! its own pieces, and `run::Run`, which has no value for an owner's piece, is the one
//! thing its mode can run.
//!
//! `period` has nine ways to run a piece, [`WAYS`], each a public function, five of the
//! kernel's scope's and four of a program's (`period::program`), so no type can keep the
//! kernel from naming one with any piece. So the build holds it instead: the library's
//! `build.rs` hands [`check`] every source file of the library, by its path from `src/`, and
//! refuses to build a library whose code names any of the nine anywhere but in
//! [`ONE_PLACE`], `run.rs`, and there anything but the four of [`ONE_WAYS`], each once: a
//! piece of its own in its period, H0's send with the machine's program (`edge.md`, "The
//! send"; `records/briefs/141`, decided 5), H0's drain (`edge.md`, "Input"), and a piece of
//! its own of the program's in its period, by the way that runs a kernel's piece of the
//! program's and no other (`records/briefs/135`).
//! The programs
//! that use the library name none, which `program_runner` holds. A file of tests,
//! [`is_tests`], may name any: tests start no machine. A comment, from `//` to the end of
//! its line, is not code, and a name inside a longer word is not that name; anything else
//! that spells one, a string among it, counts, which can only refuse more.
//!
//! The check is plain text, written once here, and the build and the tests both use it,
//! so what the build refuses is what the tests hold it to.

/// `period`'s nine ways to run a piece, by name: the kernel's scope's five and a
/// program's four, the last H0's send in a system with a program. Each is written here in
/// two halves, so that this file, which the build checks too, names none of them.
pub const WAYS: [&str; 9] = [
    concat!("run_", "piece"),
    concat!("run_", "step"),
    concat!("run_", "entry"),
    concat!("run_", "send"),
    concat!("run_", "drain"),
    concat!("run_", "program_piece"),
    concat!("run_", "program_step"),
    concat!("run_", "program_kernel"),
    concat!("run_", "send_with"),
];

/// The four ways the kernel runs a piece, each named once in the one place: one of its
/// own, in its period; H0's send with the machine's program, which gives back what it would
/// send, and never the send of the system alone, which reads no program shown
/// (`records/briefs/141`, decided 5); H0's drain, with its leave; and one of its own of the
/// program's, in its period.
pub const ONE_WAYS: [&str; 4] = [
    concat!("run_", "piece"),
    concat!("run_", "send_with"),
    concat!("run_", "drain"),
    concat!("run_", "program_kernel"),
];

/// The one file that may name it, by its path from `src/`: `run::Run::run`'s.
pub const ONE_PLACE: &str = "run.rs";

/// Why the kernel's sources are refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Misnamed<'a> {
    /// This file, not a file of tests, names this way to run a piece in its code, and is
    /// not the one place, or it is the one place and the way is not one of the kernel's four.
    Elsewhere {
        /// The file, by its path from `src/`.
        file: &'a str,
        /// The way it names.
        way: &'static str,
    },
    /// The one place names this way of the kernel's four this many times, not once.
    NotOnce {
        /// The way.
        way: &'static str,
        /// How many times.
        times: usize,
    },
}

/// Holds `files`, every source file of the kernel as its path from `src/`, with `/`
/// between folders, and its text, to naming `period`'s ways to run a piece in the one
/// place alone: the first file that names one elsewhere, or the one place naming any of
/// the kernel's four ways other than once, the first of them so, is refused.
pub fn check<'a>(files: impl IntoIterator<Item = (&'a str, &'a str)>) -> Result<(), Misnamed<'a>> {
    let mut once = [0_usize; ONE_WAYS.len()];
    for (file, text) in files {
        if is_tests(file) {
            continue;
        }
        for way in WAYS {
            let times = named(text, way);
            let kernel_s = ONE_WAYS.iter().zip(&mut once).find(|(one, _)| **one == way);
            match kernel_s {
                Some((_, count)) if file == ONE_PLACE => *count = count.saturating_add(times),
                _ if times > 0 => return Err(Misnamed::Elsewhere { file, way }),
                _ => {}
            }
        }
    }
    match ONE_WAYS
        .into_iter()
        .zip(once)
        .find(|(_, times)| *times != 1)
    {
        Some((way, times)) => Err(Misnamed::NotOnce { way, times }),
        None => Ok(()),
    }
}

/// Whether `file`, a path from `src/`, is a file of tests: a module of tests in a file of
/// its own, `tests.rs`, which is built for the tests alone.
pub fn is_tests(file: &str) -> bool {
    file.rsplit('/').next() == Some("tests.rs")
}

/// How many times `text` names `name` in its code, as a word of its own: a comment, from
/// `//` to the end of its line, is not counted, nor is `name` inside a longer word.
pub fn named(text: &str, name: &str) -> usize {
    text.lines()
        .map(|line| {
            let code = line.split("//").next().unwrap_or_default();
            code.match_indices(name)
                .filter(|(at, _)| {
                    let before = code.get(..*at).and_then(|left| left.chars().next_back());
                    let after = at
                        .checked_add(name.len())
                        .and_then(|end| code.get(end..))
                        .and_then(|right| right.chars().next());
                    !before.is_some_and(in_a_word) && !after.is_some_and(in_a_word)
                })
                .count()
        })
        .fold(0, usize::saturating_add)
}

/// Whether `c` can be part of a name in Rust's code.
fn in_a_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// `build.rs` takes this file in by its path, and a module so taken looks for its own modules
// beside it, not in a folder of its name; this path says where its tests are either way.
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
#[path = "runner/tests.rs"]
mod tests;
