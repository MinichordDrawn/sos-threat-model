//! One instruction of the machine's, read from its bytes and written back as its word: what
//! the reader of a built kernel's first code page, `built`, needs to hold every instruction
//! of the page to the one the page as designed, `first_page`, has there. `harts.md`, "The
//! harts", how a hart begins; "How it is built, in order", step 6.
//!
//! [`Instruction::of`] reads four bytes, little-endian, as the machine fetches them. It names,
//! by what they do, the kinds the page is made of: an instruction that sets a general
//! register from a number in it or from other general registers, [`Instruction::Set`]; a
//! number worked out from where it runs, [`Instruction::Auipc`]; a read or write of a register
//! of the machine's, [`Instruction::Csr`]; a comparison that branches when two registers
//! differ, [`Instruction::Bne`]; a jump, [`Instruction::Jal`], and a jump through a register,
//! [`Instruction::Jalr`]; the request for order, the forgetting of translations, and the
//! wait. It names the kinds the page must not hold by what they would do: a load, a store,
//! an atomic, another branch. Any other is [`Instruction::Other`], with its word. An
//! instruction whose first half-word's two low bits are not both set is two bytes long,
//! [`Instruction::Short`]: the page holds none.
//!
//! [`Instruction::word`] writes an instruction back as its word, field by field, as the
//! RISC-V specifications lay it, or gives none where a field does not fit. A word is read
//! as an instruction only where that instruction is written back as the same word, so a word
//! that differs from it in any field, one the reading does not look at among them, is
//! another instruction: [`Instruction::Other`]. So the reader can hold an instruction to the
//! one the design has by comparing two words.
//!
//! [`Set::value`] works out what a register set from known numbers holds, as the machine does,
//! 64 bits wide, so a number the assembler built in several instructions is read whole. And
//! [`Instruction::at`] says an instruction as the assembler writes it, with where a branch or
//! a jump goes, for a refusal. Everything is plain logic over the bytes, tested on the host.

use core::fmt;

/// A general register, by its number, 0 to 31.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Register(pub u8);

impl Register {
    /// `zero`, which always reads zero and keeps nothing written to it.
    pub const ZERO: Register = Register(0);
    /// `ra`, where a call keeps where it comes back to.
    pub const RA: Register = Register(1);
    /// `sp`, the stack pointer.
    pub const SP: Register = Register(2);
    /// `t0`, the first temporary register.
    pub const T0: Register = Register(5);
    /// `t1`, the second temporary register.
    pub const T1: Register = Register(6);
    /// `s1`, a register the C convention has a callee keep.
    pub const S1: Register = Register(9);
    /// `a0`, which holds the number the firmware hands a hart it starts, and the status the
    /// trap entry hands on.
    pub const A0: Register = Register(10);
    /// `a1`, the second argument.
    pub const A1: Register = Register(11);
    /// `a2`, the third argument.
    pub const A2: Register = Register(12);
    /// `a3`, the fourth argument.
    pub const A3: Register = Register(13);
    /// `a4`, the fifth argument.
    pub const A4: Register = Register(14);
    /// `a5`, the sixth argument: the top of a user domain's stack, as the way into user mode
    /// is handed it.
    pub const A5: Register = Register(15);
    /// `a6`, the seventh argument: the hypervisor's status, as the way into user mode is
    /// handed it; and the function's id in a call of the firmware.
    pub const A6: Register = Register(16);
    /// `a7`, the eighth argument: the extension's id in a call of the firmware.
    pub const A7: Register = Register(17);
    /// `s2`, a register the C convention has a callee keep.
    pub const S2: Register = Register(18);
    /// `s3`, the same.
    pub const S3: Register = Register(19);
    /// `s4`, the same.
    pub const S4: Register = Register(20);
    /// `t3`, a temporary register: the first a stopped hart leaves its reason in.
    pub const T3: Register = Register(28);
    /// `t4`, the same: the second.
    pub const T4: Register = Register(29);
    /// `t5`, the same: the third.
    pub const T5: Register = Register(30);
    /// `t6`, the same: the fourth.
    pub const T6: Register = Register(31);

