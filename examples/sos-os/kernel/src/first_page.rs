//! A hart's kernel's first code page, as designed, step by step, with that hart's numbers.
//! `harts.md`, "The harts", how a hart begins: the routine's nine acts, on no stack, loading
//! nothing and calling nothing; "How it is built, in order", step 6: every instruction a
//! kernel has that changes what the machine does under it, a write of a register of
//! control, a return from a trap, a forgetting of translations or a call of the firmware,
//! lies in this page (`records/briefs/63`, decided 2 and 3). `spaces.md`, "At a trap", "Entering user mode", and "A
//! piece runs in one domain, to its end, and nothing is kept".
//!
//! The page is fixed. It holds, each at a place written once in `parts`' `routine` or the
//! library's `hart_layout`, the same in the four kernels and in both builds: the routine,
//! with its four stops and the word that says the kernel's number and its complement; the
//! ordinary trap entry; the entry's stop on no stack; the wait for the edge; the routine
//! between two pieces; the way into user mode; the opening of the timer for a kernel's
//! piece; the closing of interrupts for a stop; the four calls of the firmware, or in the
//! kernels of H1, H2 and H3 a stop at the places of the three only the device's hart makes;
//! and the silent stop. Every other byte is zero, and no instruction is of two bytes. [`page`] gives every step of it, in order, from the first
//! byte to the last, for the hart whose numbers it is handed: what [`Is`] there and which
//! [`Part`] of the page it is. The reader of a built kernel, `built`, walks a built page
//! along these steps and refuses the first that is not there.
//!
//! The trap address is the ordinary entry exactly while a trap may be an edge: in a user
//! piece, in a kernel's piece with the timer open, and in the wait. Three things write it
//! so, each with the opening beside it: the wait, the opening, and the way into user mode
//! just before it returns there. Every entry, the routine's act 8, the entry itself, the
//! routine between two pieces and the way into user mode, writes the entry's stop first,
//! and so does the closing every stop makes: a fault from an entry until the opening, or
//! in a stop, ends on no stack.
//!
//! A step is one instruction, exactly, by its word; a comparison or a jump, exactly, to a
//! place of the page or past it; a call, exactly, to the place past the page it goes to; a
//! register set to a number by whatever instructions the assembler built it in, each from
//! numbers and that register alone; a register set to where a place is linked, from where
//! it runs; a word of data; zeros to a place; or the place the next step must begin at. So a
//! comparison goes to its own stop and no other, there are as many stops as the routine has,
//! no instruction reads or writes a register of the machine's that the design does not, the
//! stack pointer is written where the design writes it and nowhere else, and each way out
//! of the page goes to its own place.

use crate::hart_layout::{
    AFRESH, AT_AFRESH, AT_TRAP, BEGUN, CLOSE, END, LINE, OPEN, READ, SILENT, TIMER, TRAP,
    TRAP_STOP, WAIT, WAY_IN,
};
use crate::hypervisor::Hypervisor;
use crate::instruction::{Csr, CsrOp, Instruction, Register, Set, Source};
use crate::registers::SIE;
use crate::routine::{Device, Handed};
use crate::{at_entry, firmware, silent};
use core::fmt;
use sos_parts::page::PAGE_LEN;
use sos_parts::paged::WORD_LEN;
use sos_parts::routine::{ACT_3_STOP, ACT_6_STOP, ACT_7_STOP, NUMBER, ON, STOP};

/// How many bytes the page is: one page.
pub const LEN: usize = PAGE_LEN;

/// One of the routine's nine acts, by its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// The address traps come to.
    One,
    /// The status whole, and every interrupt closed.
    Two,
    /// The number handed compared.
    Three,
    /// Order, and translations forgotten.
    Four,
    /// The table's word written.
    Five,
    /// The number again, and the trap compared.
    Six,
    /// The table's word read back.
    Seven,
    /// Translations forgotten again, the cause written over, and every register an entry
    /// writes.
    Eight,
    /// The stack, and on into the kernel's ordinary code.
    Nine,
}

/// One of the page's five stops on no stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The routine's stop just after its write of the table's word.
    AfterWrite,
    /// The stop of act 3.
    Act3,
    /// The stop of act 6.
    Act6,
    /// The stop of act 7.
    Act7,
    /// The ordinary trap entry's stop, the trap address from every entry until the timer is
    /// opened, and in every stop.
    Entry,
}

