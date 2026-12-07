//! Boot's first code page, as designed, byte for byte. `harts.md`, "The harts": boot lies
//! where every kernel is linked to run from, and no page table maps it; so a hart whose
//! translation goes, or whose trap comes with translation off, before its kernel's table
//! is the machine's, runs boot's code at the distance it was at in its kernel. Every
//! distance a hart can be at that way is in its kernel's first code page: the routine, the
//! trap entry, and every write of the table's word, which a kernel holds nowhere else. So
//! boot's first code page holds nothing but a jump and stops.
//!
//! Its first instruction, where the firmware enters, jumps past the page to the rest of
//! boot, at [`JUMP`]. Every other place in it where an instruction can begin, every second
//! byte, comes to the one stop at [`STOP`] without touching memory: a sled of `c.nop`s from
//! just after the jump to the stop, the stop, and after it jumps back to the stop. The stop
//! is a stop on no stack: it closes interrupts in the status, closes every interrupt in the
//! register of open interrupts and, where the machine has the hypervisor's registers, every
//! guest's, waits, and goes back to its start, so a hart that arrives inside it closes them
//! all before it waits again. The place every routine's first act makes its trap address,
//! the routine's third distance, is one of the places of the sled.
//!
//! Every instruction is chosen so that each half of it is an instruction too that touches
//! no memory: a hart may arrive at either. That is why the jump goes four bytes past the page
//! and not to its end, whose upper half would be the half-word of zeros, which is no
//! instruction; and why the stop writes the register of a guest's open interrupts from a
//! register it has just made zero, not from `zero`, whose upper half would be a load. The
//! instructions' encodings are the RISC-V specifications', each written out below.
//!
//! [`page`] gives the 4,096 bytes. Boot's build writes them to a file and boot's link lays
//! that file, and nothing else, at the start of boot's code, where the firmware enters it,
//! and the rest of boot from [`JUMP`] on: so boot as built holds the page as designed, and
//! no program source holds it.

use crate::hypervisor::Hypervisor;
use crate::registers::SIE;
use sos_parts::page::PAGE_LEN;

/// How many bytes the page is: one page.
pub const LEN: usize = PAGE_LEN;

/// How far past the page's end the rest of boot begins: four bytes, so that the upper half of
/// the jump there is `c.addi4spn s0, sp, 4`, which writes a register and goes on.
const PAST: usize = 4;

/// Where the page's first instruction jumps, from the start of the page: where the rest of
/// boot begins, past the page.
pub const JUMP: usize = LEN.saturating_add(PAST);

/// How many half-words at the page's end hold the stop and the jumps back to it.
const STOP_HALVES: usize = 16;

/// Where the stop begins, from the start of the page: on a multiple of four, as the address
/// a trap comes to must be, which boot's last act makes it.
pub const STOP: usize = LEN.saturating_sub(STOP_HALVES.saturating_mul(2));

/// `c.nop`: nothing, and on to the next half-word.
const C_NOP: u16 = 0x0001;

/// The general register `a0`, which the stop makes zero before it writes `hie` from it.
const A0: u32 = 10;

/// The machine's status register.
const SSTATUS: u32 = 0x100;

/// The machine's register of open interrupts.
const SIE_REGISTER: u32 = 0x104;

/// The hypervisor's register of a guest's open interrupts.
const HIE: u32 = 0x604;

/// `wfi`.
const WFI: u32 = 0x1050_0073;

/// The page's bytes, for a machine that has the hypervisor's registers or not, `hypervisor`;
/// `None` if a number of the design does not fit the instruction that carries it, which the
/// tests hold it never is.
pub fn page(hypervisor: Hypervisor) -> Option<[u8; LEN]> {
    let stop = Stop::of(hypervisor)?;
    let jump = halves(jal_zero(JUMP)?);
    let mut page = [0; LEN];
    let (halves, _) = page.as_chunks_mut::<2>();
    for (at, half) in (0..LEN).step_by(2).zip(halves) {
        *half = half_at(at, jump, &stop)?.to_le_bytes();
    }
    Some(page)
}

/// The half-word at `at`, an even place in the page, with `jump` the first instruction's
/// two halves and `stop` the stop.
fn half_at(at: usize, jump: [u16; 2], stop: &Stop) -> Option<u16> {
    let [low, high] = jump;
    match (at, at.checked_sub(STOP)) {
        (0, _) => Some(low),
        (2, _) => Some(high),
        (_, None) => Some(C_NOP),
        (_, Some(into)) => match stop.halves().get(into.wrapping_shr(1)) {
            Some(half) => Some(*half),
            None => c_j_back(into),
        },
    }
}

/// The stop's half-words, in order: interrupts off in the status, every interrupt closed,
/// every guest's interrupt closed where the machine has them, the wait, and the jump back
/// to the stop's start.
struct Stop {
    /// The half-words, as many as `len`, and room for more.
    held: [u16; STOP_HALVES],
    /// How many there are.
    len: usize,
}