    /// Every general register but `zero` and the stack pointer, in the order of their
    /// numbers: those a routine that makes every register zero but a few goes through.
    pub const ALL_BUT_ZERO_AND_SP: [Register; 30] = [
        Register(1),
        Register(3),
        Register(4),
        Register(5),
        Register(6),
        Register(7),
        Register(8),
        Register(9),
        Register(10),
        Register(11),
        Register(12),
        Register(13),
        Register(14),
        Register(15),
        Register(16),
        Register(17),
        Register(18),
        Register(19),
        Register(20),
        Register(21),
        Register(22),
        Register(23),
        Register(24),
        Register(25),
        Register(26),
        Register(27),
        Register(28),
        Register(29),
        Register(30),
        Register(31),
    ];

    /// Its place among the 32, for a table of them.
    pub fn index(self) -> usize {
        usize::from(self.0)
    }

    /// Its number, as the assembler's `x` names it and a `const` operand gives it.
    pub const fn number(self) -> u64 {
        u64::from_le_bytes([self.0, 0, 0, 0, 0, 0, 0, 0])
    }

    /// Its five bits in a word, or `None` past 31.
    fn bits(self) -> Option<u32> {
        (self.0 < 32).then_some(u32::from(self.0))
    }
}

/// A register of the machine's, by its number, twelve bits: what `csrr` and `csrw` name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Csr(pub u16);

impl Csr {
    /// The status.
    pub const SSTATUS: Csr = Csr(0x100);
    /// The interrupts that are open.
    pub const SIE: Csr = Csr(0x104);
    /// What user mode may count.
    pub const SCOUNTEREN: Csr = Csr(0x106);
    /// What else user mode may turn on.
    pub const SENVCFG: Csr = Csr(0x10A);
    /// The address traps come to.
    pub const STVEC: Csr = Csr(0x105);
    /// The scratch register.
    pub const SSCRATCH: Csr = Csr(0x140);
    /// Where the hart was at a trap.
    pub const SEPC: Csr = Csr(0x141);
    /// Why the hart trapped.
    pub const SCAUSE: Csr = Csr(0x142);
    /// The interrupts that wait.
    pub const SIP: Csr = Csr(0x144);
    /// The page table's word.
    pub const SATP: Csr = Csr(0x180);
    /// The hypervisor's status.
    pub const HSTATUS: Csr = Csr(0x600);
    /// The hypervisor's register of a guest's interrupts that are open.
    pub const HIE: Csr = Csr(0x604);

    /// Its name, as the assembler writes it, for the registers the page uses; `None` for any
    /// other.
    pub const fn name(self) -> Option<&'static str> {
        match self.0 {
            0x100 => Some("sstatus"),
            0x104 => Some("sie"),
            0x105 => Some("stvec"),
            0x106 => Some("scounteren"),
            0x10A => Some("senvcfg"),
            0x140 => Some("sscratch"),
            0x141 => Some("sepc"),
            0x142 => Some("scause"),
            0x144 => Some("sip"),
            0x180 => Some("satp"),
            0x600 => Some("hstatus"),
            0x604 => Some("hie"),
            _ => None,
        }
    }
}

/// How an instruction of [`Instruction::Set`] sets its register.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    /// `lui`: the number, its low twelve bits zero, sign-extended from 32 bits.
    Upper(u64),
    /// `addi`: a register and a number, added.
    AddNumber(Register, u64),
    /// `addiw`: the same, in 32 bits, sign-extended.
    AddNumberWord(Register, u64),
    /// `xori`: a register and a number, each bit the one or the other but not both.
    XorNumber(Register, u64),
    /// `ori`: a register and a number, each bit either.
    OrNumber(Register, u64),
    /// `andi`: a register and a number, each bit both.
    AndNumber(Register, u64),
    /// `slli`: a register shifted up.
    ShiftUp(Register, u32),
    /// `srli`: a register shifted down, zeros in from the top.
    ShiftDown(Register, u32),
    /// `srai`: a register shifted down, its top bit in from the top.
    ShiftDownSigned(Register, u32),
    /// `and`: two registers, each bit both.
    And(Register, Register),
    /// `or`: two registers, each bit either.
    Or(Register, Register),
    /// `xor`: two registers, each bit the one or the other but not both.
    Xor(Register, Register),
    /// `add`: two registers, added.
    Add(Register, Register),
}

