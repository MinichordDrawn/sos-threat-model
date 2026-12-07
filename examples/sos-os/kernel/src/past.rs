//! What lies past a hart's kernel's first code page, in the first run of its code pages, its
//! instructions: nothing that changes what the machine does under it. `records/briefs/63`,
//! decided 2 as changed; `harts.md`, "How it is built, in order", step 6: everything a kernel
//! does to the machine's registers of control lies in its first code page, so that reading
//! 4,096 bytes says what a kernel can do to the machine.
//!
//! [`look`] is handed the words of a kernel's first run past its first code page, in order,
//! [`WORDS`] of them, from [`FROM`] to [`TO`] in bytes from the start of its image, and makes
//! two looks in one pass.
//!
//! **The look at the instructions** reads them one after another from [`FROM`], each as long
//! as the two low bits of its first byte say: four bytes where both are set, and two
//! otherwise, two bytes of zeros among them. At every instruction it refuses any of the
//! system's that changes what the machine does: a write of any register of control, by any
//! instruction that writes one, with any bits but none; a return from a trap, to any mode; a
//! call of the firmware; a forgetting of translations; and any other but a read of a register
//! of control and the wait for an interrupt. A read of a register is no write. This look says
//! what the kernel's code, as built, does, where the run holds instructions and the zeros
//! between them and nothing else, as the kernels' link lays it: read so, every function the
//! link placed in the run of each kernel built for `records/briefs/63`, of both builds, began
//! where an instruction begins. Something in the run that is not an instruction would put
//! the reading out of step, and this look would then not be of the code as built.
//!
//! **The look at every second byte** reads the four bytes at each place where no instruction
//! begins, as an instruction would be read if a kernel jumped there, and refuses there what
//! the look past the page refused before `records/briefs/63`: a write of the trap address, of
//! the table's word or of the status, `stvec`, `satp` and `sstatus`, and the return to user
//! mode, `sret`; and a call of the firmware. It is not whole. The numbers inside ordinary
//! instructions make words that read as other writes of registers of control there, and
//! which a build holds is chance, so it does not refuse those. A place where no instruction
//! begins is reached only by a kernel doing wrong, and what holds a kernel doing wrong is
//! argued, and not enforced, until the firmware is ours (`harts.md`, "Not settled").
//!
//! It is one fixed pass. Every instruction of the system's is of four bytes, its opcode in
//! its first byte, and every place an instruction may begin is a second byte; so the look
//! reads one byte for each place, which says both how long an instruction that begins there
//! is and whether it could be one of the system's, and reads four bytes only where it could.
//! An instruction of the system's whose first byte lies in the run's last two bytes would run
//! on into the read-only data, which cannot be run; it is refused all the same, by either
//! look.
//!
//! The read-only data, the second run, is not looked at: no table maps it to run. Boot's
//! build looks at the built file this way, and boot at the kernel where it lies, with the
//! same function, after the reader of the first code page, `built`, by `as_laid`.

use crate::first_page;
use crate::instruction::Instruction;
use core::fmt;
use sos_parts::page::{KERNEL_INSTRUCTION_PAGES, PAGE_LEN};
use sos_parts::paged::WORD_LEN;

/// Where the look begins, in bytes from the start of a kernel's image: just past its first
/// code page.
pub const FROM: usize = first_page::LEN;

/// Where the look ends, in bytes from the start of a kernel's image: just past the first run
/// of its code pages, its instructions.
pub const TO: usize = KERNEL_INSTRUCTION_PAGES * PAGE_LEN;

/// How many words the look is handed: every word from [`FROM`] to [`TO`].
pub const WORDS: usize = (TO - FROM) / WORD_LEN;

// The run past the first page is whole words, so the look is handed it word by word.
const _: () = assert!(
    FROM < TO && FROM.is_multiple_of(WORD_LEN) && TO.is_multiple_of(WORD_LEN),
    "the run past a kernel's first code page is not whole words"
);

/// What an instruction found past the first code page does to the machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Writes a register of control.
    Write,
    /// Returns from a trap.
    Return,
    /// Calls the firmware.
    Call,
    /// Forgets translations.
    Forget,
    /// Is another instruction of the system's: neither a read of a register of control nor
    /// the wait for an interrupt.
    Other,
    /// Begins an instruction of the system's in the run's last two bytes, which would run on
    /// into its read-only data.
    Across,
}

/// Which look found an instruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// The look at the instructions: an instruction begins where it lies.
    Instructions,
    /// The look at every second byte: no instruction begins where it lies.
    Halves,
}

