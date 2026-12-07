//! The tests of reading one instruction: each word below is one the assembler wrote into a
//! hart's kernel's routine, as brief 49's reader decoded it, or written out from the RISC-V
//! unprivileged and privileged specifications; what each does is written out here, not
//! taken from the code under test.

extern crate alloc;

use super::*;
use alloc::string::ToString;

/// The instruction of the word `word`, as it lies in memory.
fn of(word: u32) -> Instruction {
    Instruction::of(word.to_le_bytes())
}

/// A register set from numbers alone, as `rd` is set by `how`.
fn set(rd: Register, how: Set) -> Instruction {
    Instruction::Set { rd, how }
}

/// A number in an instruction, as the machine sign-extends it.
fn n(number: i64) -> u64 {
    number.cast_unsigned()
}

#[test]
fn the_numbers_the_routine_builds_its_values_from_are_read_as_the_machine_reads_them() {
    let (t0, zero) = (Register::T0, Register::ZERO);
    assert_eq!(of(0x4010_0293), set(t0, Set::AddNumber(zero, 1025)));
    assert_eq!(of(0x0152_9293), set(t0, Set::ShiftUp(t0, 21)));
    assert_eq!(of(0x0C02_8293), set(t0, Set::AddNumber(t0, 192)));
    assert_eq!(of(0xFFEF_F2B7), set(t0, Set::Upper(0xFFFF_FFFF_FFEF_F000)));
    assert_eq!(of(0xF872_8293), set(t0, Set::AddNumber(t0, n(-121))));
    assert_eq!(of(0x0012_D293), set(t0, Set::ShiftDown(t0, 1)));
    assert_eq!(of(0xFFF2_C293), set(t0, Set::XorNumber(t0, u64::MAX)));
    assert_eq!(
        of(0x0062_F2B3),
        set(t0, Set::And(Register::T0, Register::T1))
    );
    assert_eq!(of(0x0012_829B), set(t0, Set::AddNumberWord(t0, 1)));
    assert_eq!(of(0x0008_0137), set(Register::SP, Set::Upper(0x80 << 12)));
    // `srai t0, t0, 1`, `ori t0, t0, 1`, `andi t0, t0, 1`, `xor`, `or`, `add`.
    assert_eq!(of(0x4012_D293), set(t0, Set::ShiftDownSigned(t0, 1)));
    assert_eq!(of(0x0012_E293), set(t0, Set::OrNumber(t0, 1)));
    assert_eq!(of(0x0012_F293), set(t0, Set::AndNumber(t0, 1)));
    let t1 = Register::T1;
    assert_eq!(of(0x0062_C2B3), set(t0, Set::Xor(t0, t1)));
    assert_eq!(of(0x0062_E2B3), set(t0, Set::Or(t0, t1)));
    assert_eq!(of(0x0062_82B3), set(t0, Set::Add(t0, t1)));
}

#[test]
fn a_number_built_in_several_instructions_is_worked_out_whole_as_the_machine_does() {
    // H1's table's word, as the assembler builds it: `lui`, `addi`, `srli`, `xori`.
    let mut t0 = 0;
    for word in [0xFFEF_F2B7, 0xF872_8293, 0x0012_D293, 0xFFF2_C293] {
        let how = match of(word) {
            Instruction::Set { how, .. } => Some(how),
            _ => None,
        };
        t0 = how.unwrap().value(|_| Some(t0)).unwrap();
    }
    assert_eq!(t0, 0x8000_0000_0008_083C);
    // `addiw` keeps 32 bits and sign-extends them.
    assert_eq!(
        Set::AddNumberWord(Register::T0, 1).value(|_| Some(0x7FFF_FFFF)),
        Some(0xFFFF_FFFF_8000_0000)
    );
    assert_eq!(
        Set::ShiftDownSigned(Register::T0, 4).value(|_| Some(1 << 63)),
        Some(0xF800_0000_0000_0000)
    );
    // A register not known gives no number.
    assert_eq!(Set::AddNumber(Register::A0, 1).value(|_| None), None);
    assert_eq!(Set::Upper(0x1000).value(|_| None), Some(0x1000));
}