impl Set {
    /// What the register is set to, from `read`, what each register holds where known: `None`
    /// where a register it is set from is not known.
    pub fn value(self, read: impl Fn(Register) -> Option<u64>) -> Option<u64> {
        Some(match self {
            Set::Upper(number) => number,
            Set::AddNumber(from, number) => read(from)?.wrapping_add(number),
            Set::AddNumberWord(from, number) => word_signed(read(from)?.wrapping_add(number)),
            Set::XorNumber(from, number) => read(from)? ^ number,
            Set::OrNumber(from, number) => read(from)? | number,
            Set::AndNumber(from, number) => read(from)? & number,
            Set::ShiftUp(from, by) => read(from)?.wrapping_shl(by),
            Set::ShiftDown(from, by) => read(from)?.wrapping_shr(by),
            Set::ShiftDownSigned(from, by) => {
                read(from)?.cast_signed().wrapping_shr(by).cast_unsigned()
            }
            Set::And(a, b) => read(a)? & read(b)?,
            Set::Or(a, b) => read(a)? | read(b)?,
            Set::Xor(a, b) => read(a)? ^ read(b)?,
            Set::Add(a, b) => read(a)?.wrapping_add(read(b)?),
        })
    }

    /// The general registers it reads: one, or two.
    pub fn sources(self) -> [Option<Register>; 2] {
        match self {
            Set::Upper(_) => [None, None],
            Set::AddNumber(from, _)
            | Set::AddNumberWord(from, _)
            | Set::XorNumber(from, _)
            | Set::OrNumber(from, _)
            | Set::AndNumber(from, _)
            | Set::ShiftUp(from, _)
            | Set::ShiftDown(from, _)
            | Set::ShiftDownSigned(from, _) => [Some(from), None],
            Set::And(a, b) | Set::Or(a, b) | Set::Xor(a, b) | Set::Add(a, b) => [Some(a), Some(b)],
        }
    }
}

/// How an instruction of [`Instruction::Csr`] uses the register of the machine's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CsrOp {
    /// `csrrw`, `csrrwi`: writes it whole.
    Write,
    /// `csrrs`, `csrrsi`: sets the bits given; with none given, only reads it.
    Set,
    /// `csrrc`, `csrrci`: clears the bits given; with none given, only reads it.
    Clear,
}

/// What an instruction of [`Instruction::Csr`] writes with: a general register, or a number
/// of five bits in the instruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The general register.
    Register(Register),
    /// The number.
    Number(u64),
}

/// One instruction, by what it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Instruction {
    /// An instruction of two bytes, by its half-word.
    Short(u16),
    /// Sets `rd` from numbers in it and from general registers.
    Set {
        /// The register set.
        rd: Register,
        /// How.
        how: Set,
    },
    /// `auipc`: sets `rd` to where it runs and a number, whose low twelve bits are zero.
    Auipc {
        /// The register set.
        rd: Register,
        /// The number added to where it runs.
        offset: u64,
    },
    /// Reads, and may write, the register of the machine's numbered `csr`.
    Csr {
        /// The general register the old value is read into; `zero` keeps none.
        rd: Register,
        /// The register of the machine's, by its number.
        csr: Csr,
        /// What is done to it.
        op: CsrOp,
        /// What it is written with.
        source: Source,
    },
    /// `bne`: goes `offset` bytes from here if the two registers differ.
    Bne {
        /// The first register compared.
        rs1: Register,
        /// The second.
        rs2: Register,
        /// How far from this instruction it goes if they differ.
        offset: i64,
    },
    /// Any other branch, by its word.
    Branch(u32),
    /// `jal`: goes `offset` bytes from here, keeping where it came back to in `rd`; with
    /// `rd` zero, a plain jump, and otherwise a call.
    Jal {
        /// Where the address after it is kept.
        rd: Register,
        /// How far from this instruction it goes.
        offset: i64,
    },
    /// `jalr`: goes to the address in `rs1` and a number, keeping where it came back to in
    /// `rd`: a call through a register, or a return.
    Jalr {
        /// Where the address after it is kept.
        rd: Register,
        /// The register that holds where it goes, less the number.
        rs1: Register,
        /// The number.
        offset: i64,
    },
    /// `fence`, with which loads and stores before it are ordered before which after it,
    /// each four bits: input, output, read, write.
    Fence {
        /// What before it.
        pred: u8,
        /// What after it.
        succ: u8,
    },
    /// `sfence.vma`: forgets remembered translations, of the address in `rs1` and the
    /// address space in `rs2`, or of all where each is `zero`.
    SfenceVma {
        /// The address.
        rs1: Register,
        /// The address space.
        rs2: Register,
    },
    /// `wfi`: waits for an interrupt.
    Wfi,
    /// `ecall`: calls the firmware, from the supervisor.
    Ecall,
    /// A load from memory.
    Load(u32),
    /// A store to memory.
    Store(u32),
    /// An atomic: a load and a store.
    Atomic(u32),
    /// Any other instruction, by its word.
    Other(u32),
}

