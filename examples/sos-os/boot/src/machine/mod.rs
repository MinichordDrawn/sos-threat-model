//! What is boot's alone on the machine: built only for it, never on the host. `design.md`,
//! "How it is built and tested", stage 2, and "What nothing watches": boot stands on the
//! firmware, OpenSBI, the counter and the timer. `harts.md`, "The harts": boot is a program
//! of its own, and no kernel; it runs with translation off from its first instruction to its
//! last, runs no entry and takes no edge, and once it has asked for the other harts it goes
//! to its own hart's kernel, as they begin in theirs.
//!
//! Boot's first code page, where the firmware enters, is no code of this module's: the
//! build lays it from the library's `boot_page`, a jump to [`entry`] and stops.
//!
//! - [`entry`]: the first instructions past that page: the hart's registers taken, the
//!   stack set, and the firmware's two registers handed on as the first value of boot's
//!   chain.
//! - [`boot`]: boot's first function, its steps in order, the library's chain.
//! - [`memory`]: the pages at the machine's own addresses, boot's way to them by places.
//! - [`laid`]: the fifteen images boot was laid with, each lent whole, in bulk, where it
//!   lies, and the fifteen numbers its build worked out from the files it laid.
//! - [`below`]: the page below boot's stack, at the machine's own address, which boot lays
//!   with a pattern as its first act on its stack and holds to it as its last before it
//!   leaves.
//! - [`ordered`]: boot's request of the machine for order, which the chain makes after its
//!   looks and before its lines.
//! - [`hsm`]: asking the firmware to start a hart, at its own kernel's routine.
//! - [`firmware`]: boot's other calls of the firmware, a line, the timer and the shutdown.
//! - [`leave`]: the booting hart going to its own kernel's routine, its trap address made
//!   the first code page's stop first.
//! - [`page_stop`]: the stop in boot's first code page, as boot reaches it: where every stop
//!   of boot's ends.
//! - [`boot_trap`]: boot's own trap entry, which touches no page table, prints and stops.
//! - [`at_entry`]: the registers boot writes first, each whole.
//! - [`trap_address`]: boot's own trap address.
//! - [`program`]: what boot says of itself to the library for the machine, and its console.
//! - [`interrupt`]: interrupts off.
//! - [`stopping`]: stopping the machine, by `sos_kernel::stop`.
//! - [`panic`]: a panic stops the machine with one line.
//!
//! What boot and the kernels both need of the machine is the library for the machine,
//! `sos_machine`, which both use: why a hart trapped, the console of boot's lines, what
//! boot's stop needs, the pages in one view, the one list of registers every entry writes,
//! and the stop on no stack. It makes no call of the firmware: each program makes its own,
//! boot by `firmware` and `hsm` (`records/briefs/63`, decided 3). Boot takes no file from
//! outside its own `src/`, which its build holds.

mod at_entry;
mod below;
mod boot;
mod boot_trap;
mod entry;
mod firmware;
mod hsm;
mod interrupt;
mod laid;
mod leave;
mod memory;
mod ordered;
mod page_stop;
mod panic;
mod program;
mod stopping;
mod trap_address;
