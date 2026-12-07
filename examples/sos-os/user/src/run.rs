//! Running a user piece over the store of `sos_pages`. `spaces.md`, "A piece runs in one
//! domain, to its end, and nothing is kept", and "Code and page tables become real": a
//! user piece reaches its stored things by the kernel's own code for it, the store over
//! the pages and the one write routine.
//!
//! [`observe`] is an observer's whole piece: which piece is its own at the reading it made,
//! by [`mine`](crate::mine::mine), and that piece run by `period::run_observer`, or nothing,
//! where the slice is none of its own; then, for an OS member, its piece for the machine's
//! program there, by `period::program::run_program_observer`. `run_observer` and
//! `run_program_observer` run an observer's pieces and no other, so an observer's image
//! holds no kernel's and no step's code. [`observe_program`] is a program's observer's
//! whole piece, the same way. [`step`] is a doing's step, run by
//! `period::run_step`, which takes no period. Each is over any [`Pages`]: on the machine,
//! the program's pages through the table's region; on the host, the tests' own. What the
//! piece did is dropped, and each gives back only how the program ends it.

use crate::ending::Ending;
use crate::mine::{mine, program_mine, ProgramMine};
use crate::program::Program;
use sos_clock::Reading;
use sos_pages::pages::Pages;
use sos_pages::store::Memory;
use sos_parts::program::MACHINE_PROGRAM;
use sos_parts::tables::{Doing, Row};
use sos_period::program::{run_program_observer, run_program_step, ProgramRan};
use sos_period::{run_observer, run_step, Ran};
use sos_types::{Seat, Side, StepId};

/// The observer in `seat`'s piece at `reading`, run over `pages`: its own piece of the
/// slice the reading names, in the reading's period, and then, for a member, its piece for
/// the machine's program there ([`program_mine`]), each where it has one: so in its hart's
/// repair slice a member runs its step 4 and then its references of the program's things,
/// in its one entry into its domain there, and in the program's first look its entry for
/// the program alone (`records/briefs/135`). A piece of the kernel's scope that ends as a
/// fault ends the program there, and the program's piece is not run. Nothing run is done.
pub fn observe(pages: &mut dyn Pages, seat: Seat, reading: Reading) -> Ending {
    if let Some(mine) = mine(seat, reading) {
        let Ran { did: _, end } = run_observer(
            &mut Memory::without_device(pages),
            mine.now(),
            mine.observer(),
        );
        if Ending::of(end) == Ending::Fault {
            return Ending::Fault;
        }
    }
    match program_mine(Program::Observer(seat), reading) {
        Some(mine) => program_piece(pages, mine),
        None => Ending::Done,
    }
}

/// The machine's program's observer in `seat`'s piece at `reading`, run over `pages`: its own
/// piece of the program's entries in the slice the reading names, in the reading's period,
/// or nothing where it has none there ([`program_mine`]): its first look, its second look,
/// or, for the coordinator, nothing else. Nothing run is done.
pub fn observe_program(pages: &mut dyn Pages, seat: Seat, reading: Reading) -> Ending {
    match program_mine(Program::ProgramObserver(seat), reading) {
        Some(mine) => program_piece(pages, mine),
        None => Ending::Done,
    }
}

/// `mine`, a piece of the machine's program's entries in an observer's domain, run over
/// `pages` in its period by `period::program`'s own piece for it, as the simulator runs it:
/// an observer of the program's ring's look, or an OS member's entry for the program or its
/// references. It is run by `run_program_observer`, which runs those pieces and no other, so
/// an observer's image holds no kernel's and no step's code of the program's. The program is
/// the machine's, `MACHINE_PROGRAM`, which `parts` holds to be there when compiled.
pub fn program_piece(pages: &mut dyn Pages, mine: ProgramMine) -> Ending {
    let ProgramRan { did: _, end } = run_program_observer(
        &mut Memory::without_device(pages),
        mine.now(),
        MACHINE_PROGRAM.shape,
        mine.observer(),
    );
    Ending::of(end)
}

/// The machine's program's step, run over `pages`, with no period, by `period::program`'s
/// own piece for it: the step of the machine's program, `MACHINE_PROGRAM`.
pub fn program_step(pages: &mut dyn Pages) -> Ending {
    let ProgramRan { did: _, end } =
        run_program_step(&mut Memory::without_device(pages), MACHINE_PROGRAM);
    Ending::of(end)
}

/// The step of the doing of `step` on `side`, run over `pages`, with no period. A step and
/// side that name no doing of the step table is a fault: the program names no step it can
/// run.
pub fn step(pages: &mut dyn Pages, step: StepId, side: Side) -> Ending {
    let Some(doing) = doing(step, side) else {
        return Ending::Fault;
    };
    let Ran { did: _, end } = run_step(&mut Memory::without_device(pages), doing);
    Ending::of(end)
}

/// The doing of `step` on `side`, or `None` if the step table has no such step.
pub fn doing(step: StepId, side: Side) -> Option<Doing> {
    let row = Row::of(step.part())?;
    Some(Doing::new(row, side))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod walked;