#[test]
fn the_reads_and_writes_of_the_machine_s_registers_are_read_by_register_and_what_is_done() {
    let csr = |rd, number, op, source| Instruction::Csr {
        rd,
        csr: Csr(number),
        op,
        source,
    };
    let (zero, t0) = (Register::ZERO, Register::T0);
    // `csrw stvec, t0`, `csrw sie, zero`, `csrw hie, zero`, `csrw satp, t0`.
    assert_eq!(
        of(0x1052_9073),
        csr(zero, 0x105, CsrOp::Write, Source::Register(t0))
    );
    assert_eq!(
        of(0x1040_1073),
        csr(zero, 0x104, CsrOp::Write, Source::Register(zero))
    );
    assert_eq!(
        of(0x6040_1073),
        csr(zero, 0x604, CsrOp::Write, Source::Register(zero))
    );
    assert_eq!(
        of(0x1802_9073),
        csr(zero, 0x180, CsrOp::Write, Source::Register(t0))
    );
    // `csrci sstatus, 2`, the stop's first.
    assert_eq!(
        of(0x1001_7073),
        csr(zero, 0x100, CsrOp::Clear, Source::Number(2))
    );
    // `csrr t0, scause`, `csrr t0, satp`: reads alone.
    assert_eq!(
        of(0x1420_22F3),
        csr(t0, 0x142, CsrOp::Set, Source::Register(zero))
    );
    assert_eq!(
        of(0x1800_22F3),
        csr(t0, 0x180, CsrOp::Set, Source::Register(zero))
    );
    // `csrs sstatus, t0` and `csrwi sie, 5`.
    assert_eq!(
        of(0x1002_A073),
        csr(zero, 0x100, CsrOp::Set, Source::Register(t0))
    );
    assert_eq!(
        of(0x1042_D073),
        csr(zero, 0x104, CsrOp::Write, Source::Number(5))
    );
}

/// The registers' numbers, written out from the RISC-V privileged specification.
#[test]
fn the_machine_s_registers_the_routine_uses_have_their_numbers_and_names() {
    for (csr, number, name) in [
        (Csr::SSTATUS, 0x100, "sstatus"),
        (Csr::SIE, 0x104, "sie"),
        (Csr::STVEC, 0x105, "stvec"),
        (Csr::SSCRATCH, 0x140, "sscratch"),
        (Csr::SEPC, 0x141, "sepc"),
        (Csr::SCAUSE, 0x142, "scause"),
        (Csr::SIP, 0x144, "sip"),
        (Csr::SATP, 0x180, "satp"),
        (Csr::HIE, 0x604, "hie"),
    ] {
        assert_eq!(csr, Csr(number));
        assert_eq!(csr.name(), Some(name));
    }
    assert_eq!(Csr(0x143).name(), None);
}

#[test]
fn comparisons_and_jumps_are_read_with_where_they_go() {
    assert_eq!(
        of(0x0655_1663),
        Instruction::Bne {
            rs1: Register::A0,
            rs2: Register::T0,
            offset: 0x6C
        }
    );
    assert_eq!(
        of(0x0862_9A63),
        Instruction::Bne {
            rs1: Register::T0,
            rs2: Register::T1,
            offset: 0x94
        }
    );
    assert_eq!(
        of(0xFE62_9EE3),
        Instruction::Bne {
            rs1: Register::T0,
            rs2: Register::T1,
            offset: -4
        }
    );
    // `beq a0, t0, 8`: a branch, but no `bne`.
    assert_eq!(of(0x0055_0463), Instruction::Branch(0x0055_0463));
    let jal = |rd, offset| Instruction::Jal { rd, offset };
    assert_eq!(of(0x0380_006F), jal(Register::ZERO, 0x38));
    assert_eq!(of(0xFFDF_F06F), jal(Register::ZERO, -4));
    assert_eq!(of(0x2740_006F), jal(Register::ZERO, 0x274));
    // `jal ra, 8`, a call; `jalr ra, 0(t0)`, a call through a register.
    assert_eq!(of(0x0080_00EF), jal(Register(1), 8));
    assert_eq!(
        of(0x0002_80E7),
        Instruction::Jalr {
            rd: Register::RA,
            rs1: Register::T0,
            offset: 0
        }
    );
}

