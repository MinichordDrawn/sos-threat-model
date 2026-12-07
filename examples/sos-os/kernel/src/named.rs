//! A name of either scope's map: the kernel's scope's, of `parts`' map, or the machine's
//! program's, of `parts`' map of a program (`records/briefs/133`, decided 6). What boot's
//! fill and its copy to the references name when they cannot fill a place or make a
//! reference, so that boot's stop says which, whichever scope's it is.

use core::fmt;
use sos_parts::map::Name;
use sos_parts::program::Name as ProgramName;

/// A name of the kernel's scope's map or of the program's.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Named {
    /// A name of the kernel's scope.
    Kernel(Name),
    /// A name of the machine's program.
    Program(ProgramName),
}

impl From<Name> for Named {
    fn from(name: Name) -> Named {
        Named::Kernel(name)
    }
}

impl From<ProgramName> for Named {
    fn from(name: ProgramName) -> Named {
        Named::Program(name)
    }
}

impl fmt::Debug for Named {
    /// The kernel's scope's name as it always was said, and a program's after the word
    /// `program`, so a stop's line says whose it is.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Named::Kernel(name) => write!(out, "{name:?}"),
            Named::Program(name) => write!(out, "program {name:?}"),
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    extern crate alloc;

    use super::*;
    use alloc::format;
    use sos_types::Hart;

    #[test]
    fn a_kernel_s_name_is_said_as_it_was_and_a_program_s_after_the_word_program() {
        let kernel = Named::from(Name::Round(Hart::H2));
        assert_eq!(format!("{kernel:?}"), "Round(H2)");
        let program = Named::from(ProgramName::Round(Hart::H2));
        assert_eq!(format!("{program:?}"), "program Round(H2)");
    }
}