/// Which part of the page a step is of: what a refusal names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// One of the routine's acts.
    Act(Act),
    /// A stop on no stack.
    Stop(Stop),
    /// The word that says the kernel's number.
    Number,
    /// That word's complement.
    Complement,
    /// The ordinary trap entry.
    Entry,
    /// The wait for the edge.
    Wait,
    /// The routine between two pieces.
    Afresh,
    /// The way into user mode.
    WayIn,
    /// The opening of the timer for a kernel's piece.
    Open,
    /// The closing of interrupts for a stop.
    Close,
    /// The place of the call of the firmware that writes a line: the call in the kernel of
    /// the device's hart, and a stop in every other.
    Line,
    /// The call of the firmware that sets the timer.
    Timer,
    /// The place of the end of the run: the call of the firmware that ends it, in the
    /// kernel of the device's hart, and a stop in every other.
    End,
    /// The silent stop: the routine every stop a kernel's own code makes on its stack ends
    /// in, which loads the four registers and waits for ever.
    Silent,
    /// The place of the call of the firmware that reads what was typed: the call in the
    /// kernel of the device's hart, and a stop in every other.
    Read,
    /// What lies between the parts: zeros.
    Between,
}

/// What a step of the page is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Is {
    /// This instruction, exactly: its word.
    Instruction(Instruction),
    /// `bne rs1, rs2` that goes, when the two differ, to a place in the image, in bytes from
    /// its start.
    Bne {
        /// The first register compared.
        rs1: Register,
        /// The second.
        rs2: Register,
        /// Where it goes.
        to: usize,
    },
    /// `jal zero`, a jump to a place in the image.
    Jump {
        /// Where it goes.
        to: usize,
    },
    /// `auipc ra` and `jalr ra`, a call of what lies at a place in the image.
    Call {
        /// Where it goes.
        to: usize,
    },
    /// A register set to a number, by one instruction or more, each of which sets that
    /// register from numbers in it and from that register alone, as the assembler builds a
    /// number.
    Number {
        /// The register.
        rd: Register,
        /// The number.
        value: u64,
    },
    /// `auipc rd` and `addi rd, rd`: a register set to where a place in the image is linked,
    /// worked out from where it runs.
    Address {
        /// The register.
        rd: Register,
        /// The place.
        to: usize,
    },
    /// A word of data, eight bytes, as the machine reads one.
    Word(u64),
    /// Zeros from here to a place, where the next step begins.
    Zeros {
        /// The place.
        to: usize,
    },
    /// The place the next step begins at: the step before must end here.
    At(usize),
}

/// One step of the page: what is there, and which part of the page it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    /// Which part of the page.
    pub part: Part,
    /// What is there.
    pub is: Is,
}

/// Every step of the first code page of the hart whose numbers are `handed`, on a machine
/// that has the hypervisor's registers or not, in order from its first byte to its last.
///
/// The steps are made a group at a time, as the walk comes to each, from the one list of
/// the groups in order, `GROUPS`: so what the walk holds is one group's steps, and never
/// the whole page's. A page built as one value of every group chained, as it was, took
/// 92,096 bytes of boot's stack in the unoptimised build, past the stack's end
/// (`records/briefs/95`); this removes that frame.
pub fn page(handed: &Handed, hypervisor: Hypervisor) -> impl Iterator<Item = Step> {
    let h = *handed;
    GROUPS
        .into_iter()
        .flat_map(move |group| group.steps(&h, hypervisor))
        .flatten()
}

/// Where a hart waits for ever in its first code page, at each place it can: the `wfi` of
/// each stop on no stack, and of the silent stop, for the hart whose numbers are `handed`,
/// on a machine that has the hypervisor's registers or not; each with the part of the page
/// it is of, and its distance from the start of the image. A hart that waits there runs that
/// `wfi` and the jump back to it, the next four bytes, and nothing else. The tool beside the
/// machine knows a stopped hart by them (`edge.md`, "How it is built, in order", step 3).
///
/// Worked out from the page as designed, step by step: each stop, and the silent stop,
/// begins at a place the page names and holds instructions of four bytes alone, so where its
/// `wfi` lies is known. The wait for the edge is not among them: it opens interrupts, and its
/// first step is a number the assembler builds in as many instructions as it likes.
pub fn waits_for_ever(
    handed: &Handed,
    hypervisor: Hypervisor,
) -> impl Iterator<Item = (Part, usize)> {
    page(handed, hypervisor)
        .scan(Some(0_usize), |at, step| {
            let here = *at;
            *at = match step.is {
                Is::At(to) | Is::Zeros { to } => Some(to),
                Is::Instruction(_) | Is::Bne { .. } | Is::Jump { .. } => {
                    here.and_then(|at| at.checked_add(INSTRUCTION))
                }
                Is::Call { .. } | Is::Address { .. } | Is::Word(_) => {
                    here.and_then(|at| at.checked_add(PAIR))
                }
                Is::Number { .. } => None,
            };
            Some((step, here))
        })
        .filter_map(|(step, here)| match (step.is, here) {
            (Is::Instruction(Instruction::Wfi), Some(at)) if step.part != Part::Wait => {
                Some((step.part, at))
            }
            _ => None,
        })
}

