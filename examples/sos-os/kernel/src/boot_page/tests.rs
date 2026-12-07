//! Tests of boot's first code page, read by a decoder of their own: the encodings of the
//! RISC-V specifications, the base set and the compressed one, written out here apart from
//! the page's own making, so that a page made wrong is not read wrong the same way.
//!
//! Each place in the page where an instruction can begin, every second byte, is walked as
//! the hart would run from it: what each instruction there does to the hart's registers and
//! where it goes next. The walk refuses an instruction that touches memory, branches, jumps
//! through a register, calls, is no instruction, or writes a register of the machine's other
//! than the three a stop closes.

extern crate alloc;

use super::*;
use crate::registers::{SIE, TRAP_ADDRESS_MULTIPLE};
use alloc::format;
use alloc::string::String;

/// The machine's register numbers the stop may write: the status, the open interrupts, and a
/// guest's open interrupts.
const SSTATUS: u32 = 0x100;
const SIE_REGISTER: u32 = 0x104;
const HIE: u32 = 0x604;

/// `wfi`, whole.
const WFI: u32 = 0x1050_0073;

/// How a register of the machine's is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Csr {
    /// Written whole from a general register.
    Write(u32),
    /// Bits set from a general register.
    Set(u32),
    /// Bits cleared from a general register.
    Clear(u32),
    /// Written whole from the five bits in the instruction.
    WriteBits(u64),
    /// Bits set from the five bits in the instruction.
    SetBits(u64),
    /// Bits cleared from the five bits in the instruction.
    ClearBits(u64),
}

/// A general register's number as the index of the walk's registers.
fn index(register: u32) -> usize {
    usize::try_from(register).unwrap()
}

/// A place in the page as a signed number, to add a jump's offset to.
fn signed_place(at: usize) -> i64 {
    i64::try_from(at).unwrap()
}

/// What one instruction does, as far as the walk needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Does {
    /// Goes on at the next instruction, `len` bytes on, having written the general register
    /// `set.0`, if any, with `set.1`, where its value is known.
    Next {
        len: usize,
        set: Option<(u32, Option<u64>)>,
    },
    /// Goes on this many bytes from where it lies, and writes no register.
    Jump(i64),
    /// Writes a register of the machine's, `csr`, and goes on four bytes on.
    Csr { csr: u32, how: Csr },
    /// Waits, and goes on four bytes on.
    Wait,
    /// What the walk refuses.
    Refused(&'static str),
}

/// Bits `from` to `from + len - 1` of `word`.
fn bits(word: u32, from: u32, len: u32) -> u32 {
    (word >> from) & ((1 << len) - 1)
}

/// `value`, of `len` bits, sign-extended.
fn signed(value: u32, len: u32) -> i64 {
    let shift = 64 - len;
    (i64::from(value) << shift) >> shift
}

