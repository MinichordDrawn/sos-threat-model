//! The machine's memory as the program read it, name by name: every name of the map, at
//! its place on the machine and of its length there, from [`crate::lies`]; and every name of
//! the machine's program's map, by [`crate::lies::lies_program`] (`records/briefs/135`,
//! decided 9). `protocol.md`, "Everything that is stored"; `programs.md`, "Everything
//! stored for a program". Read with the machine stopped, and kept as bytes: a typed value
//! exists only where a difference is said, by the decoders of `types`.

use crate::emulator::Emulator;
use crate::failure::Failure;
use crate::lies::{lies, lies_program, Span};
use sos_parts::map::Name;
use sos_parts::program::Name as ProgramName;

/// Every name's bytes on the machine, in the order of the names, the kernel's scope's and
/// the program's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Memory {
    /// Each name of the kernel's scope with its bytes, in the order of [`Name::all`].
    pub(crate) names: Vec<(Name, Vec<u8>)>,
    /// Each name of the program's with its bytes, in the order of [`ProgramName::all`].
    pub(crate) program: Vec<(ProgramName, Vec<u8>)>,
}

impl Memory {
    /// Reads every name from `emulator`, whose machine is stopped.
    pub fn read(emulator: &mut impl Emulator) -> Result<Memory, Failure> {
        let names = Name::all()
            .map(|name| Ok((name, read_span(emulator, lies(name).machine)?)))
            .collect::<Result<_, Failure>>()?;
        let program = ProgramName::all()
            .map(|name| Ok((name, read_span(emulator, lies_program(name).machine)?)))
            .collect::<Result<_, Failure>>()?;
        Ok(Memory { names, program })
    }

    /// The bytes of `name`. Every name was read, so none is missing.
    pub fn get(&self, name: Name) -> &[u8] {
        self.names
            .iter()
            .find(|(one, _)| *one == name)
            .map_or(&[], |(_, bytes)| bytes.as_slice())
    }

    /// The bytes of the program's `name`. Every name was read, so none is missing.
    pub fn get_program(&self, name: ProgramName) -> &[u8] {
        self.program
            .iter()
            .find(|(one, _)| *one == name)
            .map_or(&[], |(_, bytes)| bytes.as_slice())
    }

    /// How many bytes were read in all.
    pub fn length(&self) -> usize {
        let kernel = self.names.iter().map(|(_, bytes)| bytes.len());
        let program = self.program.iter().map(|(_, bytes)| bytes.len());
        kernel.chain(program).fold(0, usize::saturating_add)
    }
}

/// The bytes of `span`, read from `emulator`.
fn read_span(emulator: &mut impl Emulator, span: Span) -> Result<Vec<u8>, Failure> {
    let mut bytes = vec![0; span.length];
    emulator.read(span.at, &mut bytes)?;
    Ok(bytes)
}