/// How many bytes every instruction of the page is: none is of two.
const INSTRUCTION: usize = 4;

/// How many bytes a pair of instructions is, a call or an address, and a word of data.
const PAIR: usize = 8;

/// The most steps one group of the page has: making every general register zero but
/// `zero` and the stack pointer, with none kept.
const MOST: usize = Register::ALL_BUT_ZERO_AND_SP.len();

/// One group of the page's steps, made together: a part of the page, or a run of one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Group {
    /// The routine's acts 1 to 5.
    FirstHalf,
    /// The stop just after the write of the table's word.
    StopAfterWrite,
    /// The stop of act 3.
    StopAct3,
    /// The word that says the number, and its complement.
    Words,
    /// Acts 6 and 7, and the head of act 8.
    SecondHalf,
    /// The list every entry writes, in act 8.
    ListAct8,
    /// Act 9.
    Act9,
    /// The stop of act 6.
    StopAct6,
    /// The stop of act 7.
    StopAct7,
    /// The ordinary trap entry's head.
    EntryArrive,
    /// Its list.
    EntryList,
    /// Its registers made zero.
    EntryClear,
    /// Its tail.
    EntryLeave,
    /// Its stop on no stack.
    EntryStop,
    /// The wait.
    Wait,
    /// The routine between two pieces: its head.
    AfreshArrive,
    /// Its list.
    AfreshList,
    /// Its registers made zero.
    AfreshClear,
    /// Its tail.
    AfreshLeave,
    /// The way into user mode: its head.
    WayInArrive,
    /// Its list.
    WayInList,
    /// What it writes for the user piece.
    ToUser,
    /// Its registers made zero.
    WayInClear,
    /// Its return to user mode.
    Sret,
    /// The opening.
    Open,
    /// The closing.
    Close,
    /// The call that writes a line.
    Line,
    /// The call that sets the timer.
    Timer,
    /// The place of the end of the run.
    End,
    /// The silent stop.
    Silent,
    /// The place of the call that reads.
    Read,
    /// Zeros to the page's last byte.
    Last,
}

/// Every group of the page, in order from its first byte to its last.
const GROUPS: [Group; 32] = [
    Group::FirstHalf,
    Group::StopAfterWrite,
    Group::StopAct3,
    Group::Words,
    Group::SecondHalf,
    Group::ListAct8,
    Group::Act9,
    Group::StopAct6,
    Group::StopAct7,
    Group::EntryArrive,
    Group::EntryList,
    Group::EntryClear,
    Group::EntryLeave,
    Group::EntryStop,
    Group::Wait,
    Group::AfreshArrive,
    Group::AfreshList,
    Group::AfreshClear,
    Group::AfreshLeave,
    Group::WayInArrive,
    Group::WayInList,
    Group::ToUser,
    Group::WayInClear,
    Group::Sret,
    Group::Open,
    Group::Close,
    Group::Line,
    Group::Timer,
    Group::End,
    Group::Silent,
    Group::Read,
    Group::Last,
];

impl Group {
    /// Its steps, for the hart whose numbers are `h`, on a machine that has the
    /// hypervisor's registers or not, then nothing to [`MOST`].
    fn steps(self, h: &Handed, hypervisor: Hypervisor) -> [Option<Step>; MOST] {
        match self {
            Group::FirstHalf => padded(first_half(h, hypervisor)),
            Group::StopAfterWrite => padded(stop(Stop::AfterWrite, Is::At(STOP), hypervisor)),
            Group::StopAct3 => padded(stop(Stop::Act3, Is::Zeros { to: ACT_3_STOP }, hypervisor)),
            Group::Words => padded(words(h)),
            Group::SecondHalf => padded(second_half(h)),
            Group::ListAct8 => padded(list(Part::Act(Act::Eight), hypervisor)),
            Group::Act9 => padded(act_9(h)),
            Group::StopAct6 => padded(stop(Stop::Act6, Is::Zeros { to: ACT_6_STOP }, hypervisor)),
            Group::StopAct7 => padded(stop(Stop::Act7, Is::Zeros { to: ACT_7_STOP }, hypervisor)),
            Group::EntryArrive => padded(arrive(Part::Entry, TRAP, h, Arrive::Trapped)),
            Group::EntryList => padded(list(Part::Entry, hypervisor)),
            Group::EntryClear => clear(Part::Entry, &KEPT_AT_A_TRAP),
            Group::EntryLeave => padded(leave(Part::Entry, h, AT_TRAP)),
            Group::EntryStop => padded(stop(
                Stop::Entry,
                Is::Zeros { to: TRAP_STOP_AT },
                hypervisor,
            )),
            Group::Wait => padded(wait(h)),
            Group::AfreshArrive => padded(arrive(Part::Afresh, AFRESH, h, Arrive::Open)),
            Group::AfreshList => padded(list(Part::Afresh, hypervisor)),
            Group::AfreshClear => clear(Part::Afresh, &KEPT_AFRESH),
            Group::AfreshLeave => padded(leave(Part::Afresh, h, AT_AFRESH)),
            Group::WayInArrive => padded(arrive(Part::WayIn, WAY_IN, h, Arrive::Open)),
            Group::WayInList => padded(list(Part::WayIn, hypervisor)),
            Group::ToUser => padded(to_user(h, hypervisor)),
            Group::WayInClear => clear(Part::WayIn, &[]),
            Group::Sret => padded([exactly(Part::WayIn, SRET)]),
            Group::Open => padded(open(h)),
            Group::Close => padded(close(h)),
            Group::Line => padded(console(Part::Line, LINE, firmware::WRITE, h, hypervisor)),
            Group::Timer => padded(timer()),
            Group::End => padded(end(h, hypervisor)),
            Group::Silent => padded(silent_stop(hypervisor)),
            Group::Read => padded(console(Part::Read, READ, firmware::READ, h, hypervisor)),
            Group::Last => padded([step(Part::Between, Is::Zeros { to: LEN })]),
        }
    }
}

