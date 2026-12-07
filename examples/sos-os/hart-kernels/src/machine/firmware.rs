//! The four calls of the firmware a hart's kernel makes, each a routine of its own in its
//! first code page: the write to the console, at the write's place, `hart_layout::LINE`, by
//! which H0's send writes each row; the timer, at `hart_layout::TIMER`; the end of the run,
//! at `hart_layout::END`; and the read of what was typed, at the read's place,
//! `hart_layout::READ`, by which H0's drain asks the debug console once a period
//! (`records/briefs/113`). `records/briefs/63`, decided 3: every call of the firmware a
//! kernel makes is in its first code page, the firmware's numbers set by the routine's own
//! instructions, and its code past the page asks by calling one of the four. So no
//! instruction of a kernel past its first code page calls the firmware, which boot's build
//! and boot hold by reading the kernel whole, and the firmware is asked for these four
//! things alone, each with its own numbers.
//!
//! The places of the line, of the end of the run and of the read hold those calls in the
//! kernel of the device's hart alone, H0's, by the library's `routine::Device`, which
//! follows from `sos_parts::input::DEVICE`; in every other kernel each holds a stop on no
//! stack, so a kernel of H1, H2 or H3 that calls any of them stops, and can neither write to
//! the console, end the run, nor read what was typed (`records/briefs/101`, decided 2).
//!
//! Each routine is naked, assembled with no compressed instruction and nothing the linker
//! may shorten, in a section of its own that `hart.ld` places at its distance; nothing else
//! is in those sections. Each follows the C convention: its arguments in `a0` and `a1`, the
//! firmware's answer back in `a0` and `a1`, as an [`Answer`]; it writes `a2`, `a6` and `a7`
//! too, which a callee may change, and the firmware keeps every other register.

use super::handed::HANDED;
use super::interrupts::Closed;
use sos_clock::EdgeAt;
use sos_kernel::order::Timer;
use sos_kernel::registers::SIE;
use sos_kernel::routine::Device;
use sos_kernel::{firmware, hypervisor};
use sos_machine::no_stack_stop;
use sos_machine::program::Answer;
use sos_parts::input::TYPED;

/// In the kernel of the device's hart, hands the firmware the `len` bytes that lie at `at`
/// in the machine's memory, to write to the console in one call, and gives back its answer:
/// its error, and how many bytes it wrote. In every other kernel, stops the hart on no
/// stack, and never comes back.
///
/// # Safety
///
/// `at` must be where `len` bytes lie in the machine's memory that the caller holds, and
/// keeps as they are, for the call: the firmware reads them there, in machine mode, with no
/// page table between.
///
/// SAFETY of the routine itself: the function is naked, so it has no prologue, and its only
/// body is the assembly below, of which this kernel assembles one half, by which hart it
/// is, a number the compiler works out from `handed::HANDED` through the library's
/// `routine::Device`. In the device's hart's kernel it ends in `ret` to its caller, and
/// loads, stores and calls nothing of the kernel's: it sets `a7`, `a6` and `a2` from numbers
/// in its own instructions, the debug console's extension, its function that writes and the
/// address's high word zero, which the C convention lets a callee change; asks the firmware,
/// which runs in machine mode on its own stack, reads the bytes its caller names and changes
/// no register but `a0` and `a1`; and returns them as the answer. In every other kernel it is
/// a stop on no stack, `no_stack_stop!`: it closes every interrupt and waits for ever,
/// loading, storing and calling nothing. Its section is `.text.line`,
/// which `hart.ld` places at `hart_layout::LINE` in the kernel's first code page; nothing
/// else is in that section, and boot's build and boot hold every instruction of it there,
/// by reading that page.
#[unsafe(naked)]
#[unsafe(link_section = ".text.line")]
pub unsafe extern "C" fn line(len: usize, at: usize) -> Answer {
    core::arch::naked_asm!(
        ".option push",
        ".option norvc",
        ".option norelax",
        ".if {device}",
        "li a7, {extension}",
        "li a6, {function}",
        "li a2, {high}",
        "ecall",
        "ret",
        ".else",
        no_stack_stop!(),
        ".endif",
        ".option pop",
        device = const calls(HANDED.device),
        extension = const firmware::DEBUG_CONSOLE,
        function = const firmware::WRITE,
        high = const firmware::HIGH_WORD,
        interrupts = const SIE,
        hypervisor = const hypervisor::MACHINE.assembled(),
    )
}

// The timer's routine, held to the library's one type of it, which takes the clock's
// `EdgeAt`: changed to take a bare number, it does not compile. Nothing calls through this.
const _: Timer<Answer> = timer;

/// Asks the firmware to set the timer to interrupt the hart when the counter reaches `at`,
/// and to clear an interrupt from it that is waiting; gives back its answer. `at` is an
/// edge the clock reckoned from a reading of the counter, the one type it takes, which the
/// routine is held to by the library's `order::Timer` (`records/briefs/71`, decided 3),
/// as the way in and the routine between two pieces are to theirs. It is laid as the
/// counter's word alone, so it is handed in `a0` as a number was: its instructions are as
/// they were.
///
/// SAFETY: the function is naked, so it has no prologue, and its only body is the assembly
/// below, which ends in `ret` to its caller. It loads, stores and calls nothing of the
/// kernel's: it sets `a7` and `a6` from numbers in its own instructions, the time
/// extension and its function that sets the timer, which the C convention lets a callee
/// change; asks the firmware, which runs in machine mode on its own stack, reads and writes
/// no memory of the kernel's for this call, and changes no register but `a0` and `a1`; and
/// returns them as the answer. Its section is `.text.timer`, which `hart.ld` places at
/// `hart_layout::TIMER` in the kernel's first code page; nothing else is in that section,
/// and boot's build and boot hold every instruction of it there, by reading that page.
#[unsafe(naked)]
#[unsafe(link_section = ".text.timer")]
extern "C" fn timer(at: EdgeAt) -> Answer {
    core::arch::naked_asm!(
        ".option push",
        ".option norvc",
        ".option norelax",
        "li a7, {extension}",
        "li a6, {function}",
        "ecall",
        "ret",
        ".option pop",
        extension = const firmware::TIME,
        function = const firmware::SET_TIMER,
    )
}