#[test]
fn order_the_forgetting_of_translations_and_the_wait_are_read_by_name() {
    assert_eq!(of(0x0330_000F), Instruction::Fence { pred: 3, succ: 3 });
    assert_eq!(of(0x0FF0_000F), Instruction::Fence { pred: 15, succ: 15 });
    assert_eq!(
        of(0x1200_0073),
        Instruction::SfenceVma {
            rs1: Register::ZERO,
            rs2: Register::ZERO
        }
    );
    assert_eq!(
        of(0x1202_8073),
        Instruction::SfenceVma {
            rs1: Register::T0,
            rs2: Register::ZERO
        }
    );
    assert_eq!(of(0x1050_0073), Instruction::Wfi);
    // `fence.i`, `sret`: none of the routine's.
    for word in [0x0000_100F, 0x1020_0073] {
        assert_eq!(of(word), Instruction::Other(word), "{word:#x}");
    }
}

/// The call of the firmware, which the first code page's three routines make
/// (`records/briefs/63`), is read by name, and written back as its word; the same word with
/// a register field set is no instruction of the page's.
#[test]
fn ecall_the_call_of_the_firmware_is_read_by_name() {
    assert_eq!(of(0x0000_0073), Instruction::Ecall);
    assert_eq!(Instruction::Ecall.word(), Some(0x0000_0073));
    assert_eq!(Instruction::Ecall.at(0x7A0).to_string(), "ecall");
    // `rd` of ecall set to `ra`; `ebreak`.
    for word in [0x0000_00F3, 0x0010_0073] {
        assert_eq!(of(word), Instruction::Other(word), "{word:#x}");
    }
}

/// What `ori`, `add` and `and` work out, from numbers chosen so that each differs from
/// what `addi`, `or` and `or` would give: 3 and 5 make 7 by `ori`, 8 by `add` and 1 by
/// `and` (`records/briefs/57-handback.md`, I19, I20, I22).
#[test]
fn ori_add_and_and_are_worked_out_as_the_machine_does() {
    let (t0, t1) = (Register::T0, Register::T1);
    let held = |register: Register| match register {
        Register::T0 => Some(3),
        Register::T1 => Some(5),
        _ => None,
    };
    assert_eq!(Set::OrNumber(t0, 5).value(held), Some(7));
    assert_eq!(Set::Add(t0, t1).value(held), Some(8));
    assert_eq!(Set::And(t0, t1).value(held), Some(1));
    assert_eq!(Set::Or(t0, t1).value(held), Some(7));
    assert_eq!(Set::Xor(t0, t1).value(held), Some(6));
}

/// Each of the two registers `and`, `or`, `xor` and `add` read is a source: so a number
/// step that reads a second register is not a number built from itself alone
/// (`records/briefs/57-handback.md`, I05).
#[test]
fn both_registers_of_and_or_xor_and_add_are_sources() {
    let (t0, a0) = (Register::T0, Register::A0);
    for how in [
        Set::And(t0, a0),
        Set::Or(t0, a0),
        Set::Xor(t0, a0),
        Set::Add(t0, a0),
    ] {
        assert_eq!(how.sources(), [Some(t0), Some(a0)], "{how:?}");
    }
    assert_eq!(Set::AddNumber(t0, 1).sources(), [Some(t0), None]);
    assert_eq!(Set::Upper(0x1000).sources(), [None, None]);
}