/// `steps`, then nothing to [`MOST`]. A group of more steps than that does not build.
fn padded<const N: usize>(steps: [Option<Step>; N]) -> [Option<Step>; MOST] {
    const {
        assert!(
            N <= MOST,
            "a group of the page has more steps than a group holds"
        )
    };
    let mut all = [None; MOST];
    for (slot, step) in all.iter_mut().zip(steps) {
        *slot = step;
    }
    all
}

/// Where the ordinary trap entry's stop lies, in bytes from the start of the image: the
/// trap address every entry writes first.
const TRAP_STOP_AT: usize = TRAP + TRAP_STOP;

/// The write of the table's word, one instruction of four bytes, which ends at the stop
/// after it.
const WRITE_AT: usize = STOP - 4;

/// What the ordinary trap entry keeps of the general registers when it makes the rest zero:
/// `a0`, the status it read first, which it hands on.
const KEPT_AT_A_TRAP: [Register; 1] = [Register::A0];

/// What the routine between two pieces keeps when it makes the rest zero: `a0` to `a2`, the
/// three words that say which piece, which it hands on.
const KEPT_AFRESH: [Register; 3] = [Register::A0, Register::A1, Register::A2];

/// `sret`: the return to user mode.
pub const SRET: Instruction = Instruction::Other(0x1020_0073);

/// `fence.i`: every instruction the hart has read forgotten.
const FENCE_I: Instruction = Instruction::Other(0x0000_100F);

/// `sc.d zero, zero, (t0)`: a store of zero that is made only if the hart holds a
/// reservation there, which gives any reservation up.
const GIVE_UP_RESERVATION: Instruction = Instruction::Atomic(0x1802_B02F);

/// A step of `part` that is `is`.
const fn step(part: Part, is: Is) -> Option<Step> {
    Some(Step { part, is })
}

/// A step of `part` that is `instruction`, exactly.
const fn exactly(part: Part, instruction: Instruction) -> Option<Step> {
    step(part, Is::Instruction(instruction))
}

/// A step of `part` that sets `rd` to `value` from numbers.
const fn number(part: Part, rd: Register, value: u64) -> Option<Step> {
    step(part, Is::Number { rd, value })
}

/// A step of `part` that compares `rs1` and `rs2` and goes to `to` if they differ.
const fn bne(part: Part, rs1: Register, rs2: Register, to: usize) -> Option<Step> {
    step(part, Is::Bne { rs1, rs2, to })
}

/// `step`, where the machine has the hypervisor's registers, and no step where it has none.
const fn guest(hypervisor: Hypervisor, step: Option<Step>) -> Option<Step> {
    match hypervisor {
        Hypervisor::Present => step,
        Hypervisor::Absent => None,
    }
}

/// `csrw csr, from`: the register of the machine's written whole.
const fn write(csr: Csr, from: Register) -> Instruction {
    Instruction::Csr {
        rd: Register::ZERO,
        csr,
        op: CsrOp::Write,
        source: Source::Register(from),
    }
}

/// `csrr rd, csr`: the register of the machine's read alone.
const fn read(rd: Register, csr: Csr) -> Instruction {
    Instruction::Csr {
        rd,
        csr,
        op: CsrOp::Set,
        source: Source::Register(Register::ZERO),
    }
}

