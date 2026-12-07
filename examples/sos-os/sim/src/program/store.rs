//! The simulator's store for a program's entry: the kernel's scope's memory to read, and
//! the program's to read and write. `period`'s one write has held every write to its one
//! writer and its place's length before it reaches here. A program's piece writes nothing
//! of the kernel's: were one asked, the store refuses it, `OutOfScope`.
//!
//! The kernel's memory is lent to be read alone, so nothing a program's piece does can
//! change a byte of the kernel's scope: that is held by the borrow, not by a test. A landing
//! in an OS member's entry for the program is the runner's, not a piece's, and is put in the
//! kernel's memory outside this store.
//!
//! As the kernel's store, `writes`, it adds what the simulator keeps for testing and
//! nothing the kernel will have (`records/briefs/132`, item 1): it counts the entry's writes
//! against its limit, so an entry ended early has made the first so many and no more; it
//! lists every write with the bytes before and after; it lands a hand right after the write
//! that makes the hand's count; and it runs a look or a step as told, by putting the told
//! answers or body in place of what the piece writes. What it keeps across the entry's
//! pieces is a [`Kept`], which outlives each piece's store, so that between two pieces the
//! runner may land a change the comparison has let in.

use super::hand::{ProgramHand, ProgramHanded};
use super::memory::Program;
use super::told::{Body, ProgramTold};
use super::ProgramWrite;
use crate::memory::Memory;
use crate::outcome::Limit;
use crate::writes::Stop;
use crate::Fault;
use sos_parts::input::TYPED;
use sos_parts::layout::Packed;
use sos_parts::map::Name as KernelName;
use sos_parts::program::{Name, Writer};
use sos_period::program::{self as period, ProgramEntry, ProgramFault};
use sos_period::{Copying, Seen, Store, Writing};
use sos_types::program::{About, First, Second};
use sos_types::{Tick, ANSWER_LEN};

/// What a program's entry keeps across its pieces: its limit and what is left of it, every
/// write made, a hand until it lands, and what it is told, in the period it runs in.
#[derive(Debug)]
pub(super) struct Kept {
    limit: Limit,
    left: Option<usize>,
    made: Vec<ProgramWrite>,
    hand: Option<ProgramHand>,
    handed: ProgramHanded,
    told: ProgramTold,
    now: Tick,
    reached: usize,
}

/// What a program's entry kept, once it is done: its limit, every write made, in order, what
/// became of the hand, and how many times a piece of it asked for a write, a copy or the way
/// in of the kernel's scope, each refused.
pub(super) type Finished = (Limit, Vec<ProgramWrite>, ProgramHanded, usize);

impl Kept {
    /// What an entry run in `now` keeps, which may make `limit` of its writes, with `hand`
    /// to land at its count, told `told`.
    pub(super) fn new(
        limit: Limit,
        hand: Option<ProgramHand>,
        told: ProgramTold,
        now: Tick,
    ) -> Kept {
        let left = match limit {
            Limit::Whole => None,
            Limit::Writes(count) => Some(count),
        };
        Kept {
            limit,
            left,
            made: Vec::new(),
            handed: ProgramHanded::asked(hand.is_some()),
            hand,
            told,
            now,
            reached: 0,
        }
    }

    /// What the entry kept.
    pub(super) fn finish(self) -> Finished {
        (self.limit, self.made, self.handed, self.reached)
    }

    /// What is told in place of `bytes`, written by `by` at `name`.
    fn told<'b>(&self, by: Writer, name: Name, bytes: &'b [u8]) -> Told<'b> {
        match (self.told, name) {
            (ProgramTold::Answers { entry, answers }, _) => {
                let copy = match (entry, name) {
                    (ProgramEntry::About(me), Name::About { by, copy }) if by == me => Some(copy),
                    (ProgramEntry::FirstLook(me), Name::First { by, copy }) if by == me => {
                        Some(copy)
                    }
                    (ProgramEntry::SecondLook(me), Name::Second { by, copy }) if by == me => {
                        Some(copy)
                    }
                    _ => None,
                };
                let Some(copy) = copy else {
                    return Told::Bytes(bytes);
                };
                let verdict = answers.get(copy.index()).copied().flatten();
                match (verdict, name) {
                    (None, _) => Told::Drop,
                    (Some(verdict), Name::About { .. }) => {
                        Told::Answer(About::new(self.now, verdict).encode())
                    }
                    (Some(verdict), Name::First { .. }) => {
                        Told::Answer(First::new(self.now, verdict).encode())
                    }
                    (Some(verdict), _) => Told::Answer(Second::new(self.now, verdict).encode()),
                }
            }
            (ProgramTold::Body(Body::Pattern), Name::Body) if by == Writer::Step => Told::Drop,
            (ProgramTold::Body(Body::Turned), Name::Body) if by == Writer::Step => {
                let mut turned = bytes.to_vec();
                if let Some(first) = turned.first_mut() {
                    *first = !*first;
                }
                Told::Turned(turned)
            }
            _ => Told::Bytes(bytes),
        }
    }
}

/// What the store writes for one write it is handed.
enum Told<'b> {
    /// These bytes.
    Bytes(&'b [u8]),
    /// A told answer.
    Answer([u8; ANSWER_LEN]),
    /// The step's result, turned.
    Turned(Vec<u8>),
    /// Nothing: no write is made, listed or counted.
    Drop,
}

