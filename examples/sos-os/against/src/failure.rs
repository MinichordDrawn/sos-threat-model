//! What stops the program short of an answer: the emulator, its console or its debug stub
//! not doing what the program asked, the simulator refusing, or the host. A failure is not
//! a difference between the kernel and the simulator: those are [`crate::difference`]'s.
//! `standards.md`, "Never past a fault": the program never carries on past one.

use core::fmt;
use sos_clock::Lengths;

/// How many counts a period of `lengths` lasts, as a failure says it: none where the counter
/// could not count to it.
fn period(lengths: &Lengths) -> u64 {
    lengths.period().unwrap_or(0)
}

/// Why the program could not go on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The emulator could not be started, or the kernel built.
    Start(String),
    /// The host's input or output failed.
    Host(String),
    /// The debug stub said something the program did not ask for, or nothing.
    Stub(String),
    /// The simulator refused, with its fault.
    Simulator(String),
    /// The kernel's file does not carry the clock this program holds its build by: the
    /// lengths it carries, or none, and the program's own (`records/briefs/103`, decided 5).
    /// Each is boxed, so that every failure stays small with eight lengths in each.
    Clock {
        /// The lengths the kernel's file carries, if it carries every one.
        carried: Option<Box<Lengths>>,
        /// The lengths of the clock this program holds the build by.
        held: Box<Lengths>,
    },
    /// The machine sent no row in the time the program gives it.
    NoRow,
    /// A run of this many periods was asked, fewer than a run that ends by the end key has
    /// (`typing::FEWEST`).
    Periods(u64),
    /// Let go on to end by the end key, the machine sent nothing more and did not end in the
    /// time the program gives it.
    NoEnd,
    /// The measure could not go on: a stop it could not place, said whole, or a machine that
    /// did not come to its places or its end (`measure`).
    Measure(String),
    /// The machine could not be stopped at a quiet time in the slice the program wanted:
    /// the slice had passed.
    Missed {
        /// The slice wanted, counted from the counter's reset.
        wanted: u64,
        /// The counter when the machine was stopped past it.
        counter: u64,
    },
}

impl fmt::Display for Failure {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::Start(why) => write!(out, "the emulator did not start: {why}"),
            Failure::Host(why) => write!(out, "the host failed: {why}"),
            Failure::Stub(why) => write!(out, "the emulator's debug stub: {why}"),
            Failure::Simulator(why) => write!(out, "the simulator refused: {why}"),
            Failure::Clock { carried, held } => {
                match carried {
                    Some(carried) => write!(
                        out,
                        "the kernel was built with the clock of lengths {carried:?}, a period of \
                         {} counts",
                        period(carried)
                    )?,
                    None => write!(out, "the kernel's file carries no clock")?,
                }
                write!(
                    out,
                    ", and this program holds it by the clock of lengths {held:?}, a period of \
                     {} counts: build both with one SOS_PERIOD",
                    period(held)
                )
            }
            Failure::NoRow => write!(out, "the machine sent no row in the time given"),
            Failure::Periods(periods) => write!(
                out,
                "a run of {periods} periods cannot be ended by the end key: it is typed after \
                 the period two before the last, so a run has {} periods at least",
                crate::typing::FEWEST
            ),
            Failure::NoEnd => write!(
                out,
                "let go on to end by the end key, the machine sent nothing more and did not \
                 end in the time given"
            ),
            Failure::Measure(why) => write!(out, "the measure: {why}"),
            Failure::Missed { wanted, counter } => write!(
                out,
                "the machine was not stopped quiet in slice {wanted}: the counter was at \
                 {counter}"
            ),
        }
    }
}