/// What the compressed instruction `h` does.
fn short(h: u32) -> Does {
    if h == 0 {
        return Does::Refused("the half-word of zeros, which is no instruction");
    }
    let next = |set| Does::Next { len: 2, set };
    let rd = bits(h, 7, 5);
    let rd_short = 8 + bits(h, 7, 3);
    match (bits(h, 0, 2), bits(h, 13, 3)) {
        // C.ADDI4SPN: a register from the stack pointer; reserved with no number.
        (0b00, 0b000) => {
            if bits(h, 5, 8) == 0 {
                Does::Refused("a reserved encoding")
            } else {
                next(Some((8 + bits(h, 2, 3), None)))
            }
        }
        (0b00, _) => Does::Refused("a load or a store"),
        // C.NOP, C.ADDI and their hints.
        (0b01, 0b000) => next((rd != 0).then_some((rd, None))),
        // C.ADDIW, reserved for no register.
        (0b01, 0b001) => {
            if rd == 0 {
                Does::Refused("a reserved encoding")
            } else {
                next(Some((rd, None)))
            }
        }
        // C.LI.
        (0b01, 0b010) => {
            let number = signed((bits(h, 12, 1) << 5) | bits(h, 2, 5), 6);
            next((rd != 0).then_some((rd, Some(number.cast_unsigned()))))
        }
        // C.LUI and C.ADDI16SP, reserved with no number; for no register, a hint.
        (0b01, 0b011) => {
            if (bits(h, 12, 1) << 5) | bits(h, 2, 5) == 0 {
                Does::Refused("a reserved encoding")
            } else {
                next((rd != 0).then_some((rd, None)))
            }
        }
        // Shifts and logic between registers.
        (0b01, 0b100) => next(Some((rd_short, None))),
        // C.J.
        (0b01, 0b101) => {
            let offset = (bits(h, 12, 1) << 11)
                | (bits(h, 11, 1) << 4)
                | (bits(h, 9, 2) << 8)
                | (bits(h, 8, 1) << 10)
                | (bits(h, 7, 1) << 6)
                | (bits(h, 6, 1) << 7)
                | (bits(h, 3, 3) << 1)
                | (bits(h, 2, 1) << 5);
            Does::Jump(signed(offset, 12))
        }
        (0b01, _) => Does::Refused("a branch"),
        // C.SLLI.
        (0b10, 0b000) => next(Some((rd, None))),
        // C.MV and C.ADD; C.JR, C.JALR and C.EBREAK.
        (0b10, 0b100) => {
            if bits(h, 2, 5) != 0 {
                next(Some((rd, None)))
            } else if bits(h, 12, 1) == 1 && rd == 0 {
                Does::Refused("a break")
            } else {
                Does::Refused("a jump through a register")
            }
        }
        _ => Does::Refused("a load or a store"),
    }
}

/// What the instruction of four bytes `w` does.
fn long(w: u32) -> Does {
    let rd = bits(w, 7, 5);
    let rs1 = bits(w, 15, 5);
    let csr = bits(w, 20, 12);
    match bits(w, 0, 7) {
        0x6F => {
            if rd != 0 {
                return Does::Refused("a call");
            }
            let offset = (bits(w, 31, 1) << 20)
                | (bits(w, 21, 10) << 1)
                | (bits(w, 20, 1) << 11)
                | (bits(w, 12, 8) << 12);
            Does::Jump(signed(offset, 21))
        }
        0x73 => {
            if rd != 0 && bits(w, 12, 3) != 0 {
                return Does::Refused("a read of a register of the machine's");
            }
            let how = match bits(w, 12, 3) {
                0 if w == WFI => return Does::Wait,
                0 => return Does::Refused("a call to the firmware, a return or a break"),
                1 => Csr::Write(rs1),
                2 => Csr::Set(rs1),
                3 => Csr::Clear(rs1),
                5 => Csr::WriteBits(u64::from(rs1)),
                6 => Csr::SetBits(u64::from(rs1)),
                7 => Csr::ClearBits(u64::from(rs1)),
                _ => return Does::Refused("no instruction"),
            };
            Does::Csr { csr, how }
        }
        _ => Does::Refused("an instruction that is no part of a stop or a jump"),
    }
}

/// What the instruction that begins `at` in `page` does.
fn decode(page: &[u8; LEN], at: usize) -> Does {
    let half = |at: usize| u32::from(u16::from_le_bytes([page[at], page[at + 1]]));
    let low = half(at);
    if low & 0b11 != 0b11 {
        return short(low);
    }
    if at + 4 > LEN {
        return Does::Refused("an instruction of four bytes that runs past the page");
    }
    long(low | (half(at + 2) << 16))
}

/// What the walk knows of a hart.
struct Hart {
    /// The general registers whose value is known.
    registers: [Option<u64>; 32],
    /// Whether the status's interrupt bit is known clear.
    off: bool,
    /// Whether every interrupt is known closed in `sie`.
    sie: bool,
    /// Whether every guest's interrupt is known closed in `hie`.
    hie: bool,
}

impl Hart {
    /// A hart that arrives with nothing known of it but the register that is always zero.
    fn arriving() -> Hart {
        let mut registers = [None; 32];
        registers[0] = Some(0);
        Hart {
            registers,
            off: false,
            sie: false,
            hie: false,
        }
    }

    /// Whether every interrupt is closed, as far as `hypervisor` has interrupts.
    fn closed(&self, hypervisor: Hypervisor) -> bool {
        self.off && self.sie && (self.hie || hypervisor == Hypervisor::Absent)
    }

