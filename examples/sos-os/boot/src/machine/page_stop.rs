//! The stop in boot's first code page, as boot reaches it: where every stop of boot's ends,
//! and the trap address boot's last act writes. `harts.md`, "The harts": boot's first code
//! page is a jump, where the firmware enters, and a way to one stop that touches no memory;
//! that stop is the one piece of boot a hart can run after boot is over.
//!
//! A stop of boot's prints its line and asks the firmware to shut the machine down; if the
//! firmware refuses, or if what boot's entries call ever came back, the hart goes on to that
//! page's stop and waits there for ever, every interrupt closed. So a hart of the machine
//! that waits for ever in boot waits at one place, which the tool beside the machine knows
//! from the library's `boot_page`, and no other wait of boot's is left to be told from a
//! hart that runs (`records/briefs/106`, items 2 and 4).

use sos_kernel::boot_page;
use sos_parts::address::KERNEL_AT;

/// Where the stop in boot's first code page lies in the machine's memory, as boot's compiling
/// works it out: what boot's last act makes the trap address, and where every stop of boot's
/// ends. The code carries it to its link as `leaving_stop`, and the link holds it to the stop
/// of the page it lays.
pub const STOP_AT: usize = match KERNEL_AT.checked_add(boot_page::STOP) {
    Some(at) => at,
    None => panic!("the first code page's stop is past the machine's numbers"),
};

/// Goes to the stop in boot's first code page, and never comes back.
///
/// SAFETY: the function is naked, so it has no prologue, and its only body is the assembly
/// below, which writes `t0` alone, a temporary nothing after reads, and jumps. It is entered
/// from boot, on the one hart that runs boot, with translation off, as boot has it from its
/// first instruction to its last, so `STOP_AT` is the place in the machine's memory where
/// the page's stop lies, which the build lays from the library's `boot_page` and the link
/// holds. That stop closes every interrupt, touches no memory and waits for ever; a hart
/// that comes back from its wait goes back to it.
#[unsafe(naked)]
pub extern "C" fn page_stop() -> ! {
    core::arch::naked_asm!("li t0, {stop}", "jr t0", stop = const STOP_AT)
}