/// The major opcodes, the seven low bits of an instruction of four bytes.
const LOAD: u32 = 0x03;
/// Loads of floating point.
const LOAD_FP: u32 = 0x07;
/// `fence` and `fence.i`.
const MISC_MEM: u32 = 0x0F;
/// Arithmetic with a number in the instruction.
const OP_IMM: u32 = 0x13;
/// `auipc`.
const AUIPC: u32 = 0x17;
/// The same, in 32 bits.
const OP_IMM_32: u32 = 0x1B;
/// Stores.
const STORE: u32 = 0x23;
/// Stores of floating point.
const STORE_FP: u32 = 0x27;
/// Atomics.
const AMO: u32 = 0x2F;
/// Arithmetic of two registers.
const OP: u32 = 0x33;
/// `lui`.
const LUI: u32 = 0x37;
/// Branches.
const BRANCH: u32 = 0x63;
/// `jalr`.
const JALR: u32 = 0x67;
/// `jal`.
const JAL: u32 = 0x6F;
/// `ecall`, `wfi`, `sfence.vma`, the reads and writes of the machine's registers.
const SYSTEM: u32 = 0x73;

/// `wfi`, whole.
const WFI: u32 = 0x1050_0073;

/// `ecall`, whole.
const ECALL: u32 = 0x0000_0073;

/// `sfence.vma`'s seven high bits.
const SFENCE_VMA: u32 = 0x09;

/// The six high bits of `srai`, which tell it from `srli`.
const SIGNED_SHIFT: u32 = 0b01_0000;

impl Instruction {
    /// The instruction whose first bytes are `bytes`, as the machine fetches them: two
    /// bytes, if the first half-word's two low bits are not both set, and otherwise four.
    /// A word that is not written back as itself by the instruction it reads as is
    /// [`Instruction::Other`].
    pub fn of(bytes: [u8; 4]) -> Instruction {
        let [b0, b1, ..] = bytes;
        if b0 & 0b11 != 0b11 {
            return Instruction::Short(u16::from_le_bytes([b0, b1]));
        }
        let word = u32::from_le_bytes(bytes);
        let read = read(word);
        match read.word() {
            Some(again) if again == word => read,
            _ => Instruction::Other(word),
        }
    }

    /// The word this instruction is, field by field as the specifications lay it, or `None`
    /// for one of two bytes, or one a field of which does not fit its bits.
    pub fn word(self) -> Option<u32> {
        match self {
            Instruction::Short(_) => None,
            Instruction::Set { rd, how } => set_word(rd, how),
            Instruction::Auipc { rd, offset } => upper_word(AUIPC, rd, offset),
            Instruction::Csr {
                rd,
                csr,
                op,
                source,
            } => csr_word(rd, csr, op, source),
            Instruction::Bne { rs1, rs2, offset } => bne_word(rs1, rs2, offset),
            Instruction::Jal { rd, offset } => jal_word(rd, offset),
            Instruction::Jalr { rd, rs1, offset } => {
                i_word(JALR, rd, 0, rs1, offset.cast_unsigned())
            }
            Instruction::Fence { pred, succ } => {
                let (pred, succ) = (u32::from(pred), u32::from(succ));
                (pred < 16 && succ < 16)
                    .then_some(pred.wrapping_shl(24) | succ.wrapping_shl(20) | MISC_MEM)
            }
            Instruction::SfenceVma { rs1, rs2 } => {
                r_word(SYSTEM, Register::ZERO, 0, rs1, rs2, SFENCE_VMA)
            }
            Instruction::Wfi => Some(WFI),
            Instruction::Ecall => Some(ECALL),
            Instruction::Branch(word)
            | Instruction::Load(word)
            | Instruction::Store(word)
            | Instruction::Atomic(word)
            | Instruction::Other(word) => Some(word),
        }
    }

    /// This instruction as it lies at `at`, in bytes from the start of the image, to say:
    /// as the assembler writes it, with where a branch or a jump goes from there.
    pub fn at(self, at: usize) -> Said {
        Said {
            instruction: self,
            at,
        }
    }
}