#[test]
fn loads_stores_and_atomics_are_read_by_what_they_would_touch() {
    // `ld t0, 0(t0)`, `lw t0, 0(sp)`, `fld f0, 0(sp)`.
    for word in [0x0002_B283, 0x0001_2283, 0x0001_3007] {
        assert_eq!(of(word), Instruction::Load(word), "{word:#x}");
    }
    // `sd t0, 0(t0)`, `sw t0, 0(sp)`.
    for word in [0x0052_B023, 0x0051_2023] {
        assert_eq!(of(word), Instruction::Store(word), "{word:#x}");
    }
    // `amoswap.d t0, t0, (t0)`.
    assert_eq!(of(0x0852_B2AF), Instruction::Atomic(0x0852_B2AF));
}

// The six breaks of the reading of an instruction that nothing caught (brief 53's I01 to
// I06): each word below differs from one the routine has in one field, and is another
// instruction, written out from the RISC-V specifications.

#[test]
fn sfence_vma_that_writes_a_register_is_another_instruction() {
    // `sfence.vma zero, zero` with `rd` t0: the field the specification has zero.
    assert_eq!(of(0x1200_02F3), Instruction::Other(0x1200_02F3));
}

#[test]
fn fence_with_a_source_register_is_another_instruction() {
    // `fence rw, rw` with `rs1` t0.
    assert_eq!(of(0x0332_800F), Instruction::Other(0x0332_800F));
}

#[test]
fn fence_tso_is_another_instruction_than_fence() {
    // `fence.tso`: `fence rw, rw` with its mode, the four high bits, 0b1000.
    assert_eq!(of(0x8330_000F), Instruction::Other(0x8330_000F));
}

#[test]
fn a_shift_with_its_high_bits_set_is_another_instruction() {
    // `slli t0, t0, 21` with bit 30 set: no shift up has it.
    assert_eq!(of(0x4152_9293), Instruction::Other(0x4152_9293));
}

#[test]
fn sub_and_mul_are_other_instructions_than_add() {
    // `sub t0, t0, t1` and `mul t0, t0, t1`: `add`'s fields but the seven high bits.
    assert_eq!(of(0x4062_82B3), Instruction::Other(0x4062_82B3));
    assert_eq!(of(0x0262_82B3), Instruction::Other(0x0262_82B3));
}

#[test]
fn bge_is_another_branch_than_bne() {
    // `bge a0, t0, 8`: a branch, `bne`'s fields but its three bits 0b101.
    assert_eq!(of(0x0055_5463), Instruction::Branch(0x0055_5463));
}

// The trap entry's instructions that work a number out from where they run, and its call.

#[test]
fn auipc_and_jalr_are_read_by_their_fields() {
    // `auipc a5, 0`, `auipc ra, 1`, `jalr ra, 1404(ra)`: the entry's `la` and `call`.
    assert_eq!(
        of(0x0000_0797),
        Instruction::Auipc {
            rd: Register::A5,
            offset: 0
        }
    );
    assert_eq!(
        of(0x0000_1097),
        Instruction::Auipc {
            rd: Register::RA,
            offset: 0x1000
        }
    );
    assert_eq!(
        of(0xFFFF_F097),
        Instruction::Auipc {
            rd: Register::RA,
            offset: n(-0x1000)
        }
    );
    assert_eq!(
        of(0x57C0_80E7),
        Instruction::Jalr {
            rd: Register::RA,
            rs1: Register::RA,
            offset: 1404
        }
    );
    // `jalr` with its three bits 0b001: no instruction.
    assert_eq!(of(0x57C0_90E7), Instruction::Other(0x57C0_90E7));
}