/// `csrsi` or `csrci sstatus`: the status's bit that opens interrupts set or cleared.
const fn interrupts(op: CsrOp) -> Instruction {
    Instruction::Csr {
        rd: Register::ZERO,
        csr: Csr::SSTATUS,
        op,
        source: Source::Number(SIE),
    }
}

/// `mv rd, from`: one general register copied to another.
const fn copy(rd: Register, from: Register) -> Instruction {
    Instruction::Set {
        rd,
        how: Set::AddNumber(from, 0),
    }
}

/// `li rd, 0`: a general register made zero.
const fn zero(rd: Register) -> Instruction {
    Instruction::Set {
        rd,
        how: Set::AddNumber(Register::ZERO, 0),
    }
}

/// `ret`: back to where the call came from.
const RET: Instruction = Instruction::Jalr {
    rd: Register::ZERO,
    rs1: Register::RA,
    offset: 0,
};

/// `j` back one instruction: the jump back to a `wfi`.
const BACK: Instruction = Instruction::Jal {
    rd: Register::ZERO,
    offset: -4,
};

/// `sfence.vma zero, zero`: every remembered translation forgotten.
const FORGET: Instruction = Instruction::SfenceVma {
    rs1: Register::ZERO,
    rs2: Register::ZERO,
};

/// A number of the machine's, which is 64 bits wide, as a register holds it. It compiles only
/// where an address is 64 bits wide, as on the machine and the host, so nothing is cut.
const fn wide(number: usize) -> u64 {
    u64::from_le_bytes(number.to_le_bytes())
}

/// Where the entry's stop on no stack lies as linked: the trap address every entry writes
/// first, and every stop.
const fn stop_address(h: &Handed) -> u64 {
    h.ordinary.wrapping_add(wide(TRAP_STOP))
}

/// The routine's acts 1 to 5, from its start: the trap address, the status and every
/// interrupt closed, the number handed compared, order and translations forgotten, and the
/// write of the table's word, at its place just before the stop after it, the gap jumped.
fn first_half(h: &Handed, hypervisor: Hypervisor) -> [Option<Step>; 14] {
    let (one, two, three, four, five) = (
        Part::Act(Act::One),
        Part::Act(Act::Two),
        Part::Act(Act::Three),
        Part::Act(Act::Four),
        Part::Act(Act::Five),
    );
    let (zero, t0) = (Register::ZERO, Register::T0);
    [
        number(one, t0, h.trap),
        exactly(one, write(Csr::STVEC, t0)),
        number(two, t0, h.status),
        exactly(two, write(Csr::SSTATUS, t0)),
        exactly(two, write(Csr::SIE, zero)),
        guest(hypervisor, exactly(two, write(Csr::HIE, zero))),
        number(three, t0, h.number),
        bne(three, Register::A0, t0, ACT_3_STOP),
        exactly(four, Instruction::Fence { pred: 3, succ: 3 }),
        exactly(four, FORGET),
        number(five, t0, h.word),
        step(five, Is::Jump { to: WRITE_AT }),
        step(five, Is::Zeros { to: WRITE_AT }),
        exactly(five, write(Csr::SATP, t0)),
    ]
}

/// A stop on no stack, of `which`, where `place` says it begins: every interrupt closed,
/// the status's bit, the register of open interrupts and a guest's where the machine has
/// it, then `wfi` and a jump back to it, as `no_stack` writes it.
fn stop(which: Stop, place: Is, hypervisor: Hypervisor) -> [Option<Step>; 6] {
    stop_of(Part::Stop(which), place, hypervisor)
}

/// A stop on no stack as a step of `part`, where `place` says it begins: what [`stop`]
/// gives, for any part of the page.
fn stop_of(part: Part, place: Is, hypervisor: Hypervisor) -> [Option<Step>; 6] {
    let zero = Register::ZERO;
    let placed = match place {
        Is::At(_) => part,
        _ => Part::Between,
    };
    [
        step(placed, place),
        exactly(part, interrupts(CsrOp::Clear)),
        exactly(part, write(Csr::SIE, zero)),
        guest(hypervisor, exactly(part, write(Csr::HIE, zero))),
        exactly(part, Instruction::Wfi),
        exactly(part, BACK),
    ]
}

/// The word that says the kernel's number, at its place, and its complement just after it;
/// then zeros to the place the routine goes on at, where its second half begins.
fn words(h: &Handed) -> [Option<Step>; 4] {
    [
        step(Part::Between, Is::Zeros { to: NUMBER }),
        step(Part::Number, Is::Word(h.number)),
        step(Part::Complement, Is::Word(h.complement())),
        step(Part::Between, Is::Zeros { to: ON }),
    ]
}