/// The instruction `word` reads as, by its fields, before it is written back.
fn read(word: u32) -> Instruction {
    let rd = Register(field(word, 7, 5));
    let rs1 = Register(field(word, 15, 5));
    let rs2 = Register(field(word, 20, 5));
    let funct3 = word.wrapping_shr(12) & 0b111;
    let funct7 = word.wrapping_shr(25);
    let number = signed(word.wrapping_shr(20), 12);
    let shift = word.wrapping_shr(20) & 0b11_1111;
    let set = |how| Instruction::Set { rd, how };
    match word & 0x7F {
        LOAD | LOAD_FP => Instruction::Load(word),
        STORE | STORE_FP => Instruction::Store(word),
        AMO => Instruction::Atomic(word),
        LUI => set(Set::Upper(signed(word & 0xFFFF_F000, 32))),
        AUIPC => Instruction::Auipc {
            rd,
            offset: signed(word & 0xFFFF_F000, 32),
        },
        OP_IMM => match (funct3, word.wrapping_shr(26)) {
            (0b000, _) => set(Set::AddNumber(rs1, number)),
            (0b100, _) => set(Set::XorNumber(rs1, number)),
            (0b110, _) => set(Set::OrNumber(rs1, number)),
            (0b111, _) => set(Set::AndNumber(rs1, number)),
            (0b001, 0) => set(Set::ShiftUp(rs1, shift)),
            (0b101, 0) => set(Set::ShiftDown(rs1, shift)),
            (0b101, SIGNED_SHIFT) => set(Set::ShiftDownSigned(rs1, shift)),
            _ => Instruction::Other(word),
        },
        OP_IMM_32 if funct3 == 0 => set(Set::AddNumberWord(rs1, number)),
        OP => match (funct3, funct7) {
            (0b111, 0) => set(Set::And(rs1, rs2)),
            (0b110, 0) => set(Set::Or(rs1, rs2)),
            (0b100, 0) => set(Set::Xor(rs1, rs2)),
            (0b000, 0) => set(Set::Add(rs1, rs2)),
            _ => Instruction::Other(word),
        },
        BRANCH if funct3 == 0b001 => Instruction::Bne {
            rs1,
            rs2,
            offset: branch_offset(word).cast_signed(),
        },
        BRANCH => Instruction::Branch(word),
        JAL => Instruction::Jal {
            rd,
            offset: jump_offset(word).cast_signed(),
        },
        JALR if funct3 == 0 => Instruction::Jalr {
            rd,
            rs1,
            offset: number.cast_signed(),
        },
        MISC_MEM if funct3 == 0 && rd == Register::ZERO && rs1 == Register::ZERO => {
            // The fence's mode, its four high bits, is that of an ordinary fence.
            if word.wrapping_shr(28) == 0 {
                Instruction::Fence {
                    pred: field(word, 24, 4),
                    succ: field(word, 20, 4),
                }
            } else {
                Instruction::Other(word)
            }
        }
        SYSTEM => system(word, rd, rs1, rs2, funct3, funct7),
        _ => Instruction::Other(word),
    }
}

/// An instruction of the opcode `SYSTEM`: a read or write of a register of the machine's,
/// `sfence.vma`, `wfi`, or another.
fn system(
    word: u32,
    rd: Register,
    rs1: Register,
    rs2: Register,
    funct3: u32,
    funct7: u32,
) -> Instruction {
    let csr = Csr(u16::try_from(word.wrapping_shr(20)).unwrap_or(u16::MAX));
    let op = match funct3 & 0b11 {
        0b01 => Some(CsrOp::Write),
        0b10 => Some(CsrOp::Set),
        0b11 => Some(CsrOp::Clear),
        _ => None,
    };
    let source = if funct3 & 0b100 == 0 {
        Source::Register(rs1)
    } else {
        Source::Number(u64::from(rs1.0))
    };
    match (op, funct3) {
        (Some(op), _) => Instruction::Csr {
            rd,
            csr,
            op,
            source,
        },
        (None, 0) if word == WFI => Instruction::Wfi,
        (None, 0) if word == ECALL => Instruction::Ecall,
        (None, 0) if funct7 == SFENCE_VMA && rd == Register::ZERO => {
            Instruction::SfenceVma { rs1, rs2 }
        }
        (None, _) => Instruction::Other(word),
    }
}