/// Every word H1's built first code page holds, of every kind it has, written out from the
/// page as the build laid it (`built`'s tests keep it whole).
const PAGE_WORDS: [u32; 24] = [
    0x4010_0293, // addi t0, zero, 1025
    0x0152_9293, // slli t0, t0, 21
    0xFFEF_F2B7, // lui t0, 0xffeff
    0xF872_8293, // addi t0, t0, -121
    0x0012_D293, // srli t0, t0, 1
    0xFFF2_C293, // xori t0, t0, -1
    0x0062_F2B3, // and t0, t0, t1
    0x1052_9073, // csrw stvec, t0
    0x1040_1073, // csrw sie, zero
    0x1420_22F3, // csrr t0, scause
    0x1001_7073, // csrci sstatus, 2
    0x1001_6073, // csrsi sstatus, 2
    0x0655_1663, // bne a0, t0, 0x6c
    0x6A10_006F, // j 0xea0
    0xFFDF_F06F, // j -4
    0x0330_000F, // fence rw, rw
    0x1200_0073, // sfence.vma zero, zero
    0x1050_0073, // wfi
    0x0004_8593, // mv a1, s1
    0x0000_0797, // auipc a5, 0
    0x13C7_8793, // addi a5, a5, 316
    0x0000_1097, // auipc ra, 1
    0x57C0_80E7, // jalr ra, 1404(ra)
    0x0008_0137, // lui sp, 0x80
];

#[test]
fn every_instruction_the_page_holds_is_written_back_as_its_own_word() {
    for word in PAGE_WORDS {
        let read = of(word);
        assert!(!matches!(read, Instruction::Other(_)), "{word:#010x}");
        assert_eq!(read.word(), Some(word), "{word:#010x}");
    }
}

#[test]
fn an_instruction_is_written_as_the_specification_lays_its_fields() {
    let (zero, t0, t1) = (Register::ZERO, Register::T0, Register::T1);
    let words = [
        (set(t0, Set::AddNumber(zero, 1)), 0x0010_0293),
        (set(t0, Set::AddNumber(t0, n(-121))), 0xF872_8293),
        (set(t0, Set::Upper(0xFFFF_FFFF_FFEF_F000)), 0xFFEF_F2B7),
        (set(t0, Set::ShiftUp(t0, 33)), 0x0212_9293),
        (set(t0, Set::ShiftDownSigned(t0, 1)), 0x4012_D293),
        (set(t0, Set::AddNumberWord(t0, 1)), 0x0012_829B),
        (set(t0, Set::And(t0, t1)), 0x0062_F2B3),
        (set(t0, Set::Add(t0, t1)), 0x0062_82B3),
        (
            Instruction::Csr {
                rd: zero,
                csr: Csr::SATP,
                op: CsrOp::Write,
                source: Source::Register(t0),
            },
            0x1802_9073,
        ),
        (
            Instruction::Csr {
                rd: zero,
                csr: Csr::SSTATUS,
                op: CsrOp::Clear,
                source: Source::Number(2),
            },
            0x1001_7073,
        ),
        (
            Instruction::Bne {
                rs1: t0,
                rs2: t1,
                offset: -4,
            },
            0xFE62_9EE3,
        ),
        (
            Instruction::Jal {
                rd: zero,
                offset: 0x38,
            },
            0x0380_006F,
        ),
        (Instruction::Fence { pred: 3, succ: 3 }, 0x0330_000F),
        (
            Instruction::SfenceVma {
                rs1: zero,
                rs2: zero,
            },
            0x1200_0073,
        ),
        (Instruction::Wfi, 0x1050_0073),
    ];
    for (instruction, word) in words {
        assert_eq!(instruction.word(), Some(word), "{instruction:?}");
    }
}

