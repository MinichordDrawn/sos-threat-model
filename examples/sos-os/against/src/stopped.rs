//! What the tool learns of a stopped hart. `edge.md`, "The device, and its hart": a hart
//! that stops sends nothing; every stop a kernel's own code makes on its stack ends in one
//! routine, the silent stop, which loads four registers and waits for ever, and they are
//! read from outside the machine, by the tool beside it; "How it is built, in order", step
//! 3: the tool knows a stopped hart by that routine's place, and reads its four registers.
//! `records/briefs/101`, decided 5.
//!
//! Each time the machine is stopped the tool reads where every hart is, its program counter
//! and its general registers, as [`Seen`]. [`where_is`] says of one: waiting for the edge, in
//! its kernel's wait; stopped silent, at the silent stop's `wfi` or the jump back to it, with
//! its four registers read back into the reason by the library's `silent::read`; stopped on
//! no stack, at the `wfi` of another stop of its kernel's first code page, with which;
//! stopped at the stop of boot's first code page, at its `wfi` or the jump back; or running.
//! Where each waits for ever is the library's: `first_page::waits_for_ever`, of that hart's
//! numbers, and the `wfi` of `boot_page`'s page. Those are every place a hart waits for
//! ever (`records/briefs/106`, item 2): every stop of a kernel's own code on its stack ends in
//! the silent stop; a stop on no stack waits in its kernel's first code page; a kernel that
//! begins, or goes on, with translation off comes to boot's first code page, at the distance
//! it was at in its kernel, and so to that page's stop; and every stop of boot's ends at the
//! same stop, so no hart parks anywhere else. Boot lies where every kernel is linked, and a
//! kernel's first code page holds zeros where boot's page holds its stop, so the one
//! distance says the one place. The machine is quiet when every hart waits or has stopped
//! for good, [`still`]: a stopped hart never comes to its wait.
//!
//! [`differences`] is the one function the run calls, from two places, the hold of every
//! reading and a boot that sends no row: every hart that has stopped, a difference. The tool
//! runs the kernel with nothing wrong, or with one fault of a stored thing, and the simulator
//! stops no hart for either, so on every run of the tool a stopped hart is a difference.

use crate::difference::{At, Difference};
use crate::emulator::Emulator;
use crate::failure::Failure;
use sos_kernel::first_page::{self, Part};
use sos_kernel::hart_layout::{AFRESH, WAIT};
use sos_kernel::harts::{Number, CARRIERS};
use sos_kernel::instruction::Instruction;
use sos_kernel::routine::{self, Handed};
use sos_kernel::silent::{self, Kept, REGISTERS};
use sos_kernel::{boot_page, hypervisor};
use sos_parts::address::KERNEL_AT;
use sos_parts::page::{KERNEL_CODE_PAGES, PAGE_LEN};
use sos_types::{Hart, HARTS};

/// How many general registers a hart has.
pub const GENERAL: usize = 32;

/// Where one hart is, as the machine stopped shows it: its program counter, as its kernel is
/// linked, and its general registers, `x0` to `x31`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    /// The program counter.
    pub pc: u64,
    /// The general registers, by number.
    pub registers: [u64; GENERAL],
}

/// Where a hart is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Where {
    /// In its kernel's wait for the edge.
    Waiting,
    /// Stopped silent: at the silent stop's wait, its four registers as they hold them and
    /// read back into the reason, or `None` where they hold no reason.
    Silent {
        /// The four registers the silent stop loads, the number first.
        four: [u64; 4],
        /// What they read back as.
        kept: Option<Kept>,
    },
    /// Stopped on no stack, at the wait of this part of its kernel's first code page.
    NoStack(Part),
    /// Stopped at the stop of boot's first code page, with translation off.
    BootPage,
    /// Anywhere else: running.
    Running,
}

/// Where `hart`, seen as `seen`, is.
pub fn where_is(hart: Hart, seen: &Seen) -> Where {
    let Some(distance) = linked_distance(seen.pc) else {
        return Where::Running;
    };
    if (WAIT..AFRESH).contains(&distance) {
        return Where::Waiting;
    }
    if boot_page_wait().is_some_and(|wfi| at_a_wait(distance, wfi)) {
        return Where::BootPage;
    }
    let Some(handed) = Handed::of(&CARRIERS, hart) else {
        return Where::Running;
    };
    let at = first_page::waits_for_ever(&handed, hypervisor::MACHINE)
        .find(|(_, wfi)| at_a_wait(distance, *wfi));
    match at {
        Some((Part::Silent, _)) => {
            let four = REGISTERS.map(|register| {
                seen.registers
                    .get(register.index())
                    .copied()
                    .unwrap_or_default()
            });
            Where::Silent {
                four,
                kept: silent::read(four),
            }
        }
        Some((part, _)) => Where::NoStack(part),
        None => Where::Running,
    }
}

