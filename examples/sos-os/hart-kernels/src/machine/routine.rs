//! The routine a hart begins at, the same in every kernel. `harts.md`, "The harts", how a
//! hart begins, act by act; `parts`' `routine` writes its three places once.
//!
//! The firmware starts a hart here, boot having asked it, with translation off, at the
//! place in the machine's memory where this kernel's image lies, with the machine's number
//! for the hart in `a0`. The routine uses no stack, loads nothing and calls nothing. From
//! its start, in order, it:
//!
//! 1. writes the address traps come to: the place it goes on at, as linked;
//! 2. writes the status whole, interrupts off, and closes every interrupt in `sie` and,
//!    where the machine has the hypervisor's registers, in `hie`;
//! 3. compares the number it was handed with its own, and stops if they differ;
//! 4. asks the machine for order, and forgets every remembered translation;
//! 5. writes its own page table's word to `satp`.
//!
//! Its table maps to run only this kernel's code at where every kernel is linked, and this
//! code lies elsewhere, so the next fetch faults, and the fault comes to the place it goes
//! on at, under its own table. What lies just after the write is a stop, so a hart whose
//! write did not take stops there. At the place it goes on at, still on no stack, it:
//!
//! 6. compares the number again, and what the machine says of the trap: its cause, a fetch
//!    of a page not mapped to run; where the hart was, which is where the stop after the
//!    write lies in the machine's memory; and that it came from the supervisor. Any that
//!    differs stops it;
//! 7. reads the table's word back and stops if it is not its own;
//! 8. forgets translations again, writes the cause over, and writes the trap address, the
//!    ordinary trap entry's stop on no stack, since no trap may be an edge until the
//!    kernel's first wait, and then the one list every entry writes, `entry_list`, which
//!    opens the timer's interrupt in `sie` with interrupts as a whole still closed;
//! 9. sets its stack and goes on in the kernel's ordinary code, `begun`.
//!
//! Every number is `handed::HANDED`'s, which this kernel works out as it is compiled from
//! which hart it is, written into the instructions by the assembler: none is loaded, and no
//! register is written from where the routine runs, only its branches and jumps are worked
//! out from there. The routine is
//! assembled with no compressed instruction and with nothing the linker may shorten, so
//! each instruction is four bytes and stays where the assembler put it; the write of the
//! table's word is placed so that it ends at the second distance, `parts`' `routine::STOP`,
//! with the instructions before it jumping over the gap, and acts 6 to 9 begin at the third,
//! `routine::ON`. The assembler refuses a first half that runs past either place, and
//! `hart.ld` holds the second and the third. Each of the routine's four stops is the stop on
//! no stack, `no_stack`, at a place of its own that `parts`' `routine` writes once and the
//! assembler's `.org` lays it at: the stop after the write, `routine::STOP`; the stop of act
//! 3, `routine::ACT_3_STOP`; and the stops of acts 6 and 7, `routine::ACT_6_STOP` and
//! `routine::ACT_7_STOP`. So the place a hart ended at, read from its registers with the
//! machine stopped, says which, and each comparison goes to its own.
//!
//! Between the first half's stops and the place it goes on at lie two words that are no
//! instruction and no act: the kernel's number, the one acts 3 and 6 compare, written by
//! the assembler from the same constant, at `parts`' `routine::NUMBER`; and just after it
//! its complement, at `routine::COMPLEMENT`. No hart runs them, since the stop before them
//! ends in a jump back. `hart.ld` holds each at its distance, and boot reads both in each
//! kernel's pages, holds the second to the complement of the first, and the first to the
//! number the data gives for the hart whose pages those are: so an image laid in another
//! hart's pages, or a run of one byte, zeros among them, stops boot.
//!
//! The routine also carries three numbers to `hart.ld`, as absolute symbols and no
//! instruction: the trap address act 1 writes, `routine_trap`, where the link must put the
//! place it goes on at; just past this kernel's code pages as linked,
//! `routine_code_end`, which the image must end before; and where the second run of its
//! code pages begins, `routine_read_only`, which its instructions must end before and its
//! read-only data begin at (`records/briefs/63`). So the link's checks meet numbers
//! made apart from the ones the build writes. The routine is the first part of the kernel's
//! first code page, which boot's build reads whole, as built, by the library's
//! `built`, and refuses where it is not the page as designed with its hart's numbers: each
//! instruction, each comparison to its own stop, the four stops and no more, the two words,
//! and act 9's jump to `begun`'s own place, `hart_layout::BEGUN`, past that page.

