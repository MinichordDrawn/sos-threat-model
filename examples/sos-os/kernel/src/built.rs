//! A hart's kernel's first code page as built, read whole and held to the page as designed
//! with that hart's numbers. `harts.md`, "The harts", how a hart begins; "How it is built,
//! in order", step 6: the routine, the ordinary trap entry, its stop and the wait, each at
//! its place in the first code page, and every other byte of it zero.
//!
//! [`read`] is handed the first code page of a hart's kernel's image, [`READ`] bytes, and
//! the numbers of that hart, [`Handed`]. It walks the page along the steps of the page as
//! designed, `first_page::page`, from its first byte to its last, and says whether every
//! step is there; and otherwise [`Unlike`]: where, in which part of the page, what should be
//! there and what is. An instruction is held to the design's by its word, so one that
//! differs from it in any field is another; a number the assembler built in several
//! instructions is worked out whole, as the machine would, from those instructions alone;
//! a comparison, a jump, a call and an address are held to the place each goes to; zeros
//! are held byte by byte. So nothing gets by it that is not the page as designed.
//!
//! Boot's build, which builds the four kernels, reads each built file's first code page
//! with it and refuses to link a kernel whose page is not the page as designed with its
//! hart's numbers; and boot reads each kernel's first code page with it where it lies,
//! before any hart is started. Both by `as_laid`, which reads the rest of the kernel's
//! instructions by `past`'s look. Everything is plain logic over the bytes, tested on the
//! host.

use crate::first_page::{self, Is, Part, Step};
use crate::hypervisor::Hypervisor;
use crate::instruction::{Instruction, Register, Set};
use crate::routine::Handed;
use core::fmt;

/// How many bytes of a kernel's image the reader is handed: its first code page, whole.
pub const READ: usize = first_page::LEN;

/// What lies where a step of the page should be, and is not it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    /// An instruction, as read from its word.
    Instruction(Instruction),
    /// A register set to a number by the instructions there: what it holds after them, or
    /// `None` where that is not known from them alone.
    Set {
        /// The register.
        rd: Register,
        /// What it holds.
        value: Option<u64>,
    },
    /// A word of data.
    Word(u64),
    /// A byte that is not zero.
    Byte(u8),
    /// The step before ends here, not where this step begins.
    Here,
    /// The end of the page.
    End,
}

/// The first step of the page that is not there: where, in bytes from the start of the
/// image, which part of the page, what should be there and what is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unlike {
    /// Where.
    pub at: usize,
    /// Which part of the page.
    pub part: Part,
    /// What should be there.
    pub expected: Is,
    /// What is.
    pub found: Found,
}

/// Whether `page`, the first code page of a hart's kernel's image, is the page as designed
/// with `handed`, that hart's numbers, on a machine that has the hypervisor's registers or
/// not; and otherwise the first step that is not there.
pub fn read(page: &[u8; READ], handed: &Handed, hypervisor: Hypervisor) -> Result<(), Unlike> {
    let mut at = 0;
    for step in first_page::page(handed, hypervisor) {
        at = one(page, at, step)?;
    }
    // The design ends with zeros to the page's last byte, so the walk has read it all.
    if at == READ {
        Ok(())
    } else {
        Err(Unlike {
            at,
            part: Part::Between,
            expected: Is::Zeros { to: READ },
            found: Found::Here,
        })
    }
}

/// Whether `step` is in `page` at `at`, and if so where the next step begins.
fn one(page: &[u8; READ], at: usize, step: Step) -> Result<usize, Unlike> {
    let unlike = |at, found| Unlike {
        at,
        part: step.part,
        expected: step.is,
        found,
    };
    match step.is {
        Is::Instruction(instruction) => exactly(page, at, instruction).map_err(|f| unlike(at, f)),
        Is::Bne { rs1, rs2, to } => {
            let offset = distance(at, to);
            exactly(page, at, Instruction::Bne { rs1, rs2, offset }).map_err(|f| unlike(at, f))
        }
        Is::Jump { to } => {
            let offset = distance(at, to);
            let jump = Instruction::Jal {
                rd: Register::ZERO,
                offset,
            };
            exactly(page, at, jump).map_err(|f| unlike(at, f))
        }
        Is::Call { to } => {
            let (upper, lower) = split(distance(at, to));
            let ra = Register::RA;
            let first = exactly(
                page,
                at,
                Instruction::Auipc {
                    rd: ra,
                    offset: upper,
                },
            )
            .map_err(|f| unlike(at, f))?;
            let jump = Instruction::Jalr {
                rd: ra,
                rs1: ra,
                offset: lower,
            };
            exactly(page, first, jump).map_err(|f| unlike(first, f))
        }
        Is::Address { rd, to } => {
            let (upper, lower) = split(distance(at, to));
            let first = exactly(page, at, Instruction::Auipc { rd, offset: upper })
                .map_err(|f| unlike(at, f))?;
            let add = Instruction::Set {
                rd,
                how: Set::AddNumber(rd, lower.cast_unsigned()),
            };
            exactly(page, first, add).map_err(|f| unlike(first, f))
        }
        Is::Number { rd, value } => number(page, at, rd, value).map_err(|f| unlike(at, f)),
        Is::Word(word) => {
            let found = word_at(page, at)
                .ok_or(Found::End)
                .map_err(|f| unlike(at, f))?;
            if found == word {
                Ok(at.saturating_add(WORD))
            } else {
                Err(unlike(at, Found::Word(found)))
            }
        }
        Is::Zeros { to } => {
            let gap = page.get(at..to).ok_or_else(|| unlike(at, Found::Here))?;
            match gap.iter().position(|byte| *byte != 0) {
                None => Ok(to),
                Some(into) => {
                    let at = at.saturating_add(into);
                    let byte = page.get(at).copied().unwrap_or(0);
                    Err(unlike(at, Found::Byte(byte)))
                }
            }
        }
        Is::At(place) => {
            if at == place {
                Ok(at)
            } else {
                Err(unlike(at, Found::Here))
            }
        }
    }
}