/// How many bytes the jump back after a `wfi` lies past it: one instruction.
const INSTRUCTION: usize = 4;

/// Whether `distance` is that of a hart waiting at the `wfi` at `wfi`, or at the jump back
/// after it: a hart stopped at a `wfi` is seen at it or just past it.
fn at_a_wait(distance: usize, wfi: usize) -> bool {
    distance == wfi || Some(distance) == wfi.checked_add(INSTRUCTION)
}

/// Where the `wfi` of the stop of boot's first code page lies, from the start of the page,
/// read from the page as the library designs it for this machine: the first place from the
/// stop's start, on every second byte, that holds the wait.
fn boot_page_wait() -> Option<usize> {
    let page = boot_page::page(hypervisor::MACHINE)?;
    (boot_page::STOP..boot_page::LEN).step_by(2).find(|at| {
        page.get(*at..at.saturating_add(INSTRUCTION))
            .and_then(|bytes| <[u8; INSTRUCTION]>::try_from(bytes).ok())
            .is_some_and(|word| Instruction::of(word) == Instruction::Wfi)
    })
}

/// How far past where every kernel is linked `pc` lies, if it lies in a kernel's code
/// pages as linked.
fn linked_distance(pc: u64) -> Option<usize> {
    let distance = usize::try_from(pc).ok()?.checked_sub(KERNEL_AT)?;
    (distance < KERNEL_CODE_PAGES.checked_mul(PAGE_LEN)?).then_some(distance)
}

/// The hart of the design the machine's hart `number` carries, by the data.
fn carried(number: usize) -> Option<Hart> {
    CARRIERS.hart(Number(u64::try_from(number).ok()?))
}

/// Whether every hart, `seen` in the order of the machine's numbers, is still: waiting for
/// the edge, or stopped for good. A hart running, or one no data holds, is not.
pub fn still(seen: &[Seen; HARTS]) -> bool {
    seen.iter().enumerate().all(|(number, seen)| {
        carried(number).is_some_and(|hart| !matches!(where_is(hart, seen), Where::Running))
    })
}

/// A hart that has stopped, as the tool says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Halted {
    /// Stopped silent, with its four registers, what they read back as, and for a panic the
    /// name of its file, read where it lies in that hart's kernel's code pages.
    Silent {
        /// The four registers, the number first.
        four: [u64; 4],
        /// What they read back as, or `None` where they hold no reason.
        kept: Option<Kept>,
        /// A panic's file's name, where it could be read.
        file: Option<String>,
    },
    /// Stopped on no stack, at the wait of this part of its kernel's first code page.
    NoStack(Part),
    /// Stopped at the stop of boot's first code page, with translation off.
    BootPage,
}

/// The longest name of a panic's file the tool reads.
const LONGEST_FILE: u64 = 256;

/// Every hart of `emulator`, stopped, that has stopped, as a difference at `at`, in the
/// order of the machine's numbers: the one call of the run.
pub fn differences(emulator: &mut impl Emulator, at: At) -> Result<Vec<Difference>, Failure> {
    let seen = emulator.harts()?;
    let mut found = Vec::new();
    for (number, seen) in seen.iter().enumerate() {
        let Some(hart) = carried(number) else {
            continue;
        };
        let how = match where_is(hart, seen) {
            Where::Waiting | Where::Running => continue,
            Where::NoStack(part) => Halted::NoStack(part),
            Where::BootPage => Halted::BootPage,
            Where::Silent { four, kept } => {
                let file = match kept {
                    Some(Kept::Panic { file, length, .. }) => {
                        file_name(emulator, hart, file, length)?
                    }
                    _ => None,
                };
                Halted::Silent { four, kept, file }
            }
        };
        found.push(Difference::Stopped { at, hart, how });
    }
    Ok(found)
}

/// The name of a panic's file, `length` bytes at `file` as `hart`'s kernel is linked, read
/// where they lie in that kernel's code pages; `None` where they lie elsewhere, are too
/// long, or are no text.
fn file_name(
    emulator: &mut impl Emulator,
    hart: Hart,
    file: u64,
    length: u64,
) -> Result<Option<String>, Failure> {
    let (Some(into), Some(code), Ok(long)) = (
        linked_distance(file),
        routine::start(hart).and_then(|start| usize::try_from(start).ok()),
        usize::try_from(length),
    ) else {
        return Ok(None);
    };
    let ends = into.checked_add(long);
    let pages = KERNEL_CODE_PAGES.checked_mul(PAGE_LEN);
    if length > LONGEST_FILE || ends.zip(pages).is_none_or(|(ends, pages)| ends > pages) {
        return Ok(None);
    }
    let Some(lies) = code.checked_add(into) else {
        return Ok(None);
    };
    let mut bytes = vec![0; long];
    emulator.read(lies, &mut bytes)?;
    Ok(String::from_utf8(bytes).ok())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
