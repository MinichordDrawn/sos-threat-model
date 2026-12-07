//! A program's memory in the simulator: one run of bytes, `PROGRAM_MAP_LEN` long, cut by
//! `parts`' map of a program, laid beside the kernel's scope's for a system that has one.
//! Every read and write is by name, and nothing here checks who writes: that is `period`'s.

use crate::Fault;
use sos_parts::program::{Name, ProgramRow, PROGRAM_MAP_LEN};
use sos_period::program::program_at_boot;

/// The program of a system that has one: its row, and every stored byte of its scope.
#[derive(Clone, Debug)]
pub(crate) struct Program {
    row: &'static ProgramRow,
    bytes: [u8; PROGRAM_MAP_LEN],
}

/// Two programs are alike where their stored bytes are: the row is code and data the
/// system was begun with, the same for both in every comparison the tests make.
impl PartialEq for Program {
    fn eq(&self, other: &Program) -> bool {
        self.bytes == other.bytes
    }
}

impl Eq for Program {}

impl Program {
    /// The program of `row` at boot: every name filled as `period` says.
    pub(crate) fn boot(row: &'static ProgramRow) -> Result<Program, Fault> {
        let mut program = Program {
            row,
            bytes: [0; PROGRAM_MAP_LEN],
        };
        for name in Name::all() {
            program_at_boot(row, name, program.place_mut(name)?).map_err(Fault::Program)?;
        }
        Ok(program)
    }

    /// Its row.
    pub(crate) const fn row(&self) -> &'static ProgramRow {
        self.row
    }

    /// Every stored byte of the program's scope, in the order of its map.
    pub(crate) const fn bytes(&self) -> &[u8; PROGRAM_MAP_LEN] {
        &self.bytes
    }

    /// The bytes at `name`'s place.
    pub(crate) fn read(&self, name: Name) -> Result<&[u8], Fault> {
        let place = name.place();
        self.bytes
            .get(place.offset()..place.end())
            .ok_or(Fault::NoProgram)
    }

    /// `name`'s place, to fill at boot.
    fn place_mut(&mut self, name: Name) -> Result<&mut [u8], Fault> {
        let place = name.place();
        self.bytes
            .get_mut(place.offset()..place.end())
            .ok_or(Fault::NoProgram)
    }

    /// Puts `bytes` at `name`'s place with no check of who writes, and gives back what was
    /// there. Bytes not of the place's length are refused and change nothing.
    pub(crate) fn put(&mut self, name: Name, bytes: &[u8]) -> Result<Vec<u8>, Fault> {
        let target = self.place_mut(name)?;
        if target.len() != bytes.len() {
            return Err(Fault::Program(
                sos_period::program::ProgramFault::WrongLength {
                    name,
                    length: bytes.len(),
                },
            ));
        }
        let before = target.to_vec();
        target.copy_from_slice(bytes);
        Ok(before)
    }
}
