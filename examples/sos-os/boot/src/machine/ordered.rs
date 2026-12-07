//! Boot's request of the machine for order, the step after its look at the kernels and the
//! programs and before its lines. `harts.md`, "Boot", step 4: boot asks the machine for
//! order, so that everything it stored is made before any hart is asked for.
//!
//! [`fence`] is the request alone. The library's `started::order` calls it, once, and only
//! with the link that boot's look at the kernels and the programs gives, which is handed in
//! turn what only the copy to the references gives, and so back through the tables, the
//! fill and the first look; and gives the ordered link, which only it makes and which
//! boot's lines take. So the order is asked for after boot's last store to anything another
//! hart reads, and before the firmware is asked to start any hart, which only the lines'
//! said link lets boot ask. Boot stores nothing another hart reads after it: its lines lie
//! on its own stack.

/// Asks the machine for order: every load and store of boot's before it is seen by every
/// hart before any after it.
pub fn fence() {
    // SAFETY: `fence rw, rw` loads and stores nothing and changes no register; it has every
    // load and store of this hart before it seen by every hart before any after it. It is
    // not given `nomem`, so the compiler moves no load or store across it. Boot runs on one
    // hart, the only one the firmware has started, when the library's chain calls it: no
    // other hart runs yet to see anything part made. That each that boot asks for later sees,
    // by this, every stored thing, table and reference boot made is read from the machine's
    // rules, and is believed (`harts.md`, "Boot"): on the emulator its absence was not seen.
    unsafe { core::arch::asm!("fence rw, rw", options(nostack, preserves_flags)) }
}