#[test]
fn an_instruction_whose_fields_do_not_fit_has_no_word() {
    let (zero, t0) = (Register::ZERO, Register::T0);
    for instruction in [
        // A number of 13 bits; a register numbered 32; a shift of 64.
        set(t0, Set::AddNumber(zero, 0x1000)),
        set(Register(32), Set::AddNumber(zero, 1)),
        set(t0, Set::ShiftUp(t0, 64)),
        // A number with its low twelve bits set, for `lui`.
        set(t0, Set::Upper(0x1001)),
        // A register of the machine's past twelve bits; a number past five.
        Instruction::Csr {
            rd: zero,
            csr: Csr(0x1000),
            op: CsrOp::Write,
            source: Source::Register(t0),
        },
        Instruction::Csr {
            rd: zero,
            csr: Csr::SIE,
            op: CsrOp::Write,
            source: Source::Number(32),
        },
        // An odd distance; one past a branch's reach.
        Instruction::Jal {
            rd: zero,
            offset: 3,
        },
        Instruction::Bne {
            rs1: t0,
            rs2: t0,
            offset: 4096,
        },
        // A fence's set of five bits; an instruction of two bytes.
        Instruction::Fence { pred: 16, succ: 3 },
        Instruction::Short(0x4285),
    ] {
        assert_eq!(instruction.word(), None, "{instruction:?}");
    }
}

#[test]
fn each_instruction_is_said_as_the_assembler_writes_it_with_where_a_jump_goes() {
    let said = |word: u32, at: usize| of(word).at(at).to_string();
    assert_eq!(said(0x4010_0293, 0), "addi t0, zero, 1025");
    assert_eq!(said(0xF872_8293, 0), "addi t0, t0, -121");
    assert_eq!(said(0xFFEF_F2B7, 0), "lui t0, 0xffeff");
    assert_eq!(said(0x0152_9293, 0), "slli t0, t0, 21");
    assert_eq!(said(0x0062_F2B3, 0), "and t0, t0, t1");
    assert_eq!(said(0x1052_9073, 0), "csrrw zero, stvec, t0");
    assert_eq!(said(0x1420_22F3, 0), "csrrs t0, scause, zero");
    assert_eq!(said(0x1001_7073, 0), "csrrci zero, sstatus, 2");
    assert_eq!(said(0x5C00_2373, 0), "csrrs t1, 0x5c0, zero");
    assert_eq!(said(0x0655_1663, 0x28), "bne a0, t0, to 0x94");
    assert_eq!(said(0xFFDF_F06F, 0x90), "jal zero, to 0x8c");
    assert_eq!(said(0x0000_1097, 0x284), "auipc ra, 0x1");
    assert_eq!(said(0x57C0_80E7, 0x288), "jalr ra, 1404(ra)");
    assert_eq!(said(0x0330_000F, 0), "fence rw, rw");
    assert_eq!(said(0x0FF0_000F, 0), "fence iorw, iorw");
    assert_eq!(said(0x1200_0073, 0), "sfence.vma zero, zero");
    assert_eq!(said(0x1050_0073, 0), "wfi");
    assert_eq!(said(0x0002_B283, 0), "a load, 0x0002b283");
    assert_eq!(said(0x0052_B023, 0), "a store, 0x0052b023");
    assert_eq!(said(0x0055_5463, 0), "a branch, 0x00555463");
    assert_eq!(said(0x0000_0073, 0), "ecall");
    assert_eq!(
        said(0x0010_0073, 0),
        "0x00100073, no instruction the page has"
    );
    assert_eq!(said(0x0000_0001, 0), "an instruction of two bytes, 0x0001");
}

#[test]
fn an_instruction_of_two_bytes_is_read_as_one_whatever_follows() {
    // `c.li t0, 1`, then anything.
    assert_eq!(
        Instruction::of([0x85, 0x42, 0x93, 0x02]),
        Instruction::Short(0x4285)
    );
    // Zeros are a half-word of two bytes, and no instruction.
    assert_eq!(Instruction::of([0; 4]), Instruction::Short(0));
    // An image's first bytes as an ELF file: the magic number.
    assert!(matches!(
        Instruction::of(*b"\x7fELF"),
        Instruction::Other(_)
    ));
    // `auipc t0, 0`, which works a number out from where it runs.
    assert_eq!(
        of(0x0000_0297),
        Instruction::Auipc {
            rd: Register::T0,
            offset: 0
        }
    );
}