/// Whether the firmware set the timer to `at`, an edge the clock reckoned, asked by
/// [`timer`] with interrupts closed: its answer is that the call was done.
pub fn timer_set(_closed: &Closed, at: EdgeAt) -> bool {
    timer(at).error == firmware::SUCCESS
}

/// The end of the run: in the kernel of the device's hart, asks the firmware to shut the
/// machine down, and comes back only if it refused; in every other kernel, stops the hart on
/// no stack, and never comes back.
///
/// SAFETY: the function is naked, so it has no prologue, and its only body is the assembly
/// below, of which this kernel assembles one half, by which hart it is, a number the
/// compiler works out from `handed::HANDED` through the library's `routine::Device`. In the
/// kernel of the device's hart it loads, stores and calls nothing of the kernel's:
/// it sets
/// `a7`, `a6`, `a0` and `a1` from numbers in its own instructions, the system reset
/// extension, its one function, a shutdown and no reason, which the C convention lets a
/// callee change; asks the firmware, which runs in machine mode on its own stack and reads
/// and writes no memory of the kernel's for this call; and if it comes back, returns. In
/// every other kernel it is a stop on no stack, `no_stack_stop!`: it closes every interrupt
/// and waits for ever, loading, storing and calling nothing. Its section is `.text.end`,
/// which `hart.ld` places at `hart_layout::END` in the kernel's first code page; nothing
/// else is in that section, and boot's build and boot hold every instruction of it there,
/// by reading that page with that hart's numbers, the half it holds among them.
#[unsafe(naked)]
#[unsafe(link_section = ".text.end")]
pub extern "C" fn end() {
    core::arch::naked_asm!(
        ".option push",
        ".option norvc",
        ".option norelax",
        ".if {ends}",
        "li a7, {extension}",
        "li a6, {function}",
        "li a0, {kind}",
        "li a1, {reason}",
        "ecall",
        "ret",
        ".else",
        no_stack_stop!(),
        ".endif",
        ".option pop",
        ends = const calls(HANDED.device),
        extension = const firmware::SYSTEM_RESET,
        function = const firmware::RESET,
        kind = const firmware::SHUTDOWN,
        reason = const firmware::NO_REASON,
        interrupts = const SIE,
        hypervisor = const hypervisor::MACHINE.assembled(),
    )
}

/// In the kernel of the device's hart, hands the firmware the `len` bytes that lie at `at` in
/// the machine's memory, to write what was typed there in one call, and gives back its
/// answer: its error, and how many bytes it wrote. In every other kernel, stops the hart on
/// no stack, and never comes back.
///
/// # Safety
///
/// `at` must be where `into`'s bytes lie in the machine's memory, and `len` no more than how
/// many they are: the firmware writes them there, in machine mode, with no page table
/// between. `into` is borrowed for the call and handed in `a2`, which the routine writes over
/// with the address's high word before the call: so the compiler takes the bytes as changed
/// by the call, which writes them by their place, and the firmware is never handed it.
///
/// SAFETY of the routine itself: the function is naked, so it has no prologue, and its only
/// body is the assembly below, of which this kernel assembles one half, by which hart it
/// is, a number the compiler works out from `handed::HANDED` through the library's
/// `routine::Device`. In the device's hart's kernel it ends in `ret` to its caller, and
/// loads, stores and calls nothing of the kernel's: it sets `a7`, `a6` and `a2` from numbers
/// in its own instructions, the debug console's extension, its function that reads and the
/// address's high word zero, which the C convention lets a callee change; asks the firmware,
/// which runs in machine mode on its own stack, writes at most `len` bytes at the place its
/// caller names (`records/briefs/93-handback.md`: never more than asked, never a byte past
/// the count) and changes no register but `a0` and `a1`; and returns them as the answer. In
/// every other kernel it is a stop on no stack, `no_stack_stop!`: it closes every interrupt
/// and waits for ever, loading, storing and calling nothing. Its section is `.text.read`,
/// which `hart.ld` places at `hart_layout::READ` in the kernel's first code page; nothing
/// else is in that section, and boot's build and boot hold every instruction of it there,
/// by reading that page with that hart's numbers, the half it holds among them.
#[unsafe(naked)]
#[unsafe(link_section = ".text.read")]
pub unsafe extern "C" fn typed(len: usize, at: usize, into: &mut [u8; TYPED]) -> Answer {
    core::arch::naked_asm!(
        ".option push",
        ".option norvc",
        ".option norelax",
        ".if {device}",
        "li a7, {extension}",
        "li a6, {function}",
        "li a2, {high}",
        "ecall",
        "ret",
        ".else",
        no_stack_stop!(),
        ".endif",
        ".option pop",
        device = const calls(HANDED.device),
        extension = const firmware::DEBUG_CONSOLE,
        function = const firmware::READ,
        high = const firmware::HIGH_WORD,
        interrupts = const SIE,
        hypervisor = const hypervisor::MACHINE.assembled(),
    )
}

/// What the assembler's `.if` is given for what a kernel holds at the places of the three
/// calls only the device's hart makes: 1 for the calls, and 0 for stops.
const fn calls(device: Device) -> u64 {
    match device {
        Device::Calls => 1,
        Device::Stops => 0,
    }
}
