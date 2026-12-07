//! Boot's first instructions past its first code page. `design.md`, "What nothing watches":
//! the firmware starts boot, and the hart's registers are checked by nothing, so boot sets
//! the ones it relies on before anything else.
//!
//! The firmware enters boot at the start `parts` names, the first instruction of boot's
//! first code page, which the build lays from the library's `boot_page`: it jumps past the
//! page to [`boot_start`], which `boot.ld` places there, with the hart's number in `a0`,
//! where the machine's description lies in `a1`, and translation off, which boot never turns
//! on. The entry first takes the hart's registers for boot by [`boot_registers`]: the trap
//! address at boot's own trap entry, and then the status, with interrupts and floating point
//! off, the timer alone open, no interrupt of a guest's open where the machine has the
//! hypervisor's registers, the scratch register and the interrupts that wait, each written
//! whole, as every entry writes them. From then a fault in boot goes to boot's trap entry,
//! which prints the fault's line and stops the machine, and does not start boot again. Until
//! that call the trap address is whatever the firmware left. Then the entry sets the stack
//! to the top of boot's stack, `parts`' pages of boot's stack, and calls [`boot`] with the
//! two registers as the firmware handed them, which are the one `started::FromFirmware`,
//! the first value of boot's chain. There is no uninitialised data to make zero: the link
//! refuses any. If `boot` ever comes back, the hart goes to the stop in boot's first code
//! page, `page_stop`, where every stop of boot's ends.
//!
//! The entry also carries to the link where boot's code begins, where the rest of it begins
//! past the first code page, the bound of its code and its stack's top, as its compiling
//! works them out, so that the link meets each of the script's numbers for them with a
//! number made apart from it.

use super::boot::boot;
use super::page_stop::page_stop;
use super::trap_address::boot_registers;
use sos_kernel::{boot_page, layout};
use sos_parts::address::KERNEL_AT;

/// Where the rest of boot begins, past its first code page, as its compiling works it out:
/// the number the code carries to its link, which holds this entry to it.
const JUMP_AT: usize = match KERNEL_AT.checked_add(boot_page::JUMP) {
    Some(at) => at,
    None => panic!("where the rest of boot begins is past the machine's numbers"),
};

/// Just past boot's code pages, as its compiling works it out: the bound the code carries
/// to its link, which holds the image to it.
const CODE_END: usize = match layout::code_end() {
    Some(end) => end,
    None => panic!("boot's code's bound is past the machine's numbers"),
};

/// Just past boot's stack's highest page, its top, as its compiling works it out: the
/// number the code carries to its link. Every entry of boot's sets the stack pointer to the
/// script's top, `boot_stack_top`, and the link holds that to this.
const STACK_TOP: usize = match layout::stack_top() {
    Some(top) => top,
    None => panic!("boot's stack's top is past the machine's numbers"),
};

/// The first instructions boot runs past its first code page, where that page's first
/// instruction jumps.
///
/// SAFETY: the function is naked, so it has no prologue and needs no stack, and its only
/// body is the assembly below. It is reached once, by the jump the firmware's entry into
/// boot's first code page makes, on the one hart the firmware booted, with the registers
/// the firmware handed: no code of boot's calls it or jumps to it, and the page jumps here
/// from its first instruction only. Its first call, to `boot_registers`, is the one that
/// function asks for, at boot with translation off; it needs no stack and changes `t0` and
/// `ra` only. The entry sets the stack before any Rust code runs, to `boot_stack_top`, which
/// the build gives the script from `parts`, and which the link holds to the top this entry's
/// code carries: just past boot's stack's pages, which nothing else uses while boot runs,
/// and which with translation off, as boot runs throughout, are the machine's memory itself.
/// It leaves the hart's number in `a0` and the description's address in `a1` for `boot`,
/// which takes the two as the one `FromFirmware`, two words laid out in that order, which
/// the C convention hands in `a0` and `a1`: neither call before it changes either. So the
/// first value of boot's chain is made here, once, from what the firmware handed, and no
/// Rust code makes another. `page_stop` takes none and never comes back, so no hart runs on
/// from the entry into what follows it. Its name is not mangled, so that `boot.ld` can check it
/// is where the first code page jumps; no other item has that name. Its section is
/// `.text.entry`, which the script places there. The four absolute symbols the entry defines
/// are numbers and no instruction.
#[unsafe(naked)]
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.entry")]
extern "C" fn boot_start() -> ! {
    core::arch::naked_asm!(
        // Where boot's code begins, where the rest of it begins past its first code page,
        // the bound of its code and its stack's top, as its compiling works them out, for
        // the link to hold the page, the entry, the image and the script's top to: numbers,
        // and no instruction.
        ".globl entry_at",
        ".set entry_at, {at}",
        ".globl entry_jump",
        ".set entry_jump, {jump}",
        ".globl entry_code_end",
        ".set entry_code_end, {code_end}",
        ".globl entry_stack_top",
        ".set entry_stack_top, {stack_top}",
        "call {boot_registers}",
        "la sp, boot_stack_top",
        "call {boot}",
        "tail {page_stop}",
        boot_registers = sym boot_registers,
        boot = sym boot,
        page_stop = sym page_stop,
        at = const KERNEL_AT,
        jump = const JUMP_AT,
        code_end = const CODE_END,
        stack_top = const STACK_TOP,
    )
}