/// The word of an instruction that sets `rd` as `how` says.
fn set_word(rd: Register, how: Set) -> Option<u32> {
    let shift = |funct3: u32, high: u32, from: Register, by: u32| {
        (by < 64).then_some(())?;
        i_word(
            OP_IMM,
            rd,
            funct3,
            from,
            u64::from(high.wrapping_shl(6) | by),
        )
    };
    match how {
        Set::Upper(number) => upper_word(LUI, rd, number),
        Set::AddNumber(from, number) => i_word(OP_IMM, rd, 0b000, from, small(number)?),
        Set::AddNumberWord(from, number) => i_word(OP_IMM_32, rd, 0b000, from, small(number)?),
        Set::XorNumber(from, number) => i_word(OP_IMM, rd, 0b100, from, small(number)?),
        Set::OrNumber(from, number) => i_word(OP_IMM, rd, 0b110, from, small(number)?),
        Set::AndNumber(from, number) => i_word(OP_IMM, rd, 0b111, from, small(number)?),
        Set::ShiftUp(from, by) => shift(0b001, 0, from, by),
        Set::ShiftDown(from, by) => shift(0b101, 0, from, by),
        Set::ShiftDownSigned(from, by) => shift(0b101, SIGNED_SHIFT, from, by),
        Set::And(a, b) => r_word(OP, rd, 0b111, a, b, 0),
        Set::Or(a, b) => r_word(OP, rd, 0b110, a, b, 0),
        Set::Xor(a, b) => r_word(OP, rd, 0b100, a, b, 0),
        Set::Add(a, b) => r_word(OP, rd, 0b000, a, b, 0),
    }
}

/// The word of a read or write of a register of the machine's.
fn csr_word(rd: Register, csr: Csr, op: CsrOp, source: Source) -> Option<u32> {
    let low = match op {
        CsrOp::Write => 0b01_u32,
        CsrOp::Set => 0b10,
        CsrOp::Clear => 0b11,
    };
    let (funct3, from) = match source {
        Source::Register(register) => (low, register.bits()?),
        Source::Number(number) => (low | 0b100, u32::try_from(number).ok().filter(|n| *n < 32)?),
    };
    let csr = u32::from(csr.0);
    (csr <= 0xFFF).then_some(
        csr.wrapping_shl(20)
            | from.wrapping_shl(15)
            | funct3.wrapping_shl(12)
            | rd.bits()?.wrapping_shl(7)
            | SYSTEM,
    )
}

/// The word of `bne rs1, rs2` to `offset` bytes away: an even distance of 13 bits, signed,
/// its bits scattered as the B form lays them.
fn bne_word(rs1: Register, rs2: Register, offset: i64) -> Option<u32> {
    let bits = reach(offset, 13)?;
    let bit = |at: u32| bits.wrapping_shr(at) & 1;
    let span = |at: u32, len: u32| bits.wrapping_shr(at) & 1_u32.wrapping_shl(len).wrapping_sub(1);
    Some(
        bit(12).wrapping_shl(31)
            | span(5, 6).wrapping_shl(25)
            | rs2.bits()?.wrapping_shl(20)
            | rs1.bits()?.wrapping_shl(15)
            | 0b001_u32.wrapping_shl(12)
            | span(1, 4).wrapping_shl(8)
            | bit(11).wrapping_shl(7)
            | BRANCH,
    )
}

/// The word of `jal rd` to `offset` bytes away: an even distance of 21 bits, signed, its
/// bits scattered as the J form lays them.
fn jal_word(rd: Register, offset: i64) -> Option<u32> {
    let bits = reach(offset, 21)?;
    let bit = |at: u32| bits.wrapping_shr(at) & 1;
    let span = |at: u32, len: u32| bits.wrapping_shr(at) & 1_u32.wrapping_shl(len).wrapping_sub(1);
    Some(
        bit(20).wrapping_shl(31)
            | span(1, 10).wrapping_shl(21)
            | bit(11).wrapping_shl(20)
            | span(12, 8).wrapping_shl(12)
            | rd.bits()?.wrapping_shl(7)
            | JAL,
    )
}

/// The low `bits` bits of an even `offset` that fits them signed, or `None`.
fn reach(offset: i64, bits: u32) -> Option<u32> {
    let half = 1_i64.wrapping_shl(bits.saturating_sub(1));
    let fits = offset.rem_euclid(2) == 0 && offset >= half.wrapping_neg() && offset < half;
    let mask = 1_i64.wrapping_shl(bits).wrapping_sub(1);
    fits.then(|| u32::try_from(offset & mask).ok())?
}

/// A number of the machine's as the twelve bits of an instruction hold it, signed, or `None`
/// if it does not fit them.
fn small(number: u64) -> Option<u64> {
    let fits = signed(u32::try_from(number & 0xFFF).ok()?, 12) == number;
    fits.then_some(number & 0xFFF)
}