/// The routine's acts 6 and 7, and the head of act 8, from the place it goes on at: the
/// number again, the cause, where the hart was and that it came from the supervisor, each
/// to the stop of act 6; the table's word read back, to the stop of act 7; translations
/// forgotten again, the cause written over, and the trap address, the entry's stop on no
/// stack, since no trap may be an edge until the kernel's first wait.
fn second_half(h: &Handed) -> [Option<Step>; 19] {
    let (six, seven, eight) = (
        Part::Act(Act::Six),
        Part::Act(Act::Seven),
        Part::Act(Act::Eight),
    );
    let (zero, t0, t1) = (Register::ZERO, Register::T0, Register::T1);
    [
        number(six, t0, h.number),
        bne(six, Register::A0, t0, ACT_6_STOP),
        exactly(six, read(t0, Csr::SCAUSE)),
        number(six, t1, h.cause),
        bne(six, t0, t1, ACT_6_STOP),
        exactly(six, read(t0, Csr::SEPC)),
        number(six, t1, h.stop),
        bne(six, t0, t1, ACT_6_STOP),
        exactly(six, read(t0, Csr::SSTATUS)),
        number(six, t1, h.supervisor),
        exactly(
            six,
            Instruction::Set {
                rd: t0,
                how: Set::And(t0, t1),
            },
        ),
        bne(six, t0, t1, ACT_6_STOP),
        exactly(seven, read(t0, Csr::SATP)),
        number(seven, t1, h.word),
        bne(seven, t0, t1, ACT_7_STOP),
        exactly(eight, FORGET),
        exactly(eight, write(Csr::SCAUSE, zero)),
        number(eight, t0, stop_address(h)),
        exactly(eight, write(Csr::STVEC, t0)),
    ]
}

/// The one list of registers every entry writes, `at_entry`'s, each whole through `t0`, as
/// a step of `part`: the status, the interrupts that are open, a guest's where the machine
/// has the hypervisor's registers, the scratch register and the interrupts that wait.
fn list(part: Part, hypervisor: Hypervisor) -> [Option<Step>; 10] {
    let t0 = Register::T0;
    [
        number(part, t0, at_entry::status()),
        exactly(part, write(Csr::SSTATUS, t0)),
        number(part, t0, at_entry::OPEN),
        exactly(part, write(Csr::SIE, t0)),
        guest(hypervisor, number(part, t0, at_entry::GUEST_OPEN)),
        guest(hypervisor, exactly(part, write(Csr::HIE, t0))),
        number(part, t0, at_entry::SCRATCH),
        exactly(part, write(Csr::SSCRATCH, t0)),
        number(part, t0, at_entry::PENDING),
        exactly(part, write(Csr::SIP, t0)),
    ]
}

/// The routine's act 9: the stack's top, and the jump into the kernel's ordinary code, past
/// the first code page.
fn act_9(h: &Handed) -> [Option<Step>; 2] {
    let nine = Part::Act(Act::Nine);
    [
        number(nine, Register::SP, h.top),
        step(nine, Is::Jump { to: BEGUN }),
    ]
}

/// How an entry is come to: by a trap, with interrupts closed by the machine, so the status
/// is read first, as the machine wrote it; or from the kernel's own code, which may have the
/// timer open, so interrupts are closed first.
#[derive(Clone, Copy)]
enum Arrive {
    /// By a trap.
    Trapped,
    /// From the kernel's own code, interrupts perhaps open.
    Open,
}

/// The head of every entry but the routine, at its place `at`, as a step of `part`: the
/// status read first, for a trap, or interrupts closed first, for an entry from the
/// kernel's own code; then the trap address written, the entry's stop on no stack; and this
/// kernel's own table's word, translations forgotten. Nothing is loaded or stored before it.
fn arrive(part: Part, at: usize, h: &Handed, arrive: Arrive) -> [Option<Step>; 7] {
    let t0 = Register::T0;
    let first = match arrive {
        Arrive::Trapped => read(Register::A0, Csr::SSTATUS),
        Arrive::Open => interrupts(CsrOp::Clear),
    };
    [
        step(Part::Between, Is::Zeros { to: at }),
        exactly(part, first),
        number(part, t0, stop_address(h)),
        exactly(part, write(Csr::STVEC, t0)),
        number(part, t0, h.word),
        exactly(part, write(Csr::SATP, t0)),
        exactly(part, FORGET),
    ]
}

/// Every general register made zero, as a step of `part`, but `zero`, the stack pointer and
/// those in `kept`, in the order of their numbers, then nothing to [`MOST`]: at most one step
/// for each of those registers, which [`MOST`] counts.
fn clear(part: Part, kept: &[Register]) -> [Option<Step>; MOST] {
    let kept: [Option<Register>; 3] = core::array::from_fn(|k| kept.get(k).copied());
    let mut all = [None; MOST];
    let made = Register::ALL_BUT_ZERO_AND_SP
        .into_iter()
        .filter(|register| !kept.contains(&Some(*register)))
        .map(|register| exactly(part, zero(register)));
    for (slot, step) in all.iter_mut().zip(made) {
        *slot = step;
    }
    all
}

