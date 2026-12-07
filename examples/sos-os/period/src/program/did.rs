//! What each piece of a program's entry did, as plain values for a caller to see. The
//! kernel will drop them; the simulator reads them to say what each entry did. Nothing the
//! system does depends on them.

use sos_types::program::{Round, Verdict, Vote};

/// What one piece of a program's entry did beyond its writes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProgramDid {
    /// Nothing to say: the piece ran nothing of note, or was not run.
    #[default]
    Nothing,
    /// A look about the program: its verdict, or `None` where it was made already.
    Look(Option<Verdict>),
    /// The check and fill.
    Filled(Filled),
    /// The step: whether its slot was labelled for its round, and whether it wrote.
    Stepped {
        /// Whether the slot for the round was labelled for it.
        labelled: bool,
        /// Whether it wrote its body.
        wrote: bool,
    },
    /// The copy: whether it copied the body into the slot.
    Copied(bool),
    /// A vote, as written.
    Voted(Vote),
    /// A record: the round set, if one was.
    Recorded(Option<Round>),
    /// A repair: what it put right.
    Repaired(Repaired),
}

/// What the check and fill of a program's doing found, in its order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Filled {
    /// Whether the step's hart had the kernel's permit.
    pub kernel_permit: bool,
    /// Whether its side's reading said the program is shown.
    pub shown: bool,
    /// Whether it had a permit for the program.
    pub permit: bool,
    /// Whether the check before the step let it in, and it filled the stage.
    pub filled: bool,
}

/// What a hart's repair for a program put right.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Repaired {
    /// The round number it took, if it took one.
    pub took: Option<Round>,
    /// How many of its pieces' code and page tables it copied back.
    pub copied: usize,
}
