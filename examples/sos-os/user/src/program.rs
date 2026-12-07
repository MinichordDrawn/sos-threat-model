//! Who a program is, and its whole work. `spaces.md`, "Code and page tables become real":
//! each owner is its own program, built with its seat or its side in it, and nothing is
//! handed to a piece when it is entered; "Only an observer may read a clock".
//!
//! A [`Program`] is fixed when the program is built: an observer by its seat, or a doing's
//! step by its step and side; and the machine's program's five pieces, an observer of its
//! ring by its seat, or its step (`records/briefs/133`, decided 5). [`Program::run`] is
//! everything the program does between its first instructions and its end, over its pages:
//! an observer reads the counter once and runs the piece that reading makes its own, or
//! nothing; a step runs its step. The read of the counter is handed in, as the machine's or
//! a test's, and a step never calls it. The kernels enter the program's pieces in the
//! program's slices and after their own in the vote, the record and the repair
//! (`records/briefs/135`).

use crate::ending::Ending;
use crate::run::{observe, observe_program, program_step, step};
use sos_clock::Reading;
use sos_pages::pages::Pages;
use sos_types::{Seat, Side, StepId};

/// Who a program is, as it is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Program {
    /// The observer in this seat: its looks, and for a member step 4 of repair and its
    /// entry for the machine's program.
    Observer(Seat),
    /// The step of this step table's step, on this side.
    Step(StepId, Side),
    /// The observer of the machine's program's ring in this seat: its two looks
    /// (`records/briefs/133`, decided 5).
    ProgramObserver(Seat),
    /// The machine's program's step.
    ProgramStep,
}

