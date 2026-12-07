//! Interrupts closed and open, as values, one at a time: the closing of interrupts, and the
//! opening of the timer for a kernel's piece. `spaces.md`, "At a trap": a kernel piece
//! opens the timer's interrupt as its first act, before it reads memory or the clock, so
//! that the edge ends it wherever it is; "Once in a period": every way to a stop closes
//! interrupts as its first act. `records/briefs/71`, decided 1: each entry of a kernel is
//! handed one value that says interrupts are closed, made in one place for that entry and
//! by nothing else; opening uses it up and gives the open one, closing uses the open one up
//! and gives the closed one, and nothing closes or opens from nothing.
//!
//! [`Closed`] is made in one place, the private `closed`, after the closing has run, and
//! reached only from a value used up: from an entry's [`ClosedByEntry`], by [`entered`];
//! from a panic's information, which only the language hands the panic handler, by
//! [`panicked`]; or from an [`Open`], by [`close`]. [`Open`] is made only by [`open`], from
//! a `Closed`. None of the four is `Copy` or `Clone`, and none has a value made anywhere
//! else: no file of the kernel's can write one, and the kernels' build refuses the ways to
//! make one from bits. So in each try there is one of `Closed` and `Open` at a time: no
//! second `Closed` lives across an opening, no `Open` past a closing, and a stop, which
//! takes a `Closed`, cannot be handed one while interrupts are open. Nothing closes them for
//! good with no value: a kernel says no `Halts` to the library for the machine, which alone
//! asks a program to turn its interrupts off from nothing, and every stop of a kernel takes
//! a `Closed` and ends in the silent stop (`records/briefs/106`, item 4).
//!
//! Each of the two routines of the first code page lies as an item inside the one function
//! that runs it, the closing in `closed` and the opening in [`open`], so neither function
//! can call the other's: changed over, they do not compile, and one that called neither
//! would leave its routine used by nothing, which the build refuses.
//!
//! The trap address is the ordinary entry exactly while a trap may be an edge, so each of
//! the two routines writes it together with what it does to interrupts. The opening makes
//! the ordinary trap entry the trap address and opens interrupts, of which the timer's alone
//! is open in `sie`. The closing closes interrupts and makes the trap address the entry's
//! stop on no stack, so a fault in a stop ends there and not in the entry again. Each lies
//! in the kernel's first code page, at `hart_layout::OPEN` and `hart_layout::CLOSE`: no
//! other instruction of a kernel writes the trap address or the status but those of the
//! page.

use super::handed::HANDED;
use core::panic::PanicInfo;
use sos_kernel::hart_layout::TRAP_STOP;
use sos_kernel::registers::SIE;

/// Interrupts closed, with the entry's stop on no stack the trap address: what the closing
/// gives, and nothing else. Every act that must be made closed takes it: a stop, the wait,
/// the way into user mode, the line, the timer.
pub struct Closed(());

/// The timer's interrupt open, with the ordinary trap entry the trap address: what the
/// opening gives, from interrupts closed. A kernel's piece, and the two comparisons before
/// an owner's, are made with it.
pub struct Open(());

/// Interrupts closed by an entry's routine in the first code page, as the routine hands
/// them to its Rust half: the routine a hart begins at, the ordinary trap entry, and the
/// routine between two pieces each close interrupts, or are entered with them closed, and
/// call or jump to their Rust half, which takes this as the argument after its own. It is
/// laid as a register's word, the one the routine leaves in that place, which nothing reads.
/// No Rust code of the kernel's makes one: its field is this module's alone, and the
/// kernels' build refuses the ways to make one from bits. Each entry's Rust half uses its
/// one up, by [`entered`].
#[repr(transparent)]
pub struct ClosedByEntry(u64);

/// The `Closed` an entry is handed: its routine's [`ClosedByEntry`], used up. The closing
/// runs again first, so that what the entry is handed is what the closing gives, as it was
/// before an entry was handed anything: it changes nothing on the machine, where interrupts
/// are closed already and the trap address is already the entry's stop.
pub fn entered(by: ClosedByEntry) -> Closed {
    let ClosedByEntry(_word) = by;
    closed()
}

