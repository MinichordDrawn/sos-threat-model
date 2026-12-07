//! A program's step, run with no period: what the program's step's own user program runs
//! when it is entered (`records/briefs/133`, decided 5). `spaces.md`, "A piece runs in one
//! domain, to its end, and nothing is kept": a step has one thing to do and reads no clock,
//! as a doing's step of the kernel's scope runs by `run_step`. It is the step piece of
//! [`run_program_piece`](super::run_program_piece), which reads no period either, and gives
//! back what it gives.

use super::did::ProgramDid;
use super::doing;
use super::run::ProgramRan;
use super::store::{ProgramStore, Running};
use super::ProgramPiece;
use crate::End;
use sos_parts::program::ProgramRow;

/// Runs the step of `row`'s program over `store`, with no period: it reads its hart's
/// round number for the program, the slot for it and the head of its stage, and writes the
/// body of its stage.
pub fn run_program_step<S: ProgramStore>(store: &mut S, row: &ProgramRow) -> ProgramRan<S::Stop> {
    let running = Running::of(ProgramPiece::Step);
    match doing::step(store, &running, row) {
        Ok((labelled, wrote)) => ProgramRan {
            did: ProgramDid::Stepped { labelled, wrote },
            end: End::GoesOn,
        },
        Err(stop) => ProgramRan {
            did: ProgramDid::Nothing,
            end: End::Stopped(stop),
        },
    }
}