/// An instruction past the first code page that changes what the machine does: where it
/// begins, in bytes from the start of the image, which look found it, what it does, and its
/// word as laid. For an instruction that would run on past the run, its word holds the two
/// bytes in the run and zeros above.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Forbidden {
    /// Where it begins.
    pub at: usize,
    /// Which look found it.
    pub by: By,
    /// What it does.
    pub kind: Kind,
    /// Its word.
    pub word: u32,
}

/// Why the look refused the run, with `E` why a word of it could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Past<E> {
    /// An instruction that changes what the machine does: the first found.
    Found(Forbidden),
    /// The run ended at this place, before its last word.
    Short {
        /// Where the word not handed lies.
        at: usize,
    },
    /// The word at this place could not be read, for this reason.
    Unread {
        /// Where the word lies.
        at: usize,
        /// Why.
        why: E,
    },
}

/// Whether the words `words` hands, the first [`WORDS`] of them, the run of a kernel's
/// instructions past its first code page as the machine reads them, hold, by the two looks,
/// no instruction that changes what the machine does; and otherwise the first, or where a
/// word was not handed or not read. It reads no word past the run.
pub fn look<E>(words: impl Iterator<Item = Result<[u8; WORD_LEN], E>>) -> Result<(), Past<E>> {
    let mut words = words.take(WORDS);
    let mut at = FROM;
    let mut begins = FROM;
    let mut this = next(&mut words, at)?;
    for k in 1..=WORDS {
        let after = at.saturating_add(WORD_LEN);
        let following = if k < WORDS {
            Some(next(&mut words, after)?)
        } else {
            None
        };
        word(this, following, at, &mut begins).map_err(Past::Found)?;
        if let Some(following) = following {
            this = following;
        }
        at = after;
    }
    Ok(())
}

/// The next word of the run, which lies at `at`, or why it is not there.
fn next<E>(
    words: &mut impl Iterator<Item = Result<[u8; WORD_LEN], E>>,
    at: usize,
) -> Result<[u8; WORD_LEN], Past<E>> {
    match words.next() {
        Some(Ok(word)) => Ok(word),
        Some(Err(why)) => Err(Past::Unread { at, why }),
        None => Err(Past::Short { at }),
    }
}

/// The four places of `this`, the word at `at`, with `following` the word after it in the
/// run, or `None` for the run's last, and `begins` where the next instruction begins, which
/// it moves on past each instruction that begins in `this`: the first instruction there that
/// changes what the machine does, by either look.
fn word(
    this: [u8; WORD_LEN],
    following: Option<[u8; WORD_LEN]>,
    at: usize,
    begins: &mut usize,
) -> Result<(), Forbidden> {
    let [b0, b1, b2, b3, b4, b5, b6, b7] = this;
    let [n0, n1] = match following {
        Some([n0, n1, ..]) => [n0, n1],
        None => [0, 0],
    };
    for (into, bytes) in [
        (0, [b0, b1, b2, b3]),
        (2, [b2, b3, b4, b5]),
        (4, [b4, b5, b6, b7]),
        (6, [b6, b7, n0, n1]),
    ] {
        let [first, ..] = bytes;
        let place = at.saturating_add(into);
        // Places are two bytes apart and instructions two or four long, so the next
        // instruction begins here or two bytes on: never between two places.
        let by = if place == *begins {
            *begins = place.saturating_add(length(first));
            By::Instructions
        } else {
            By::Halves
        };
        if !could_begin(first) {
            continue;
        }
        let word = u32::from_le_bytes(bytes);
        let kind = match (into, following, by) {
            (6, None, _) => Some(Kind::Across),
            (_, _, By::Instructions) => kind(word),
            (_, _, By::Halves) => loose(word),
        };
        if let Some(kind) = kind {
            return Err(Forbidden {
                at: place,
                by,
                kind,
                word,
            });
        }
    }
    Ok(())
}

/// How many bytes long an instruction that begins with `byte` is: four where its two low bits
/// are both set, and two otherwise. Longer instructions the machine has none of.
const fn length(byte: u8) -> usize {
    if byte & 0b11 == 0b11 {
        4
    } else {
        2
    }
}

/// The opcode of the system's instructions, the seven low bits of the first byte: every read
/// and write of a register of control, every return from a trap, the call of the firmware,
/// the forgetting of translations and the wait.
const SYSTEM: u8 = 0x73;

/// Which bits of an instruction's first byte are its opcode.
const OPCODE: u8 = 0x7F;

/// Whether an instruction that begins with `byte` could be one of the system's: its opcode
/// is theirs. The eighth bit is the low bit of the register it sets.
const fn could_begin(byte: u8) -> bool {
    byte & OPCODE == SYSTEM
}