/// The word of the I form: a number of twelve bits, `rs1`, three bits, `rd`, the opcode.
fn i_word(opcode: u32, rd: Register, funct3: u32, rs1: Register, number: u64) -> Option<u32> {
    let number = u32::try_from(number & 0xFFF).ok()?;
    Some(
        number.wrapping_shl(20)
            | rs1.bits()?.wrapping_shl(15)
            | funct3.wrapping_shl(12)
            | rd.bits()?.wrapping_shl(7)
            | opcode,
    )
}

/// The word of the R form: seven bits, `rs2`, `rs1`, three bits, `rd`, the opcode.
fn r_word(
    opcode: u32,
    rd: Register,
    funct3: u32,
    rs1: Register,
    rs2: Register,
    funct7: u32,
) -> Option<u32> {
    Some(
        funct7.wrapping_shl(25)
            | rs2.bits()?.wrapping_shl(20)
            | rs1.bits()?.wrapping_shl(15)
            | funct3.wrapping_shl(12)
            | rd.bits()?.wrapping_shl(7)
            | opcode,
    )
}

/// The word of the U form: a number whose low twelve bits are zero, sign-extended from 32
/// bits, `rd`, the opcode; `None` for a number that is not one.
fn upper_word(opcode: u32, rd: Register, number: u64) -> Option<u32> {
    let high = u32::try_from(number & 0xFFFF_F000).ok()?;
    (signed(high, 32) == number).then_some(high | rd.bits()?.wrapping_shl(7) | opcode)
}

/// The `len` bits of `word` from bit `at` up, as a small number.
fn field(word: u32, at: u32, len: u32) -> u8 {
    let mask = 1_u32.wrapping_shl(len).wrapping_sub(1);
    u8::try_from(word.wrapping_shr(at) & mask).unwrap_or(u8::MAX)
}

/// The low `bits` bits of `value`, read as a signed number and widened to 64 bits, as the
/// machine sign-extends a number in an instruction.
fn signed(value: u32, bits: u32) -> u64 {
    let unused = 32_u32.saturating_sub(bits);
    let raw = value
        .wrapping_shl(unused)
        .cast_signed()
        .wrapping_shr(unused);
    i64::from(raw).cast_unsigned()
}

/// The low 32 bits of `value`, sign-extended to 64, as a word instruction leaves them.
fn word_signed(value: u64) -> u64 {
    let [b0, b1, b2, b3, ..] = value.to_le_bytes();
    i64::from(i32::from_le_bytes([b0, b1, b2, b3])).cast_unsigned()
}

/// A branch's offset, from its scattered bits, sign-extended.
fn branch_offset(word: u32) -> u64 {
    let bit = |at: u32| word.wrapping_shr(at) & 1;
    let bits = |at: u32, len: u32| word.wrapping_shr(at) & 1_u32.wrapping_shl(len).wrapping_sub(1);
    let offset = bit(31).wrapping_shl(12)
        | bit(7).wrapping_shl(11)
        | bits(25, 6).wrapping_shl(5)
        | bits(8, 4).wrapping_shl(1);
    signed(offset, 13)
}

/// A jump's offset, from its scattered bits, sign-extended.
fn jump_offset(word: u32) -> u64 {
    let bit = |at: u32| word.wrapping_shr(at) & 1;
    let bits = |at: u32, len: u32| word.wrapping_shr(at) & 1_u32.wrapping_shl(len).wrapping_sub(1);
    let offset = bit(31).wrapping_shl(20)
        | bits(12, 8).wrapping_shl(12)
        | bit(20).wrapping_shl(11)
        | bits(21, 10).wrapping_shl(1);
    signed(offset, 21)
}

/// An instruction as it lies at a place in the image, to say: what [`Instruction::at`]
/// gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Said {
    /// The instruction.
    instruction: Instruction,
    /// Where it lies, in bytes from the start of the image.
    at: usize,
}

/// The names the assembler gives the general registers, by number.
const NAMES: [&str; 32] = [
    "zero", "ra", "sp", "gp", "tp", "t0", "t1", "t2", "s0", "s1", "a0", "a1", "a2", "a3", "a4",
    "a5", "a6", "a7", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9", "s10", "s11", "t3", "t4",
    "t5", "t6",
];

impl fmt::Display for Register {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match NAMES.get(self.index()) {
            Some(name) => write!(out, "{name}"),
            None => write!(out, "x{}", self.0),
        }
    }
}