impl Program {
    /// The program's work over `pages`, and how it ends the piece. An observer, the OS's or
    /// the program's, reads the counter once, by `counter`; a step does not call it.
    pub fn run(self, pages: &mut dyn Pages, counter: impl FnOnce() -> Reading) -> Ending {
        match self {
            Program::Observer(seat) => observe(pages, seat, counter()),
            Program::Step(one, side) => step(pages, one, side),
            Program::ProgramObserver(seat) => observe_program(pages, seat, counter()),
            Program::ProgramStep => program_step(pages),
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
    use super::*;
    use crate::readings::first;
    use core::cell::Cell;
    use sos_pages::fake::Fake;
    use sos_pages::store::Memory;
    use sos_parts::input::Input;
    use sos_parts::program::bonk::{Bonk, STATE_LEN};
    use sos_parts::program::value::{cells_of, state_of};
    use sos_parts::program::{Name as ProgramName, MACHINE, VALUE_LEN};
    use sos_parts::screen::lower::LowerRow;
    use sos_parts::tables::Doing;
    use sos_period::program::{
        run_program_piece, run_program_step, with_a_program, Call, ProgramEntry, ProgramPiece,
        Scoped,
    };
    use sos_period::{run_entry, run_piece, schedule, End, Entry, Period, Piece};
    use sos_types::Tick;

    /// Memory after period 1 and period 2 up to side A's doing's step, its stage filled.
    fn before_a_step(doing: Doing) -> Fake {
        let mut pages = crate::booted::booted();
        let one = Period::new(Tick::new(1)).unwrap();
        let two = Period::new(Tick::new(2)).unwrap();
        for entry in schedule() {
            run_entry(&mut Memory::without_device(&mut pages), one, entry).unwrap();
        }
        for entry in schedule().take_while(|entry| *entry != Entry::Doing(doing)) {
            run_entry(&mut Memory::without_device(&mut pages), two, entry).unwrap();
        }
        let _ = run_piece(
            &mut Memory::without_device(&mut pages),
            two,
            Piece::CheckAndFill(doing),
        );
        pages
    }

    #[test]
    fn a_step_program_runs_its_step_and_never_reads_the_counter() {
        for doing in Doing::all() {
            let pages = before_a_step(doing);
            let reads = Cell::new(0);
            let mut by_program = pages.clone();
            let program = Program::Step(doing.step(), doing.side());
            let ending = program.run(&mut by_program, || {
                reads.set(reads.get() + 1);
                Reading::from_counter(0)
            });
            let mut by_step = pages.clone();
            assert_eq!(ending, step(&mut by_step, doing.step(), doing.side()));
            assert_eq!(ending, Ending::Done);
            assert!(by_program == by_step, "{doing:?}");
            assert!(by_program != pages, "{doing:?}");
            assert_eq!(reads.get(), 0, "{doing:?}");
        }
    }

    /// Memory after period 1 with the machine's program beside the kernel's scope, every entry
    /// of each run by `period` and `period::program`, a space typed in it choosing the
    /// machine's program, Bonk, and period 2 up to the program's step, its stage filled: as the simulator
    /// runs a system with a program.
    fn before_the_program_s_step() -> Fake {
        let mut pages = crate::booted::booted();
        let row = MACHINE.program().unwrap();
        for (period, last) in [(1, false), (2, true)] {
            let now = Period::new(Tick::new(period)).unwrap();
            for entry in with_a_program() {
                match entry {
                    Scoped::Kernel(entry) => {
                        let typing = crate::booted::Typing::in_period(now);
                        run_entry(&mut Memory::reading(&mut pages, typing), now, entry).unwrap();
                    }
                    Scoped::Program(ProgramEntry::Doing) if last => {
                        let filled = run_program_piece(
                            &mut Memory::without_device(&mut pages),
                            now,
                            row,
                            ProgramPiece::CheckAndFill,
                        );
                        assert_eq!(filled.end, End::GoesOn);
                        return pages;
                    }
                    Scoped::Program(entry) => {
                        let mut piece = Some(entry.first_piece());
                        while let Some(this) = piece {
                            let mut store = Memory::without_device(&mut pages);
                            let ran = run_program_piece(&mut store, now, row, this);
                            piece = match (this, ran.end) {
                                (ProgramPiece::Step, End::GoesOn) => {
                                    Some(ProgramPiece::Copy(Call::InFirstHalf))
                                }
                                (_, End::GoesOn) => this.next(),
                                _ => None,
                            };
                        }
                    }
                }
            }
        }
        pages
    }

    /// `records/briefs/133`, decided 5: the program's step's program runs `period::program`'s
    /// step, over its pages, and reads no counter: it writes the body of the stage the
    /// kernel filled, Bonk one step on, as the step run by `period` alone writes it.
    #[test]
    fn the_program_s_step_program_runs_its_step_and_never_reads_the_counter() {
        let pages = before_the_program_s_step();
        let reads = Cell::new(0);
        let mut by_program = pages.clone();
        let ending = Program::ProgramStep.run(&mut by_program, || {
            reads.set(reads.get() + 1);
            Reading::from_counter(0)
        });
        assert_eq!(ending, Ending::Done);
        assert_eq!(reads.get(), 0);
        let mut by_period = pages.clone();
        let row = MACHINE.program().unwrap();
        let ran = run_program_step(&mut Memory::without_device(&mut by_period), row);
        assert_eq!(ran.end, End::GoesOn);
        assert!(by_program == by_period);
        assert!(by_program != pages);
        // Bonk's first step, the machine's program's (`records/briefs/141`, decided 8):
        // chosen in period 1, it is shown from round 1 and steps from period 2, where
        // nothing is typed; its state is the start's one step on, and its rows that state's.
        let body: [u8; VALUE_LEN] = by_program
            .program_name(ProgramName::Body)
            .try_into()
            .unwrap();
        let after = Bonk::START.next(&Input::NONE);
        assert_ne!(after, Bonk::START);
        assert_eq!(state_of(&body)[..STATE_LEN], after.encode());
        for row in LowerRow::ALL {
            assert_eq!(cells_of(&body, row), after.rows()[row.index()], "{row:?}");
        }
    }

    /// `records/briefs/135`, decided 4: an observer of the program's ring's program reads
    /// the counter once and runs what that reading makes its own, its looks in the program's
    /// two looks and nothing elsewhere, and calls. Before period 2's program's step its first
    /// look is made already, and held to once, and its second is still to be made: so at
    /// the first and last reading of every slice of period 2 it writes in the program's
    /// second look alone, the eighth slice.
    #[test]
    fn a_program_s_observer_program_reads_the_counter_once_and_runs_its_look_in_its_slice() {
        let pages = before_the_program_s_step();
        let mut wrote = 0;
        for seat in Seat::ALL {
            for (place, reading) in crate::readings::edges(2) {
                let reads = Cell::new(0);
                let mut by_program = pages.clone();
                let ending = Program::ProgramObserver(seat).run(&mut by_program, || {
                    reads.set(reads.get() + 1);
                    Reading::from_counter(reading)
                });
                assert_eq!(ending, Ending::Done, "{seat:?} at {reading}");
                assert_eq!(reads.get(), 1, "{seat:?} at {reading}");
                let second_look = 7;
                assert_eq!(
                    by_program != pages,
                    place == second_look,
                    "{seat:?} at {reading}"
                );
                wrote += usize::from(by_program != pages);
            }
        }
        assert_eq!(wrote, 4 * 2);
    }

    #[test]
    fn an_observer_program_reads_the_counter_once_and_runs_what_that_reading_makes_its_own() {
        let side_a = Doing::all().next().unwrap();
        let pages = before_a_step(side_a);
        // Period 2's second looks, still to be made, all four in the seventh slice, after the
        // out slice, and the vote's slice, the ninth, which is no observer's (`programs.md`,
        // "A period, with a program").
        let (second_looks, vote) = (6, 8);
        for seat in Seat::ALL {
            let place = second_looks;
            for count in [first(2, place), first(2, vote) + 1] {
                let reading = Reading::from_counter(count);
                let reads = Cell::new(0);
                let mut by_program = pages.clone();
                let ending = Program::Observer(seat).run(&mut by_program, || {
                    reads.set(reads.get() + 1);
                    reading
                });
                let mut by_observe = pages.clone();
                assert_eq!(ending, observe(&mut by_observe, seat, reading));
                assert!(by_program == by_observe, "{seat:?} at {reading}");
                assert_eq!(reads.get(), 1, "{seat:?} at {reading}");
            }
            let mut looked = pages.clone();
            let ending =
                Program::Observer(seat).run(&mut looked, || Reading::from_counter(first(2, place)));
            assert_eq!(ending, Ending::Done);
            assert!(looked != pages, "{seat:?}");
        }
    }
}