/// The tail of the entry and of the routine between two pieces, as a step of `part`: the
/// stack's top, afresh; the call, to its place past the first code page; and the jump to the
/// entry's stop, should the call come back.
fn leave(part: Part, h: &Handed, to: usize) -> [Option<Step>; 3] {
    [
        number(part, Register::SP, h.top),
        step(part, Is::Call { to }),
        step(part, Is::Jump { to: TRAP_STOP_AT }),
    ]
}

/// The wait, at its place: the ordinary trap entry made the trap address, and interrupts
/// opened, by the one thing that opens; then the `wfi` and the jump back to it.
fn wait(h: &Handed) -> [Option<Step>; 6] {
    let wait = Part::Wait;
    let t0 = Register::T0;
    [
        step(Part::Between, Is::Zeros { to: WAIT }),
        number(wait, t0, h.ordinary),
        exactly(wait, write(Csr::STVEC, t0)),
        exactly(wait, interrupts(CsrOp::Set)),
        exactly(wait, Instruction::Wfi),
        exactly(wait, BACK),
    ]
}

/// The way into user mode, after its head and the list: every register a user piece or
/// the trap back depends on written whole from what it was handed, the status, the
/// hypervisor's where the machine has it, what user mode may count, what else it may turn
/// on and where it begins; any reservation given up, on the top word of the kernel's stack;
/// the user domain's stack; its page table, translations forgotten before and after; every
/// instruction read forgotten; and last, the ordinary trap entry made the trap address,
/// beside the opening `sret` makes.
fn to_user(h: &Handed, hypervisor: Hypervisor) -> [Option<Step>; 14] {
    let part = Part::WayIn;
    let t0 = Register::T0;
    [
        exactly(part, write(Csr::SSTATUS, Register::A1)),
        guest(hypervisor, exactly(part, write(Csr::HSTATUS, Register::A6))),
        exactly(part, write(Csr::SCOUNTEREN, Register::A2)),
        exactly(part, write(Csr::SENVCFG, Register::A3)),
        exactly(part, write(Csr::SEPC, Register::A4)),
        number(part, t0, h.top.wrapping_sub(wide(WORD_LEN))),
        exactly(part, GIVE_UP_RESERVATION),
        exactly(part, copy(Register::SP, Register::A5)),
        exactly(part, FORGET),
        exactly(part, write(Csr::SATP, Register::A0)),
        exactly(part, FORGET),
        exactly(part, FENCE_I),
        number(part, t0, h.ordinary),
        exactly(part, write(Csr::STVEC, t0)),
    ]
}

/// The opening of the timer for a kernel's piece, at its place: the ordinary trap entry made
/// the trap address and interrupts opened, together, and back.
fn open(h: &Handed) -> [Option<Step>; 5] {
    let open = Part::Open;
    let t0 = Register::T0;
    [
        step(Part::Between, Is::Zeros { to: OPEN }),
        number(open, t0, h.ordinary),
        exactly(open, write(Csr::STVEC, t0)),
        exactly(open, interrupts(CsrOp::Set)),
        exactly(open, RET),
    ]
}

/// The closing of interrupts every stop with a line makes first, at its place: interrupts
/// closed, the trap address the entry's stop on no stack, and back.
fn close(h: &Handed) -> [Option<Step>; 5] {
    let close = Part::Close;
    let t0 = Register::T0;
    [
        step(Part::Between, Is::Zeros { to: CLOSE }),
        exactly(close, interrupts(CsrOp::Clear)),
        number(close, t0, stop_address(h)),
        exactly(close, write(Csr::STVEC, t0)),
        exactly(close, RET),
    ]
}

/// `ecall`: the call of the firmware.
const ECALL: Instruction = Instruction::Ecall;

/// The place of a call of the firmware's debug console, `part` of the page at `at`, which
/// asks its `function`: the call that writes a line, at [`LINE`], and the call that reads
/// what was typed, at [`READ`] (`records/briefs/113`), said once for both. In the kernel of
/// the device's hart, the call, its numbers each set by its own instructions, the debug
/// console's extension and its function, and the address's high word zero, then the call
/// and back; the caller hands the length in `a0` and the address in `a1`, and has the
/// firmware's answer back in `a0` and `a1`. In every other kernel a stop on no stack, as at
/// the end of the run's place, so that no other kernel can write to the console nor read
/// from it (`records/briefs/101`, decided 2).
fn console(
    part: Part,
    at: usize,
    function: u64,
    h: &Handed,
    hypervisor: Hypervisor,
) -> [Option<Step>; 6] {
    let place = step(Part::Between, Is::Zeros { to: at });
    match h.device {
        Device::Calls => [
            place,
            number(part, Register::A7, firmware::DEBUG_CONSOLE),
            number(part, Register::A6, function),
            number(part, Register::A2, firmware::HIGH_WORD),
            exactly(part, ECALL),
            exactly(part, RET),
        ],
        Device::Stops => {
            let [_, close, sie, hie, wait, back] = stop_of(part, Is::At(at), hypervisor);
            [place, close, sie, hie, wait, back]
        }
    }
}