/// How many bytes an instruction of the page is.
const INSTRUCTION: usize = 4;

/// How many bytes a word of data is.
const WORD: usize = 8;

/// The four bytes at `at`, or `None` past the end of the page.
fn four(page: &[u8; READ], at: usize) -> Option<[u8; INSTRUCTION]> {
    let end = at.checked_add(INSTRUCTION)?;
    page.get(at..end)?.try_into().ok()
}

/// The word of data at `at`, as the machine reads one, or `None` past the end of the page.
fn word_at(page: &[u8; READ], at: usize) -> Option<u64> {
    let end = at.checked_add(WORD)?;
    let bytes: [u8; WORD] = page.get(at..end)?.try_into().ok()?;
    Some(u64::from_le_bytes(bytes))
}

/// Whether the four bytes at `at` are `instruction`'s word, and if so where the next step
/// begins; otherwise what is there.
fn exactly(page: &[u8; READ], at: usize, instruction: Instruction) -> Result<usize, Found> {
    let bytes = four(page, at).ok_or(Found::End)?;
    match instruction.word() {
        Some(word) if word == u32::from_le_bytes(bytes) => Ok(at.saturating_add(INSTRUCTION)),
        _ => Err(Found::Instruction(Instruction::of(bytes))),
    }
}

/// Whether the instructions at `at` set `rd` to `value`, each from numbers in it and from
/// `rd` alone, as the assembler builds a number, and if so where the next step begins;
/// otherwise what is there: the first instruction, where it sets no such thing, or what the
/// register holds after them.
fn number(page: &[u8; READ], at: usize, rd: Register, value: u64) -> Result<usize, Found> {
    let mut held: Option<u64> = None;
    let mut end = at;
    while let Some(bytes) = four(page, end) {
        let Instruction::Set { rd: set, how } = Instruction::of(bytes) else {
            break;
        };
        let from_itself = how
            .sources()
            .iter()
            .flatten()
            .all(|from| *from == rd || *from == Register::ZERO);
        if set != rd || !from_itself {
            break;
        }
        let before = held;
        held = how.value(|from| {
            if from == Register::ZERO {
                Some(0)
            } else {
                before
            }
        });
        end = end.saturating_add(INSTRUCTION);
    }
    if end == at {
        let first = four(page, at).ok_or(Found::End)?;
        return Err(Found::Instruction(Instruction::of(first)));
    }
    if held == Some(value) {
        Ok(end)
    } else {
        Err(Found::Set { rd, value: held })
    }
}

/// How many bytes from `at` to `to`, both in the page or past it: what a branch or a jump at
/// `at` is given to go to `to`. Both are far inside the numbers.
fn distance(at: usize, to: usize) -> i64 {
    match (i64::try_from(at), i64::try_from(to)) {
        (Ok(at), Ok(to)) => to.wrapping_sub(at),
        _ => i64::MAX,
    }
}

/// `offset` as `auipc` and the instruction after it carry it: the number `auipc` adds, whose
/// low twelve bits are zero, and the twelve bits signed the next adds, which the assembler
/// rounds the first to.
fn split(offset: i64) -> (u64, i64) {
    let upper = offset.wrapping_add(0x800) & !0xFFF;
    (upper.cast_unsigned(), offset.wrapping_sub(upper))
}

/// What should be at a step, said where it is.
struct Expected(Is, usize);

impl fmt::Display for Expected {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Expected(is, at) = *self;
        match is {
            Is::Instruction(instruction) => write!(out, "{}", instruction.at(at)),
            Is::Bne { rs1, rs2, to } => write!(out, "bne {rs1}, {rs2}, to {to:#x}"),
            Is::Jump { to } => write!(out, "jal zero, to {to:#x}"),
            Is::Call { to } => write!(out, "a call of {to:#x}, by auipc ra and jalr ra"),
            Is::Number { rd, value } => {
                write!(out, "{rd} set to {value:#x} from numbers and itself alone")
            }
            Is::Address { rd, to } => write!(
                out,
                "{rd} set to where {to:#x} is linked, by auipc {rd} and addi {rd}"
            ),
            Is::Word(word) => write!(out, "the word {word:#x}"),
            Is::Zeros { to } => write!(out, "zeros to {to:#x}"),
            Is::At(place) => write!(out, "the next step, at {place:#x}"),
        }
    }
}

/// What is at a step, said where it is.
struct Said(Found, usize);

impl fmt::Display for Said {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Said(found, at) = *self;
        match found {
            Found::Instruction(instruction) => write!(out, "{}", instruction.at(at)),
            Found::Set {
                rd,
                value: Some(value),
            } => write!(out, "{rd} set to {value:#x}"),
            Found::Set { rd, value: None } => write!(out, "{rd} set to a value not known"),
            Found::Word(word) => write!(out, "the word {word:#x}"),
            Found::Byte(byte) => write!(out, "the byte {byte:#04x}"),
            Found::Here => write!(out, "the step before ends here"),
            Found::End => write!(out, "the end of the page"),
        }
    }
}

impl fmt::Display for Unlike {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "at {:#x}, in {}, where {} should be, {}",
            self.at,
            self.part,
            Expected(self.expected, self.at),
            Said(self.found, self.at)
        )
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
pub(crate) mod tests;