impl fmt::Display for Csr {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.name() {
            Some(name) => write!(out, "{name}"),
            None => write!(out, "{:#x}", self.0),
        }
    }
}

/// A fence's set of four bits, as the assembler writes it: of `iorw`, those set.
struct Ordered(u8);

impl fmt::Display for Ordered {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (bit, letter) in [(8, 'i'), (4, 'o'), (2, 'r'), (1, 'w')] {
            if self.0 & bit != 0 {
                write!(out, "{letter}")?;
            }
        }
        Ok(())
    }
}

impl fmt::Display for Said {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let as_signed = |number: u64| number.cast_signed();
        let to = |offset: i64| {
            i64::try_from(self.at)
                .ok()
                .and_then(|at| at.checked_add(offset))
                .filter(|to| *to >= 0)
        };
        let set = |out: &mut fmt::Formatter<'_>, name: &str, rd, from, number: u64| {
            write!(out, "{name} {rd}, {from}, {}", as_signed(number))
        };
        match self.instruction {
            Instruction::Short(half) => write!(out, "an instruction of two bytes, {half:#06x}"),
            Instruction::Set { rd, how } => match how {
                Set::Upper(number) => {
                    write!(
                        out,
                        "lui {rd}, {:#x}",
                        (number & 0xFFFF_F000).wrapping_shr(12)
                    )
                }
                Set::AddNumber(from, number) => set(out, "addi", rd, from, number),
                Set::AddNumberWord(from, number) => set(out, "addiw", rd, from, number),
                Set::XorNumber(from, number) => set(out, "xori", rd, from, number),
                Set::OrNumber(from, number) => set(out, "ori", rd, from, number),
                Set::AndNumber(from, number) => set(out, "andi", rd, from, number),
                Set::ShiftUp(from, by) => write!(out, "slli {rd}, {from}, {by}"),
                Set::ShiftDown(from, by) => write!(out, "srli {rd}, {from}, {by}"),
                Set::ShiftDownSigned(from, by) => write!(out, "srai {rd}, {from}, {by}"),
                Set::And(a, b) => write!(out, "and {rd}, {a}, {b}"),
                Set::Or(a, b) => write!(out, "or {rd}, {a}, {b}"),
                Set::Xor(a, b) => write!(out, "xor {rd}, {a}, {b}"),
                Set::Add(a, b) => write!(out, "add {rd}, {a}, {b}"),
            },
            Instruction::Auipc { rd, offset } => {
                write!(
                    out,
                    "auipc {rd}, {:#x}",
                    (offset & 0xFFFF_F000).wrapping_shr(12)
                )
            }
            Instruction::Csr {
                rd,
                csr,
                op,
                source,
            } => {
                let name = match op {
                    CsrOp::Write => "csrrw",
                    CsrOp::Set => "csrrs",
                    CsrOp::Clear => "csrrc",
                };
                match source {
                    Source::Register(from) => write!(out, "{name} {rd}, {csr}, {from}"),
                    Source::Number(number) => write!(out, "{name}i {rd}, {csr}, {number}"),
                }
            }
            Instruction::Bne { rs1, rs2, offset } => match to(offset) {
                Some(to) => write!(out, "bne {rs1}, {rs2}, to {to:#x}"),
                None => write!(out, "bne {rs1}, {rs2}, to before the image"),
            },
            Instruction::Jal { rd, offset } => match to(offset) {
                Some(to) => write!(out, "jal {rd}, to {to:#x}"),
                None => write!(out, "jal {rd}, to before the image"),
            },
            Instruction::Jalr { rd, rs1, offset } => write!(out, "jalr {rd}, {offset}({rs1})"),
            Instruction::Fence { pred, succ } => {
                write!(out, "fence {}, {}", Ordered(pred), Ordered(succ))
            }
            Instruction::SfenceVma { rs1, rs2 } => write!(out, "sfence.vma {rs1}, {rs2}"),
            Instruction::Wfi => write!(out, "wfi"),
            Instruction::Ecall => write!(out, "ecall"),
            Instruction::Load(word) => write!(out, "a load, {word:#010x}"),
            Instruction::Store(word) => write!(out, "a store, {word:#010x}"),
            Instruction::Atomic(word) => write!(out, "an atomic, {word:#010x}"),
            Instruction::Branch(word) => write!(out, "a branch, {word:#010x}"),
            Instruction::Other(word) => {
                write!(out, "{word:#010x}, no instruction the page has")
            }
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