    /// Writes the register of the machine's `csr` as `how` says, or why the walk refuses.
    fn write(&mut self, csr: u32, how: Csr, hypervisor: Hypervisor) -> Result<(), String> {
        let value = |register: u32| self.registers[index(register)];
        // What the write leaves in the bits it names: closed only where all are known
        // closed.
        let closes_all = match how {
            Csr::Write(r) => value(r) == Some(0),
            Csr::WriteBits(bits) => bits == 0,
            Csr::Clear(r) => value(r) == Some(u64::MAX),
            Csr::ClearBits(_) | Csr::Set(_) | Csr::SetBits(_) => false,
        };
        match csr {
            SSTATUS => {
                self.off = match how {
                    Csr::ClearBits(bits) => self.off || bits & SIE != 0,
                    Csr::Clear(r) => self.off || value(r).is_some_and(|v| v & SIE != 0),
                    Csr::Write(r) => value(r).is_some_and(|v| v & SIE == 0),
                    Csr::WriteBits(bits) => bits & SIE == 0,
                    Csr::Set(_) | Csr::SetBits(_) => false,
                }
            }
            SIE_REGISTER => self.sie = closes_all,
            HIE if hypervisor == Hypervisor::Present => self.hie = closes_all,
            HIE => return Err(String::from("a write of hie, which the machine has not")),
            other => return Err(format!("a write of the machine's register {other:#x}")),
        }
        Ok(())
    }
}

/// Where a walk from a place ends.
#[derive(Debug, PartialEq, Eq)]
enum Ends {
    /// It comes to the stop.
    AtTheStop,
    /// It leaves the page, this far from its start.
    Leaves(i64),
}

/// Walks `page` from `from`, as a hart that arrives there runs it, to the stop, or to where
/// it leaves the page; or why it refuses.
fn walk(page: &[u8; LEN], from: usize, hypervisor: Hypervisor) -> Result<Ends, String> {
    let mut hart = Hart::arriving();
    let mut at = from;
    for _ in 0..LEN {
        if at == STOP {
            return Ok(Ends::AtTheStop);
        }
        match decode(page, at) {
            Does::Next { len, set } => {
                if let Some((register, value)) = set {
                    hart.registers[index(register)] = value;
                }
                at += len;
            }
            Does::Jump(offset) => {
                let to = signed_place(at) + offset;
                match usize::try_from(to) {
                    Ok(to) if to < LEN => at = to,
                    _ => return Ok(Ends::Leaves(to)),
                }
            }
            Does::Csr { csr, how } => {
                hart.write(csr, how, hypervisor)
                    .map_err(|why| format!("{why}, at {at:#x}"))?;
                at += 4;
            }
            Does::Wait => at += 4,
            Does::Refused(why) => return Err(format!("{why}, at {at:#x}")),
        }
        if at >= LEN {
            return Err(format!("runs past the page from {from:#x}"));
        }
    }
    Err(format!("never comes to the stop from {from:#x}"))
}

const BOTH: [Hypervisor; 2] = [Hypervisor::Present, Hypervisor::Absent];

#[test]
fn the_page_is_one_page_and_the_rest_of_boot_begins_past_it() {
    const { assert!(LEN == 4096 && JUMP >= LEN) };
    for hypervisor in BOTH {
        assert_eq!(page(hypervisor).unwrap().len(), LEN);
    }
}

#[test]
fn the_first_instruction_jumps_past_the_page_to_where_the_rest_of_boot_begins() {
    for hypervisor in BOTH {
        let page = page(hypervisor).unwrap();
        let jump = signed_place(JUMP);
        assert_eq!(decode(&page, 0), Does::Jump(jump), "{hypervisor:?}");
        assert_eq!(walk(&page, 0, hypervisor), Ok(Ends::Leaves(jump)));
    }
}

#[test]
fn every_other_place_an_instruction_can_begin_comes_to_the_stop_touching_no_memory() {
    for hypervisor in BOTH {
        let page = page(hypervisor).unwrap();
        for at in (2..LEN).step_by(2) {
            assert_eq!(
                walk(&page, at, hypervisor),
                Ok(Ends::AtTheStop),
                "{hypervisor:?}, from {at:#x}"
            );
        }
    }
}