/// The call of the firmware that sets the timer, at its place: the time extension and its
/// function that sets the timer, then the call and back. The caller hands the reading in
/// `a0`, and has the firmware's answer back in `a0` and `a1`.
fn timer() -> [Option<Step>; 5] {
    let part = Part::Timer;
    [
        step(Part::Between, Is::Zeros { to: TIMER }),
        number(part, Register::A7, firmware::TIME),
        number(part, Register::A6, firmware::SET_TIMER),
        exactly(part, ECALL),
        exactly(part, RET),
    ]
}

/// The place of the end of the run: in the kernel of the device's hart, the call of the
/// firmware that shuts the machine down, its extension, its function, the type of reset and
/// the reason each set by its own instructions, then the call and back, should the firmware
/// refuse; in every other kernel a stop on no stack, as every stop of the page is, so that
/// no other kernel can ask the firmware to end the run.
fn end(h: &Handed, hypervisor: Hypervisor) -> [Option<Step>; 7] {
    let part = Part::End;
    let place = step(Part::Between, Is::Zeros { to: END });
    match h.device {
        Device::Calls => [
            place,
            number(part, Register::A7, firmware::SYSTEM_RESET),
            number(part, Register::A6, firmware::RESET),
            number(part, Register::A0, firmware::SHUTDOWN),
            number(part, Register::A1, firmware::NO_REASON),
            exactly(part, ECALL),
            exactly(part, RET),
        ],
        Device::Stops => {
            let [_, close, sie, hie, wait, back] = stop_of(part, Is::At(END), hypervisor);
            [place, close, sie, hie, wait, back, None]
        }
    }
}

/// The silent stop, at its place, the same in every kernel: each of the four words it is
/// handed copied into its own register of the four a stopped hart leaves its reason in,
/// `silent::REGISTERS`, from the register it is handed in, `silent::HANDED_IN`; then every
/// interrupt closed and the wait for ever, as a stop on no stack closes and waits.
fn silent_stop(hypervisor: Hypervisor) -> [Option<Step>; 10] {
    let part = Part::Silent;
    let [number, first, second, third] = silent::REGISTERS;
    let [a0, a1, a2, a3] = silent::HANDED_IN;
    let [place, close, sie, hie, wait, back] = stop_of(part, Is::Zeros { to: SILENT }, hypervisor);
    [
        place,
        exactly(part, copy(number, a0)),
        exactly(part, copy(first, a1)),
        exactly(part, copy(second, a2)),
        exactly(part, copy(third, a3)),
        close,
        sie,
        hie,
        wait,
        back,
    ]
}

impl fmt::Display for Act {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let number = match self {
            Act::One => 1,
            Act::Two => 2,
            Act::Three => 3,
            Act::Four => 4,
            Act::Five => 5,
            Act::Six => 6,
            Act::Seven => 7,
            Act::Eight => 8,
            Act::Nine => 9,
        };
        write!(out, "act {number}")
    }
}

impl fmt::Display for Part {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Part::Act(act) => write!(out, "{act}"),
            Part::Stop(Stop::AfterWrite) => write!(out, "the stop after the write"),
            Part::Stop(Stop::Act3) => write!(out, "the stop of act 3"),
            Part::Stop(Stop::Act6) => write!(out, "the stop of act 6"),
            Part::Stop(Stop::Act7) => write!(out, "the stop of act 7"),
            Part::Stop(Stop::Entry) => write!(out, "the trap entry's stop"),
            Part::Number => write!(out, "the word that says the number"),
            Part::Complement => write!(out, "its complement"),
            Part::Entry => write!(out, "the ordinary trap entry"),
            Part::Wait => write!(out, "the wait"),
            Part::Afresh => write!(out, "the routine between two pieces"),
            Part::WayIn => write!(out, "the way into user mode"),
            Part::Open => write!(out, "the opening"),
            Part::Close => write!(out, "the closing"),
            Part::Line => write!(out, "the call that writes a line"),
            Part::Timer => write!(out, "the call that sets the timer"),
            Part::End => write!(out, "the place of the end of the run"),
            Part::Silent => write!(out, "the silent stop"),
            Part::Read => write!(out, "the call that reads"),
            Part::Between => write!(out, "what lies between the parts"),
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