/// The store one piece of a program's entry runs over.
pub(super) struct Both<'m> {
    kernel: &'m Memory,
    program: &'m mut Program,
    kept: &'m mut Kept,
}

impl<'m> Both<'m> {
    /// The store over the kernel's memory, to read, and the program's, keeping `kept`.
    pub(super) fn new(
        kernel: &'m Memory,
        program: &'m mut Program,
        kept: &'m mut Kept,
    ) -> Both<'m> {
        Both {
            kernel,
            program,
            kept,
        }
    }

    /// Lands a hand due before any write. Called once, before the entry reads anything.
    pub(super) fn start(&mut self) -> Result<(), Stop> {
        self.land()
    }

    /// Lands the hand if its count of writes has been made, and only then. It is put with
    /// no writer check, is not listed among the writes and is not counted. It lands once.
    fn land(&mut self) -> Result<(), Stop> {
        let made = self.kept.made.len();
        let Some(hand) = self.kept.hand.take_if(|hand| hand.after() == made) else {
            return Ok(());
        };
        let before = self.program.put(hand.name(), hand.bytes())?;
        self.kept.handed = ProgramHanded::Landed {
            before,
            after: hand.bytes().to_vec(),
        };
        Ok(())
    }

    /// Makes a write of `bytes` at `name` by `by`, with what is told in its place, unless
    /// the limit is reached; lists it; then lands the hand if this write makes its count.
    fn make(&mut self, by: Writer, name: Name, bytes: &[u8]) -> Result<(), Stop> {
        let told = self.kept.told(by, name, bytes);
        let answer;
        let bytes = match &told {
            Told::Drop => return Ok(()),
            Told::Bytes(bytes) => *bytes,
            Told::Turned(turned) => turned.as_slice(),
            Told::Answer(told) => {
                answer = *told;
                &answer
            }
        };
        if self.kept.left == Some(0) {
            return Err(Stop::Limit);
        }
        let before = self.program.put(name, bytes)?;
        self.kept.left = self.kept.left.map(|left| left.saturating_sub(1));
        self.kept.made.push(ProgramWrite {
            by,
            name,
            before,
            after: bytes.to_vec(),
        });
        self.land()
    }
}

/// The kernel's names, read alone.
impl Store for Both<'_> {
    type Stop = Stop;
    type Layout = Packed;

    fn word(&self, name: KernelName) -> Result<[u8; 8], Stop> {
        let bytes = self.kernel.read(name)?;
        <[u8; 8]>::try_from(bytes).map_err(|_| Stop::Fault(Fault::WrongLength { name, length: 8 }))
    }

    fn twice(&self, name: KernelName, into: &mut [u8]) -> Result<Seen, Stop> {
        let bytes = self.kernel.read(name)?;
        if bytes.len() != into.len() {
            return Err(Stop::Fault(Fault::WrongLength {
                name,
                length: into.len(),
            }));
        }
        into.copy_from_slice(bytes);
        Ok(Seen::There)
    }

    fn equal(&self, a: KernelName, b: KernelName) -> Result<bool, Stop> {
        Ok(self.kernel.read(a)? == self.kernel.read(b)?)
    }

    fn write(&mut self, _: Writing<'_>) -> Result<(), Stop> {
        Err(self.out_of_scope())
    }

    fn copy(&mut self, _: Copying) -> Result<(), Stop> {
        Err(self.out_of_scope())
    }

    fn way_in(&mut self, _: &mut [u8; TYPED]) -> Result<usize, Stop> {
        Err(self.out_of_scope())
    }
}

impl Both<'_> {
    /// A write, a copy or the way in of the kernel's scope asked by a program's piece:
    /// counted, and refused.
    fn out_of_scope(&mut self) -> Stop {
        self.kept.reached = self.kept.reached.saturating_add(1);
        Stop::Fault(Fault::OutOfScope)
    }
}

/// The program's names, read and written.
impl period::ProgramStore for Both<'_> {
    fn stop(fault: ProgramFault) -> Stop {
        Stop::Fault(Fault::Program(fault))
    }

    fn program_word(&self, name: Name) -> Result<[u8; 8], Stop> {
        let bytes = self.program.read(name)?;
        <[u8; 8]>::try_from(bytes).map_err(|_| {
            Stop::Fault(Fault::Program(ProgramFault::WrongLength {
                name,
                length: 8,
            }))
        })
    }

    fn program_twice(&self, name: Name, into: &mut [u8]) -> Result<Seen, Stop> {
        let bytes = self.program.read(name)?;
        if bytes.len() != into.len() {
            return Err(Stop::Fault(Fault::Program(ProgramFault::WrongLength {
                name,
                length: into.len(),
            })));
        }
        into.copy_from_slice(bytes);
        Ok(Seen::There)
    }

    fn program_equal(&self, a: Name, b: Name) -> Result<bool, Stop> {
        Ok(self.program.read(a)? == self.program.read(b)?)
    }

    fn program_write(&mut self, writing: period::Writing<'_>) -> Result<(), Stop> {
        self.make(writing.by(), writing.name(), writing.bytes())
    }

    fn program_copy(&mut self, copying: period::Copying) -> Result<(), Stop> {
        let bytes = self.program.read(copying.from())?.to_vec();
        self.make(copying.by(), copying.to(), &bytes)
    }
}