/// From the stop, every interrupt is closed before its first wait, and from its wait it
/// comes back to the stop, closing them again: interrupts closed, then waiting for ever.
#[test]
fn the_stop_closes_every_interrupt_then_waits_for_ever() {
    for hypervisor in BOTH {
        let page = page(hypervisor).unwrap();
        let mut hart = Hart::arriving();
        let mut at = STOP;
        let mut waited = false;
        for _ in 0..16 {
            let does = decode(&page, at);
            assert!(
                !matches!(does, Does::Refused(_)),
                "{hypervisor:?}: {does:?} at {at:#x}"
            );
            match does {
                Does::Next { len, set } => {
                    if let Some((register, value)) = set {
                        hart.registers[index(register)] = value;
                    }
                    at += len;
                }
                Does::Csr { csr, how } => {
                    hart.write(csr, how, hypervisor).unwrap();
                    at += 4;
                }
                Does::Wait => {
                    assert!(hart.closed(hypervisor), "{hypervisor:?}: waits open");
                    waited = true;
                    at += 4;
                }
                Does::Jump(offset) => at = usize::try_from(signed_place(at) + offset).unwrap(),
                Does::Refused(_) => {}
            }
            if at == STOP {
                break;
            }
        }
        assert!(waited, "{hypervisor:?}: never waits");
        assert_eq!(at, STOP, "{hypervisor:?}: does not come back to the stop");
    }
}

/// The stop is where a trap address may point, which boot's last act makes it, and lies in
/// the page.
#[test]
fn the_stop_lies_in_the_page_at_a_place_a_trap_address_may_name() {
    const { assert!(STOP > 0 && STOP < LEN) };
    assert!(u64::try_from(STOP)
        .unwrap()
        .is_multiple_of(TRAP_ADDRESS_MULTIPLE));
}

/// The place every hart's kernel's routine makes its trap address first, its third distance
/// from where every kernel is linked, which with translation off is a place in boot's first
/// code page: one of the places that come to the stop.
#[test]
fn the_place_every_routine_s_first_act_makes_its_trap_address_is_one_of_those_places() {
    let on = crate::hart_layout::HartLayout::of().unwrap().on;
    let into = on - sos_parts::address::KERNEL_AT;
    assert_eq!(into, sos_parts::routine::ON);
    assert!(
        into > 0 && into < LEN && into.is_multiple_of(2),
        "{into:#x}"
    );
    for hypervisor in BOTH {
        assert_eq!(
            walk(&page(hypervisor).unwrap(), into, hypervisor),
            Ok(Ends::AtTheStop)
        );
    }
}

/// The decoder of these tests reads the encodings it was written from: a few words written
/// out by hand from the specifications.
#[test]
fn the_tests_decoder_reads_the_words_written_out_from_the_specifications() {
    // `jal zero, 0x1004`, `csrci sstatus, 2`, `csrw sie, zero`, `wfi`, `ld a0, 0(a0)`.
    assert_eq!(long(0x0040_106F), Does::Jump(0x1004));
    assert_eq!(
        long(0x1001_7073),
        Does::Csr {
            csr: SSTATUS,
            how: Csr::ClearBits(2)
        }
    );
    assert_eq!(
        long(0x1040_1073),
        Does::Csr {
            csr: SIE_REGISTER,
            how: Csr::Write(0)
        }
    );
    assert_eq!(long(WFI), Does::Wait);
    assert!(matches!(long(0x0005_3503), Does::Refused(_)));
    // `c.nop`, `c.j -4`, `c.li a0, 0`, `c.ld s0, 128(s0)` (the upper half of `csrw hie,
    // zero`), and the half-word of zeros.
    assert_eq!(short(0x0001), Does::Next { len: 2, set: None });
    assert_eq!(short(0xBFF5), Does::Jump(-4));
    assert_eq!(
        short(0x4501),
        Does::Next {
            len: 2,
            set: Some((10, Some(0)))
        }
    );
    assert!(matches!(short(0x6040), Does::Refused(_)));
    assert!(matches!(short(0x0000), Does::Refused(_)));
}
