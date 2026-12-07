//! The talking to the emulator, behind one trait: start it, let the machine go on, stop it,
//! hear its console's bytes, type into its input, let time pass, read its counter and where
//! every hart is, read and write its memory by the machine's own addresses, learn whether it
//! ended well by itself, and end it. `records/briefs/79`,
//! decided 1 and 5; `records/briefs/101`, decided 5.
//!
//! The emulator is [`crate::qemu::Qemu`], the real one, which starts QEMU as the runner
//! does and speaks to its debug stub. The tests have a double of it, `double`, whose
//! machine is the simulator laid at the machine's addresses. The run of the program is
//! written against this trait alone.

use crate::failure::Failure;
use crate::keys::ByKeys;
use crate::stopped::Seen;
use sos_types::HARTS;
use std::path::Path;
use std::time::Duration;

/// What the machine's console said, asked for what it sent next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// Bytes, as they came, in order: never none. Rows have no newline, so nothing is cut
    /// at one and nothing trimmed.
    Bytes(Vec<u8>),
    /// No byte in the time given, or none while the machine was stopped.
    Nothing,
    /// The emulator has ended: the machine stopped itself, and no byte will come.
    Ended,
}

/// An emulator of the machine, running the built kernel.
pub trait Emulator {
    /// Starts the emulator on the kernel's file `kernel`, with the machine stopped before
    /// its first instruction.
    fn start(kernel: &Path) -> Result<Self, Failure>
    where
        Self: Sized;

    /// Lets the machine go on.
    fn go_on(&mut self) -> Result<(), Failure>;

    /// Stops the machine: every hart, and its counter with it.
    fn stop(&mut self) -> Result<(), Failure>;

    /// The bytes the machine sent that the program has not had, every one that has come,
    /// waiting at most `limit` of the host's time for the first while the machine goes on.
    fn heard(&mut self, limit: Duration) -> Result<Heard, Failure>;

    /// While the machine goes on, waits about `counts` of its counter.
    fn pass(&mut self, counts: u64) -> Result<(), Failure>;

    /// The machine's counter, with the machine stopped.
    fn counter(&mut self) -> Result<u64, Failure>;

    /// Where every hart is, with the machine stopped, in the order of the machine's numbers:
    /// its program counter and its general registers.
    fn harts(&mut self) -> Result<[Seen; HARTS], Failure>;

    /// Reads `into.len()` bytes of the machine's memory from address `at`, with the
    /// machine stopped.
    fn read(&mut self, at: usize, into: &mut [u8]) -> Result<(), Failure>;

    /// Writes `bytes` into the machine's memory at address `at`, with the machine stopped.
    fn write(&mut self, at: usize, bytes: &[u8]) -> Result<(), Failure>;

    /// Types `bytes` into the machine's input, with the machine stopped: what H0's drain
    /// takes from, at its next read (`records/briefs/93-handback.md`, try 7). It takes a
    /// [`ByKeys`], which only `keys` makes, in `Keys::type_after`: so only the keeper of the
    /// typing types (`records/briefs/125`, item 4).
    fn type_in(&mut self, by: ByKeys, bytes: &[u8]) -> Result<(), Failure>;

    /// Once the emulator has been heard to end, whether it ended by itself and well: by the
    /// machine's own shutdown, with the emulator's status of success. Waits for it to be gone.
    fn ended_well(&mut self) -> Result<bool, Failure>;

    /// Ends the emulator, and waits for it to be gone.
    fn end(&mut self) -> Result<(), Failure>;

    /// How long the machine has been stopped in all, by the host's clock.
    fn stopped_for(&self) -> Duration;
}
