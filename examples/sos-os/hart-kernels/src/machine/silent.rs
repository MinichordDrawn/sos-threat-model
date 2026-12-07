//! The silent stop: the routine every stop this kernel's own code makes on its stack ends in.
//! `edge.md`, "The device, and its hart": a hart that stops sends nothing; its reason goes
//! into four registers, by one routine, and waits for ever with every interrupt closed; it
//! is read from outside the machine.
//!
//! [`silent`] takes interrupts closed and the four registers the library's stop gave for the
//! reason, `sos_kernel::silent::Registers`, which only `silent::registers` of a reason makes,
//! and hands them to the routine, which never comes back. The routine is the library for
//! the machine's `silent_stop!`, written once there, laid at `hart_layout::SILENT` in this
//! kernel's first code page, an item of [`silent`]'s body so that nothing else can call it,
//! and held to the library's type of it, `silent::Routine`, which takes four words a reason
//! gave.

use super::interrupts::Closed;
use sos_kernel::silent::{Loaded, Registers, Routine};

/// Stops this hart silent, its interrupts `closed`, with `registers` the four its reason
/// gave: they are loaded into the four registers the library names, and the hart waits for
/// ever with every interrupt closed.
pub fn silent(_closed: Closed, registers: Registers) -> ! {
    /// The silent stop itself.
    ///
    /// SAFETY: the function is naked, so it has no prologue, and its only body is the
    /// library for the machine's `silent_stop!`, which never returns. It loads, stores and
    /// calls nothing, so it touches no memory of any hart's; it writes four general registers,
    /// `t3` to `t6`, from `a0` to `a3`, where the C convention hands it its four words, and
    /// returns to nothing, so nothing relies on any register. Then it clears the status's bit
    /// that opens interrupts, writes zero to the register of open interrupts and, where the
    /// machine has the hypervisor's registers, a guest's, and waits for ever at `wfi`; no
    /// instruction of it can fault, and with every interrupt closed no trap is taken there.
    /// It is assembled with no compressed instruction and nothing the linker may shorten. Its
    /// section is `.text.silent`, which `hart.ld` places at `hart_layout::SILENT` in the
    /// kernel's first code page; nothing else is in that section, and boot's build and boot
    /// hold every instruction of it there, by reading that page. It is an item of this
    /// function's body, so nothing else can call it.
    #[unsafe(naked)]
    #[unsafe(link_section = ".text.silent")]
    extern "C" fn routine(number: Loaded, first: Loaded, second: Loaded, third: Loaded) -> ! {
        sos_machine::silent_stop!()
    }
    const _: Routine = routine;
    let [number, first, second, third] = registers.loaded();
    routine(number, first, second, third)
}
