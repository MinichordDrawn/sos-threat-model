//! A store for the tests of a program's pieces: the kernel's memory as the crate's plain
//! store holds it, to be read alone, and the program's as one array cut by `parts`' map of a
//! program, written in order, with a count after which it refuses every write, and names of
//! the program's a test may make copy out unlike, so that a reader finds them not there. It
//! runs a
//! period with a program, the kernel's entries by the crate's own `run_entry` over the plain
//! store and the program's piece by piece, each begun as `program_begins` says. It is test
//! code and no part of the crate.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

extern crate std;

use super::{
    program_at_boot, program_begins, run_program_piece, with_a_program, Call, ProgramDid,
    ProgramEntry, ProgramFault, ProgramPiece, ProgramStore, Scoped,
};
use crate::plain::{now, Plain, Stop as KernelStop};
use crate::{run_entry, Begins, Copying, End, Fault, Period, Seen, Store, Writing};
use sos_parts::input::TYPED;
use sos_parts::layout::Packed;
use sos_parts::map::Name as KernelName;
use sos_parts::paged::WORD_LEN;
use sos_parts::program::{Name, ProgramRow, Writer, PROGRAM_MAP_LEN};
use std::vec::Vec;

/// Why the store stopped a piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stop {
    /// The plain store of the kernel's memory stopped it.
    Kernel(KernelStop),
    /// A fault of `period`'s about a program's things.
    Program(ProgramFault),
    /// A write, a copy or the way in of the kernel's scope, asked by a program's piece.
    OutOfScope,
    /// The store refused the write: its count was reached.
    Refused,
}

impl From<Fault> for Stop {
    fn from(fault: Fault) -> Stop {
        Stop::Kernel(KernelStop::Fault(fault))
    }
}

/// The kernel's memory and the program's, the program's writes in order, and the count of
/// them after which it refuses; and what the kernel's way in answers its drain.
#[derive(Clone, Debug)]
pub(super) struct Both {
    /// The kernel's memory.
    pub(super) kernel: Plain,
    program: [u8; PROGRAM_MAP_LEN],
    writes: Vec<(Writer, Name)>,
    refuse_after: Option<usize>,
    answer: (usize, [u8; TYPED]),
    /// The program's names whose two copyings-out differ, so each is not there.
    unlike: Vec<Name>,
}

/// What the way in answers where nothing is typed: none, and bytes no drain keeps.
const NOTHING_TYPED: (usize, [u8; TYPED]) = (0, [0xEE; TYPED]);

/// What the way in answers in the first period of [`Both::before`]: a space, which chooses
/// the counter from the menu at boot, so that it is shown from the first round on.
const CHOOSING: (usize, [u8; TYPED]) = (1, [b' '; TYPED]);

impl Both {
    /// Both scopes at boot, the program `row`'s.
    pub(super) fn boot(row: &ProgramRow) -> Both {
        let mut program = [0; PROGRAM_MAP_LEN];
        for name in Name::all() {
            let place = name.place();
            program_at_boot(row, name, &mut program[place.offset()..place.end()]).unwrap();
        }
        Both {
            kernel: Plain::boot(),
            program,
            writes: Vec::new(),
            refuse_after: None,
            answer: NOTHING_TYPED,
            unlike: Vec::new(),
        }
    }

    /// The same memory, with the program's `name` copying out unlike: its two copyings-out
    /// differ, so a reader finds it not there.
    pub(super) fn unlike(mut self, name: Name) -> Both {
        self.unlike.push(name);
        self
    }

    /// The bytes at a program's name.
    pub(super) fn get(&self, name: Name) -> &[u8] {
        let place = name.place();
        &self.program[place.offset()..place.end()]
    }

    /// Puts `bytes` at a program's name with no writer, as a test's hand would.
    pub(super) fn put(&mut self, name: Name, bytes: &[u8]) {
        let place = name.place();
        self.program[place.offset()..place.end()].copy_from_slice(bytes);
    }

    /// The program's writes made since the list was last cleared, in order.
    pub(super) fn writes(&self) -> &[(Writer, Name)] {
        &self.writes
    }

    /// The same memory, with no writes listed, refusing every write of the program's after
    /// `count` more.
    pub(super) fn refusing_after(&self, count: Option<usize>) -> Both {
        Both {
            kernel: self.kernel.refusing_after(None),
            program: self.program,
            writes: Vec::new(),
            refuse_after: count,
            answer: self.answer,
            unlike: self.unlike.clone(),
        }
    }

    /// Runs the kernel's `entry` in `now`, whole, its way in answering as this store's does.
    pub(super) fn kernel_entry(&mut self, now: Period, entry: crate::Entry) {
        let (count, bytes) = self.answer;
        self.kernel = self.kernel.refusing_after(None).answering(count, bytes);
        run_entry(&mut self.kernel, now, entry).unwrap();
    }