/// The `Closed` a panic is handed: the closing, run as the panic handler's first act. It
/// takes the panic's information, which only the language makes and hands only the panic
/// handler, so nothing else can ask for it.
pub fn panicked(_info: &PanicInfo) -> Closed {
    closed()
}

/// Closes interrupts again, from `open`, which it uses up: with the entry's stop on no stack
/// the trap address. From here no trap of the timer is taken, and a fault ends on no stack.
pub fn close(open: Open) -> Closed {
    let Open(()) = open;
    closed()
}

/// Closes interrupts, with the entry's stop on no stack the trap address, and gives the one
/// value that says so: the one place a `Closed` is made.
fn closed() -> Closed {
    /// The closing itself.
    ///
    /// SAFETY: the function is naked, so it has no prologue, and its only body is the
    /// assembly below, which ends in `ret` to its caller. It loads, stores and calls
    /// nothing, and writes `t0` alone of the general registers, which the C convention lets
    /// a callee change. Its first instruction clears the one bit of the status that opens
    /// interrupts, so no trap of the timer is taken after it; then it writes the trap
    /// address with the entry's stop on no stack as linked, a number the compiler works out
    /// from which hart the kernel is, which this kernel's own table maps to this kernel's
    /// own code, and which loads, stores and calls nothing. A hart's registers are its own,
    /// so nothing another hart does reaches them. A trap before its first instruction, with
    /// interrupts open, comes to the trap entry, which begins afresh: what was to be made
    /// closed is lost, as `spaces.md` says of the few instructions before a stop's first
    /// act. It is assembled with no compressed instruction and nothing the linker may
    /// shorten. Its section is `.text.close`, which `hart.ld` places at `hart_layout::CLOSE`
    /// in the kernel's first code page; nothing else is in that section, and boot's build
    /// holds every instruction of it there, by reading that page as built. It is an item of
    /// this function's body, so nothing else can call it.
    #[unsafe(naked)]
    #[unsafe(link_section = ".text.close")]
    extern "C" fn closing() {
        core::arch::naked_asm!(
            ".option push",
            ".option norvc",
            ".option norelax",
            "csrci sstatus, {interrupts}",
            "li t0, {ordinary} + {stop_at}",
            "csrw stvec, t0",
            "ret",
            ".option pop",
            ordinary = const HANDED.ordinary,
            stop_at = const TRAP_STOP,
            interrupts = const SIE,
        )
    }
    closing();
    Closed(())
}

/// Opens the timer's interrupt, from `closed`, which it uses up, with the ordinary trap
/// entry the trap address. From here the edge can end whatever runs, at any instruction,
/// and the trap entry goes back to nothing.
pub fn open(closed: Closed) -> Open {
    /// The opening itself.
    ///
    /// SAFETY: the function is naked, so it has no prologue, and its only body is the
    /// assembly below, which ends in `ret` to its caller. It loads, stores and calls
    /// nothing, and writes `t0` alone of the general registers, which the C convention lets
    /// a callee change. It writes the trap address with the ordinary trap entry's address as
    /// linked, a number the compiler works out from which hart the kernel is, which this
    /// kernel's own table maps to this kernel's own code; and then sets the one bit of the
    /// status that opens interrupts. Every entry wrote the register of open interrupts with
    /// the timer's bit alone, so only the timer's trap can be taken from here, at any
    /// instruction, and it comes to the trap entry, which begins afresh and returns to
    /// nothing: the caller relies on nothing after a trap. A hart's registers are its own,
    /// so nothing another hart does reaches them. It is assembled with no compressed
    /// instruction and nothing the linker may shorten. Its section is `.text.open`, which
    /// `hart.ld` places at `hart_layout::OPEN` in the kernel's first code page; nothing else
    /// is in that section, and boot's build holds every instruction of it there, by reading
    /// that page as built. It is an item of this function's body, so nothing else can call
    /// it.
    #[unsafe(naked)]
    #[unsafe(link_section = ".text.open")]
    extern "C" fn opening() {
        core::arch::naked_asm!(
            ".option push",
            ".option norvc",
            ".option norelax",
            "li t0, {ordinary}",
            "csrw stvec, t0",
            "csrsi sstatus, {interrupts}",
            "ret",
            ".option pop",
            ordinary = const HANDED.ordinary,
            interrupts = const SIE,
        )
    }
    let Closed(()) = closed;
    opening();
    Open(())
}
