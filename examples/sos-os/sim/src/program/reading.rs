//! The store H0's send reads in a system with a program (`records/briefs/141`, decided 5):
//! the kernel's store the send runs over, every read handed on to it, and the program's
//! memory beside it, lent to be read alone. The send writes nothing, so every write, copy
//! and way in asked through it is refused, `OutOfScope`: no piece can change a byte of the
//! program's through the send, which the borrow holds.

use super::memory::Program;
use crate::writes::Stop;
use crate::Fault;
use sos_parts::input::TYPED;
use sos_parts::map::Name as KernelName;
use sos_parts::paged::WORD_LEN;
use sos_parts::program::Name;
use sos_period::program::{self as period, ProgramFault};
use sos_period::{Copying, Seen, Store, Writing};

/// The kernel's store `kernel`, and the program's memory to read beside it.
pub(crate) struct Reading<'s, S> {
    kernel: &'s S,
    program: &'s Program,
}

impl<'s, S> Reading<'s, S> {
    /// Over `kernel`, with `program` beside it.
    pub(crate) const fn new(kernel: &'s S, program: &'s Program) -> Reading<'s, S> {
        Reading { kernel, program }
    }
}

impl<S: Store<Stop = Stop>> Store for Reading<'_, S> {
    type Stop = Stop;
    type Layout = S::Layout;

    fn word(&self, name: KernelName) -> Result<[u8; WORD_LEN], Stop> {
        self.kernel.word(name)
    }

    fn twice(&self, name: KernelName, into: &mut [u8]) -> Result<Seen, Stop> {
        self.kernel.twice(name, into)
    }

    fn equal(&self, a: KernelName, b: KernelName) -> Result<bool, Stop> {
        self.kernel.equal(a, b)
    }

    fn write(&mut self, _: Writing<'_>) -> Result<(), Stop> {
        Err(Stop::Fault(Fault::OutOfScope))
    }

    fn copy(&mut self, _: Copying) -> Result<(), Stop> {
        Err(Stop::Fault(Fault::OutOfScope))
    }

    fn way_in(&mut self, _: &mut [u8; TYPED]) -> Result<usize, Stop> {
        Err(Stop::Fault(Fault::OutOfScope))
    }
}

impl<S: Store<Stop = Stop>> period::ProgramStore for Reading<'_, S> {
    fn stop(fault: ProgramFault) -> Stop {
        Stop::Fault(Fault::Program(fault))
    }

    fn program_word(&self, name: Name) -> Result<[u8; WORD_LEN], Stop> {
        let bytes = self.program.read(name)?;
        <[u8; WORD_LEN]>::try_from(bytes).map_err(|_| {
            Stop::Fault(Fault::Program(ProgramFault::WrongLength {
                name,
                length: WORD_LEN,
            }))
        })
    }

    fn program_twice(&self, name: Name, into: &mut [u8]) -> Result<Seen, Stop> {
        let bytes = self.program.read(name)?;
        let to = into
            .get_mut(..)
            .filter(|to| to.len() == bytes.len())
            .ok_or(Stop::Fault(Fault::Program(ProgramFault::WrongLength {
                name,
                length: bytes.len(),
            })))?;
        to.copy_from_slice(bytes);
        Ok(Seen::There)
    }

    fn program_equal(&self, a: Name, b: Name) -> Result<bool, Stop> {
        Ok(self.program.read(a)? == self.program.read(b)?)
    }

    fn program_write(&mut self, _: period::Writing<'_>) -> Result<(), Stop> {
        Err(Stop::Fault(Fault::OutOfScope))
    }

    fn program_copy(&mut self, _: period::Copying) -> Result<(), Stop> {
        Err(Stop::Fault(Fault::OutOfScope))
    }
}