use super::begun::begun;
use super::handed::{HANDED, LAYOUT};
use sos_kernel::hart_layout::TRAP_STOP;
use sos_kernel::hypervisor;
use sos_kernel::registers::SIE;
use sos_machine::{no_stack_stop, with_entry_list};
use sos_parts::routine::{ACT_3_STOP, ACT_6_STOP, ACT_7_STOP, COMPLEMENT, NUMBER, ON, STOP};

/// How many bytes the write of the table's word is: one instruction, assembled at its full
/// length. It lies this far before the stop after it.
const WRITE_LEN: usize = 4;

/// The routine a hart begins at.
///
/// SAFETY: the function is naked, so it has no prologue, and its only body is the assembly
/// below. It rests on two things it does not hold itself. First, that a hart is started at
/// the routine's start and nowhere else in it, with translation off: boot hands the
/// firmware only `routine::start` of that hart, through boot's `hsm::Routine`, which nothing
/// else makes, and the booting hart jumps there itself by the same `Routine`, with
/// translation off, as boot has it throughout, as it leaves boot; a hart started at another
/// instruction of it runs from there, and one started where act 9 sets the stack sets it
/// with translation off, where the linked top is a place of boot's stack in the machine's
/// memory. Second, that act 9's stack is right only under this kernel's own table, which
/// alone maps the linked top to this hart's stack: the routine reaches act 9 from its start
/// only past act 7, which reads back this kernel's own table's word, so in that order the
/// stack is right. Until act 9 sets the stack pointer it loads, stores and calls nothing:
/// every instruction writes a register of the hart's from a number in its own instructions
/// or from another register, compares two registers, asks for order or forgets
/// translations, or jumps within the routine. So whatever the firmware left in any
/// register, it touches no memory of any other hart's, and with four harts running no other
/// hart can change anything it relies on. The trap address it writes first is the place it
/// goes on at as linked; with translation off that is a place in boot's image, which holds
/// a stop on no stack there, and under this kernel's table it is this kernel's own code. Act
/// 5 makes this kernel's table the machine's: boot built it whole, and asked for order,
/// before asking the firmware to start the hart, and act 4 asks for order again before the
/// write, so the hart walks the table as boot made it. A hart goes past act 7 only with
/// its own number, the trap act 6 expects, and its own table's word read back, so from act
/// 8 it runs this kernel's code under this kernel's table and nothing else's, with the trap
/// address the entry's stop on no stack, which loads, stores and calls nothing. Act 9 sets
/// the stack pointer to the top of the stack that table maps, which is this hart's own
/// stack and no other's, before any call, and jumps to `begun`, which never comes back.
/// That each comparison goes to its own stop, that no instruction but these lies in the
/// routine, and that the jump goes to `begun`'s own place, boot's build holds by
/// reading the routine's bytes as built, with the rest of the first code page; `hart.ld`
/// holds `begun`'s label at that place. Every stop closes every interrupt and waits for
/// ever, on no stack. The name is not mangled, so that `hart.ld` can name it as the file's
/// entry; no other item has that name. Its section is `.text.entry`, which the script places
/// first, and boot's build holds the routine at the first byte of the file by
/// reading it there. The stop after the write, the place it goes on at, the word that says
/// its number and its complement are labels of its own, global so that the script can check
/// them, and no other item has those names; its two absolute symbols are numbers, and lie
/// nowhere. The two words are data in the code, after
/// a stop that ends in a jump back and before a place reached only by a trap, so no hart
/// fetches them as instructions.
#[unsafe(naked)]
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.entry")]
pub extern "C" fn _start() -> ! {
    with_entry_list!(
        [
            ".option push",
            ".option norvc",
            ".option norelax",
            // Three numbers the code carries for the link to hold its own against: the trap
            // address act 1 writes, which is where the place the routine goes on at must be
            // linked; and just past this kernel's code pages, as linked, which its image
            // must end before. Each is an absolute symbol and no instruction.
            ".globl routine_trap",
            ".set routine_trap, {trap}",
            ".globl routine_code_end",
            ".set routine_code_end, {code_end}",
            // And where the second run of its code pages, its read-only data, begins, as
            // linked: its instructions must end before it, and its read-only data begin
            // there.
            ".globl routine_read_only",
            ".set routine_read_only, {read_only}",
            // 1. The address traps come to: the place the routine goes on at, as linked.
            "li t0, {trap}",
            "csrw stvec, t0",
            // 2. The status whole, interrupts off, and every interrupt closed.
            "li t0, {status}",
            "csrw sstatus, t0",
            "csrw sie, zero",
            ".if {hypervisor}",
            "csrw hie, zero",
            ".endif",
            // 3. The number handed, against this kernel's own.
            "li t0, {number}",
            "bne a0, t0, 3f",
            // 4. Order, and every remembered translation forgotten.
            "fence rw, rw",
            "sfence.vma zero, zero",
            // 5. This kernel's own table's word, written so that it ends at the second
            //    distance; the instructions before it jump over what lies between.
            "li t0, {word}",
            "j 5f",
            ".org {stop_at} - {write_len}",
            "5:",
            "csrw satp, t0",
            // The stop just after the write: run only by a hart whose write did not take.
            ".globl routine_stop",
            "routine_stop:",
            no_stack_stop!(),
            // The stop of act 3, run with translation off, at its own place.
            ".org {act_3_stop}",
            "3:",
            no_stack_stop!(),
            // The word that says this kernel's number, the one acts 3 and 6 compare, from
            // the same constant: no act, and run by no hart, since the stop above ends in
            // a jump back. Boot reads it in this kernel's pages.
            ".org {number_at}",
            ".globl routine_number",
            "routine_number:",
            ".dword {number}",
            // Its complement, just after it: so no run of one byte is a right pair.
            ".org {complement_at}",
            ".globl routine_complement",
            "routine_complement:",
            ".dword {complement}",
            ".org {on_at}",
            ".globl routine_on",
            "routine_on:",
            // 6. The number again, and the trap: its cause, where the hart was, and that it
            //    came from the supervisor.
            "li t0, {number}",
            "bne a0, t0, 6f",
            "csrr t0, scause",
            "li t1, {cause}",
            "bne t0, t1, 6f",
            "csrr t0, sepc",
            "li t1, {stop}",
            "bne t0, t1, 6f",
            "csrr t0, sstatus",
            "li t1, {supervisor}",
            "and t0, t0, t1",
            "bne t0, t1, 6f",
            // 7. The table's word, read back.
            "csrr t0, satp",
            "li t1, {word}",
            "bne t0, t1, 7f",
            // 8. Translations forgotten again, the cause written over, the trap address, the
            //    entry's stop on no stack, and then the one list every entry writes.
            "sfence.vma zero, zero",
            "csrw scause, zero",
            "li t0, {ordinary} + {entry_stop}",
            "csrw stvec, t0",
        ],
        [
            // 9. The stack, and on into the kernel's ordinary code.
            "li sp, {top}",
            "j {begun}",
            // The stop of act 6, at its own place.
            ".org {act_6_stop}",
            "6:",
            no_stack_stop!(),
            // The stop of act 7, at its own place.
            ".org {act_7_stop}",
            "7:",
            no_stack_stop!(),
            ".option pop",
        ],
        trap = const HANDED.trap,
        status = const HANDED.status,
        hypervisor = const hypervisor::MACHINE.assembled(),
        number = const HANDED.number,
        word = const HANDED.word,
        stop_at = const STOP,
        write_len = const WRITE_LEN,
        act_3_stop = const ACT_3_STOP,
        act_6_stop = const ACT_6_STOP,
        act_7_stop = const ACT_7_STOP,
        number_at = const NUMBER,
        complement_at = const COMPLEMENT,
        complement = const HANDED.complement(),
        code_end = const LAYOUT.code_end,
        read_only = const LAYOUT.read_only,
        on_at = const ON,
        cause = const HANDED.cause,
        stop = const HANDED.stop,
        supervisor = const HANDED.supervisor,
        ordinary = const HANDED.ordinary,
        entry_stop = const TRAP_STOP,
        top = const HANDED.top,
        begun = sym begun,
        interrupts = const SIE,
    )
}