/// `wfi`, whole: the wait for an interrupt, which changes nothing.
const WFI: u32 = 0x1050_0073;

/// `ecall`, whole: the call of the firmware.
const ECALL: u32 = 0x0000_0073;

/// `sret`, whole: the return to user mode.
const SRET: u32 = 0x1020_0073;

/// The returns from a trap, whole: to the supervisor's caller, `sret`; the machine's,
/// `mret`; from a trap the machine could not mask, `mnret`; and the debugger's, `dret`.
const RETURNS: [u32; 4] = [SRET, 0x3020_0073, 0x7020_0073, 0x7B20_0073];

/// The seven high bits of the instructions that forget translations: `sfence.vma`,
/// `sinval.vma`, `sfence.w.inval` and `sfence.inval.ir`, and the hypervisor's
/// `hfence.vvma`, `hinval.vvma`, `hfence.gvma` and `hinval.gvma`.
const FORGETS: [u32; 7] = [0x09, 0x0B, 0x0C, 0x11, 0x13, 0x31, 0x33];

/// The registers of control the look at every second byte refuses a write of: the status,
/// `sstatus`; the trap address, `stvec`; and the table's word, `satp`.
const THE_PAGE_S: [u32; 3] = [0x100, 0x105, 0x180];

/// What `word`, an instruction of the system's opcode where an instruction begins, does to
/// the machine, or `None` where it changes nothing: a read of a register of control, by
/// `csrrs` or `csrrc` with no bits or their immediate forms with none, or the wait.
const fn kind(word: u32) -> Option<Kind> {
    let funct3 = word.wrapping_shr(12) & 0b111;
    let source = word.wrapping_shr(15) & 0b1_1111;
    match funct3 {
        // `csrrw` and `csrrwi` write whatever they are given, `zero` and none among it.
        0b001 | 0b101 => Some(Kind::Write),
        // `csrrs`, `csrrc` and their immediate forms write where they are given bits.
        0b010 | 0b011 | 0b110 | 0b111 if source != 0 => Some(Kind::Write),
        0b010 | 0b011 | 0b110 | 0b111 => None,
        0b000 if word == WFI => None,
        0b000 if word == ECALL => Some(Kind::Call),
        0b000 if among(word, &RETURNS) => Some(Kind::Return),
        0b000 if among(word.wrapping_shr(25), &FORGETS) => Some(Kind::Forget),
        // `ebreak`, the hypervisor's loads and stores, and every word no instruction is.
        _ => Some(Kind::Other),
    }
}

/// What the look at every second byte refuses of `word`, four bytes of the system's opcode
/// where no instruction begins: a write of `sstatus`, `stvec` or `satp`, `sret`, or `ecall`;
/// `None` for every other.
const fn loose(word: u32) -> Option<Kind> {
    match kind(word) {
        Some(Kind::Write) if among(word.wrapping_shr(20), &THE_PAGE_S) => Some(Kind::Write),
        Some(Kind::Return) if word == SRET => Some(Kind::Return),
        Some(Kind::Call) => Some(Kind::Call),
        _ => None,
    }
}

/// Whether `word` is one of `list`.
const fn among(word: u32, list: &[u32]) -> bool {
    let mut rest = list;
    while let [first, more @ ..] = rest {
        if *first == word {
            return true;
        }
        rest = more;
    }
    false
}

impl fmt::Display for Kind {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Kind::Write => write!(out, "a write of a register of control"),
            Kind::Return => write!(out, "a return from a trap"),
            Kind::Call => write!(out, "a call of the firmware"),
            Kind::Forget => write!(out, "a forgetting of translations"),
            Kind::Other => write!(out, "an instruction of the system's that is not a read"),
            Kind::Across => write!(
                out,
                "the start of an instruction of the system's that runs past the instructions"
            ),
        }
    }
}

impl fmt::Display for By {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            By::Instructions => write!(out, "where an instruction begins"),
            By::Halves => write!(out, "where no instruction begins"),
        }
    }
}

impl fmt::Display for Forbidden {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Forbidden { at, by, kind, word } = *self;
        let instruction = Instruction::of(word.to_le_bytes());
        write!(out, "at {at:#x}, {by}, {kind}: {}", instruction.at(at))
    }
}

impl<E: fmt::Debug> fmt::Display for Past<E> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Past::Found(forbidden) => write!(out, "{forbidden}"),
            Past::Short { at } => write!(out, "at {at:#x}, the instructions end early"),
            Past::Unread { at, why } => write!(out, "at {at:#x}, a word not read: {why:?}"),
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