    /// Runs the program's `entry` of `row` in `now`, its pieces one after another, each
    /// asked first how it is begun, the step calling in the first half of its slice: what
    /// each piece run did, and what stopped it, if anything did.
    pub(super) fn program_entry(
        &mut self,
        now: Period,
        row: &ProgramRow,
        entry: ProgramEntry,
    ) -> (Vec<ProgramDid>, Option<Stop>) {
        let mut did = Vec::new();
        let mut next = Some(entry.first_piece());
        while let Some(piece) = next {
            if program_begins(self, piece).unwrap() == Begins::NotEntered {
                break;
            }
            let ran = run_program_piece(self, now, row, piece);
            did.push(ran.did);
            next = match ran.end {
                End::GoesOn if piece == ProgramPiece::Step => {
                    Some(ProgramPiece::Copy(Call::InFirstHalf))
                }
                End::GoesOn => piece.next(),
                End::Ends => None,
                End::Stopped(stop) => return (did, Some(stop)),
            };
        }
        (did, None)
    }

    /// Runs every entry of a period with a program, of `row`, in period `period`, that `run`
    /// is true of, in the period's order.
    pub(super) fn period_where(
        &mut self,
        period: u64,
        row: &ProgramRow,
        run: impl Fn(Scoped) -> bool,
    ) {
        for entry in with_a_program().filter(|entry| run(*entry)) {
            match entry {
                Scoped::Kernel(entry) => self.kernel_entry(now(period), entry),
                Scoped::Program(entry) => {
                    let (_, stop) = self.program_entry(now(period), row, entry);
                    assert_eq!(stop, None, "{entry:?}");
                }
            }
        }
    }

    /// Both scopes booted and run whole, the program `row`'s, through `periods` clean
    /// periods, a space typed in the first so that the counter is chosen and shown from the
    /// first round, then through every entry of the next period before the program's `entry`.
    /// Its list of writes is empty.
    pub(super) fn before(periods: u64, row: &ProgramRow, entry: ProgramEntry) -> Both {
        Both::before_scoped(periods, row, Scoped::Program(entry))
    }

    /// As [`Both::before`], brought to any entry of either scope, `entry`: H0's send, say.
    pub(super) fn before_scoped(periods: u64, row: &ProgramRow, entry: Scoped) -> Both {
        let mut both = Both::boot(row);
        for period in 1..=periods {
            both.answer = if period == 1 { CHOOSING } else { NOTHING_TYPED };
            both.period_where(period, row, |_| true);
        }
        both.answer = NOTHING_TYPED;
        let at = with_a_program().position(|one| one == entry).unwrap();
        let next = periods + 1;
        both.period_where(next, row, |one| {
            with_a_program().position(|other| other == one).unwrap() < at
        });
        both.refusing_after(None)
    }
}

/// The kernel's names, read alone: a program's piece writes none of them.
impl Store for Both {
    type Stop = Stop;
    type Layout = Packed;

    fn word(&self, name: KernelName) -> Result<[u8; WORD_LEN], Stop> {
        self.kernel.word(name).map_err(Stop::Kernel)
    }

    fn twice(&self, name: KernelName, into: &mut [u8]) -> Result<Seen, Stop> {
        self.kernel.twice(name, into).map_err(Stop::Kernel)
    }

    fn equal(&self, a: KernelName, b: KernelName) -> Result<bool, Stop> {
        self.kernel.equal(a, b).map_err(Stop::Kernel)
    }

    fn write(&mut self, _: Writing<'_>) -> Result<(), Stop> {
        Err(Stop::OutOfScope)
    }

    fn copy(&mut self, _: Copying) -> Result<(), Stop> {
        Err(Stop::OutOfScope)
    }

    fn way_in(&mut self, _: &mut [u8; TYPED]) -> Result<usize, Stop> {
        Err(Stop::OutOfScope)
    }
}

impl Both {
    /// Writes `bytes` at `name` as `by`: refused past the count, then made and listed.
    fn make(&mut self, by: Writer, name: Name, bytes: &[u8]) -> Result<(), Stop> {
        if Some(self.writes.len()) == self.refuse_after {
            return Err(Stop::Refused);
        }
        let place = name.place();
        self.program[place.offset()..place.end()].copy_from_slice(bytes);
        self.writes.push((by, name));
        Ok(())
    }
}

/// The program's names, read and written.
impl ProgramStore for Both {
    fn stop(fault: ProgramFault) -> Stop {
        Stop::Program(fault)
    }

    fn program_word(&self, name: Name) -> Result<[u8; WORD_LEN], Stop> {
        Ok(self.get(name).try_into().unwrap())
    }

    fn program_twice(&self, name: Name, into: &mut [u8]) -> Result<Seen, Stop> {
        into.copy_from_slice(self.get(name));
        if self.unlike.contains(&name) {
            return Ok(Seen::NotThere);
        }
        Ok(Seen::There)
    }

    fn program_equal(&self, a: Name, b: Name) -> Result<bool, Stop> {
        Ok(self.get(a) == self.get(b))
    }

    fn program_write(&mut self, writing: super::Writing<'_>) -> Result<(), Stop> {
        self.make(writing.by(), writing.name(), writing.bytes())
    }

    fn program_copy(&mut self, copying: super::Copying) -> Result<(), Stop> {
        let bytes: Vec<u8> = self.get(copying.from()).to_vec();
        self.make(copying.by(), copying.to(), &bytes)
    }
}