impl Stop {
    /// The stop for a machine that has the hypervisor's registers or not, `hypervisor`;
    /// `None` if it does not fit its room.
    fn of(hypervisor: Hypervisor) -> Option<Stop> {
        let mut stop = Stop {
            held: [0; STOP_HALVES],
            len: 0,
        };
        stop.word(csrrci_zero(SSTATUS, SIE)?)?;
        stop.word(csrrw_zero(SIE_REGISTER, 0))?;
        if hypervisor == Hypervisor::Present {
            stop.half(c_li_zero(A0)?)?;
            stop.word(csrrw_zero(HIE, A0))?;
        }
        stop.word(WFI)?;
        stop.half(c_j_back(stop.len.checked_mul(2)?)?)?;
        Some(stop)
    }

    /// The half-words, in order.
    fn halves(&self) -> &[u16] {
        self.held.get(..self.len).unwrap_or_default()
    }

    /// Puts `half` after the half-words so far; `None` if there is no room.
    fn half(&mut self, half: u16) -> Option<()> {
        *self.held.get_mut(self.len)? = half;
        self.len = self.len.checked_add(1)?;
        Some(())
    }

    /// Puts `word`, an instruction of four bytes, after the half-words so far, its lower half
    /// first; `None` if there is no room.
    fn word(&mut self, word: u32) -> Option<()> {
        let [low, high] = halves(word);
        self.half(low)?;
        self.half(high)
    }
}

/// The two half-words of `word`, as they lie in memory, the lower first.
fn halves(word: u32) -> [u16; 2] {
    let [a, b, c, d] = word.to_le_bytes();
    [u16::from_le_bytes([a, b]), u16::from_le_bytes([c, d])]
}

/// Bit `n` of `value`, at bit `to`.
fn bit(value: u32, n: u32, to: u32) -> u32 {
    (value.wrapping_shr(n) & 1).wrapping_shl(to)
}

/// Bits `from` to `from + len - 1` of `value`, at bit 0.
fn span(value: u32, from: u32, len: u32) -> u32 {
    value.wrapping_shr(from) & 1_u32.wrapping_shl(len).wrapping_sub(1)
}

/// `jal zero, offset`: a jump `offset` bytes on, which keeps no return address. `None` if
/// `offset` is odd or does not fit the jump's twenty bits, the sign among them.
fn jal_zero(offset: usize) -> Option<u32> {
    let offset = u32::try_from(offset)
        .ok()
        .filter(|offset| offset.is_multiple_of(2) && *offset < 0x10_0000)?;
    Some(
        span(offset, 1, 10).wrapping_shl(21)
            | bit(offset, 11, 20)
            | span(offset, 12, 8).wrapping_shl(12)
            | 0b110_1111,
    )
}

/// `csrrci zero, csr, bits`: clears in the register `csr` the bits of `bits`. `None` if
/// `bits` does not fit the instruction's five.
fn csrrci_zero(csr: u32, bits: u64) -> Option<u32> {
    let bits = u32::try_from(bits).ok().filter(|bits| *bits < 0b10_0000)?;
    Some(csr.wrapping_shl(20) | bits.wrapping_shl(15) | 0b111_u32.wrapping_shl(12) | 0b111_0011)
}

/// `csrrw zero, csr, from`: writes the register `csr` whole from the general register
/// `from`.
fn csrrw_zero(csr: u32, from: u32) -> u32 {
    csr.wrapping_shl(20) | from.wrapping_shl(15) | 0b001_u32.wrapping_shl(12) | 0b111_0011
}

/// `c.li rd, 0`: makes the general register `rd` zero. `None` if `rd` is no register.
fn c_li_zero(rd: u32) -> Option<u16> {
    let rd = Some(rd).filter(|rd| *rd < 32)?;
    u16::try_from(0b010_u32.wrapping_shl(13) | rd.wrapping_shl(7) | 0b01).ok()
}

/// `c.j` back `into` bytes: from `into` bytes into the stop to its start. `None` if `into` is
/// odd or past the jump's reach of 2 KiB.
fn c_j_back(into: usize) -> Option<u16> {
    let back = u32::try_from(into)
        .ok()
        .filter(|back| back.is_multiple_of(2) && *back <= 0x800)?;
    let offset = 0_u32.wrapping_sub(back);
    let word = 0b101_u32.wrapping_shl(13)
        | bit(offset, 11, 12)
        | bit(offset, 4, 11)
        | span(offset, 8, 2).wrapping_shl(9)
        | bit(offset, 10, 8)
        | bit(offset, 6, 7)
        | bit(offset, 7, 6)
        | span(offset, 1, 3).wrapping_shl(3)
        | bit(offset, 5, 2)
        | 0b01;
    u16::try_from(word).ok()
}

// The stop lies on a multiple of four, as a trap address must.
const _: () = assert!(
    STOP.is_multiple_of(4),
    "the stop is not on a multiple of four"
);

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
