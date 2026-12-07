//! The tests of the two looks past a kernel's first code page. Every word is written out
//! here, as the RISC-V specifications lay it, with what it is; every place and every finding
//! is written out too, and not taken from the code under test. The run is 0x1000 to 0x70000
//! of the image: 112 pages, the first of them the first code page (`records/briefs/63`,
//! and `135`, where the first run grew from 96 pages).
//!
//! In a run of zeros every second byte begins an instruction, since two bytes of zeros are
//! an instruction of two bytes; so a word laid alone in zeros lies where one begins, and is
//! read by the look at the instructions. A word is laid where none begins by [`hidden`].

extern crate alloc;

use super::*;
use alloc::vec;
use alloc::vec::Vec;

/// Where the run past the first page begins and ends, written out.
const START: usize = 0x1000;
const END: usize = 0x7_0000;

/// The run past the first page, `fill` in every byte, with `words` laid over it, each four
/// bytes at its place in the image, low byte first.
fn run(fill: u8, words: &[(usize, u32)]) -> Vec<u8> {
    let mut bytes = vec![fill; END - START];
    for (at, word) in words {
        bytes[at - START..at - START + 4].copy_from_slice(&word.to_le_bytes());
    }
    bytes
}

/// What the look finds in `bytes`, handed word by word, each read.
fn looked(bytes: &[u8]) -> Result<(), Past<()>> {
    look(
        bytes
            .as_chunks::<8>()
            .0
            .iter()
            .map(|chunk| Ok::<[u8; 8], ()>(*chunk)),
    )
}

/// What the look finds of `word` alone at `at`, in a run of zeros: where an instruction
/// begins.
fn alone(at: usize, word: u32) -> Result<(), Past<()>> {
    looked(&run(0, &[(at, word)]))
}

/// `word` laid at `at` where no instruction begins, in a run of zeros: inside an
/// instruction of four bytes that begins two bytes before it, `addi zero, rs1, number`, whose
/// high half is `word`'s low half, as the numbers inside ordinary instructions make them in
/// a built kernel. `word`'s high half is laid after, and begins the next instruction.
fn hidden(at: usize, word: u32) -> Vec<u8> {
    let addi = (word << 16) | 0x13;
    run(0, &[(at - 2, addi), (at + 2, word >> 16)])
}

/// The finding for `word` at `at`, doing `kind`, where an instruction begins.
fn found(at: usize, kind: Kind, word: u32) -> Result<(), Past<()>> {
    Err(Past::Found(Forbidden {
        at,
        by: By::Instructions,
        kind,
        word,
    }))
}

/// The finding for `word` at `at`, doing `kind`, where no instruction begins.
fn between(at: usize, kind: Kind, word: u32) -> Result<(), Past<()>> {
    Err(Past::Found(Forbidden {
        at,
        by: By::Halves,
        kind,
        word,
    }))
}

#[test]
fn the_run_is_every_word_from_the_second_page_to_the_end_of_the_112th() {
    assert_eq!((FROM, TO, WORDS), (START, END, (END - START) / 8));
    assert_eq!(WORDS, 56_832);
}

#[test]
fn a_run_with_no_instruction_of_the_system_s_passes() {
    assert_eq!(looked(&run(0, &[])), Ok(()));
    // Bytes whose seven low bits are not the system's opcode are never read as one, at any
    // place: the opcodes but the system's, every byte one bit off it, and all ones.
    let near: Vec<u8> = (0..8)
        .map(|bit| 0x73 ^ (1 << bit))
        .filter(|b| *b != 0xF3)
        .collect();
    for fill in [0x03, 0x13, 0x17, 0x23, 0x33, 0x37, 0x63, 0x67, 0x6F, 0xFF]
        .into_iter()
        .chain(near)
    {
        assert_eq!(looked(&run(fill, &[])), Ok(()), "{fill:#04x}");
    }
}

#[test]
fn a_read_of_a_register_of_control_and_the_wait_pass_wherever_they_lie() {
    for (at, word) in [
        (0x1000, 0x1000_22F3),   // csrr t0, sstatus
        (0x1002, 0x1050_22F3),   // csrr t0, stvec, two bytes on
        (0x1006, 0x1800_22F3),   // csrr t0, satp, across two words
        (0x6_FFF8, 0x1420_22F3), // csrr t0, scause, the run's last whole word
        (0x2000, 0xC010_2573),   // rdtime a0: csrrs a0, time, zero
        (0x2004, 0x1000_3573),   // csrrc a0, sstatus, zero: clears no bit
        (0x2008, 0x1000_6573),   // csrrsi a0, sstatus, 0: sets no bit
        (0x200C, 0x1000_7573),   // csrrci a0, sstatus, 0: clears no bit
        (0x2010, 0x1050_0073),   // wfi
    ] {
        assert_eq!(alone(at, word), Ok(()), "{at:#x} {word:#010x}");
        assert_eq!(looked(&hidden(0x4002, word)), Ok(()), "{word:#010x}");
    }
}

#[test]
fn a_write_of_any_register_of_control_by_any_instruction_that_writes_one_is_found() {
    for (at, word) in [
        (0x1000, 0x1052_9073),   // csrw stvec, t0
        (0x1004, 0x1800_1073),   // csrw satp, zero: writes zero
        (0x1008, 0x1002_9073),   // csrw sstatus, t0
        (0x100C, 0x1040_1073),   // csrw sie, zero: the write of 58's handback
        (0x1010, 0x1042_9073),   // csrw sie, t0
        (0x1014, 0x1442_9073),   // csrw sip, t0
        (0x1018, 0x1402_9073),   // csrw sscratch, t0
        (0x101C, 0x1412_9073),   // csrw sepc, t0
        (0x1020, 0x6002_9073),   // csrw hstatus, t0
        (0x1024, 0x6042_9073),   // csrw hie, t0
        (0x1028, 0x1062_9073),   // csrw scounteren, t0
        (0x102C, 0x10A2_9073),   // csrw senvcfg, t0
        (0x1030, 0x1001_6073),   // csrsi sstatus, 2: interrupts opened
        (0x1034, 0x1001_7073),   // csrci sstatus, 2
        (0x1038, 0x1042_A073),   // csrs sie, t0
        (0x103C, 0x1442_B073),   // csrc sip, t0
        (0x1040, 0x1050_5573),   // csrrwi a0, stvec, 0: writes zero
        (0x1044, 0xC000_1073),   // csrrw zero, cycle, zero: the long `unimp`
        (0x1048, 0x14D2_9073),   // csrw stimecmp, t0
        (0x6_FFF8, 0x1802_9073), // csrw satp, t0, the run's last whole word
    ] {
        assert_eq!(alone(at, word), found(at, Kind::Write, word), "{at:#x}");
    }
}

#[test]
fn a_return_from_a_trap_to_any_mode_is_found() {
    for (at, word) in [
        (0x3000, 0x1020_0073), // sret
        (0x3004, 0x3020_0073), // mret
        (0x3008, 0x7020_0073), // mnret
        (0x300C, 0x7B20_0073), // dret
    ] {
        assert_eq!(
            alone(at, word),
            found(at, Kind::Return, word),
            "{word:#010x}"
        );
    }
}

#[test]
fn a_call_of_the_firmware_is_found() {
    assert_eq!(
        alone(0x4000, 0x0000_0073),
        found(0x4000, Kind::Call, 0x0000_0073)
    );
}

#[test]
fn a_forgetting_of_translations_is_found() {
    for (at, word) in [
        (0x3000, 0x1200_0073), // sfence.vma zero, zero
        (0x3004, 0x12B5_0073), // sfence.vma a0, a1
        (0x3008, 0x1600_0073), // sinval.vma zero, zero
        (0x300C, 0x1800_0073), // sfence.w.inval
        (0x3010, 0x1810_0073), // sfence.inval.ir
        (0x3014, 0x2200_0073), // hfence.vvma zero, zero
        (0x3018, 0x6200_0073), // hfence.gvma zero, zero
    ] {
        assert_eq!(
            alone(at, word),
            found(at, Kind::Forget, word),
            "{word:#010x}"
        );
    }
}

#[test]
fn every_other_instruction_of_the_system_s_is_found() {
    for (at, word) in [
        (0x3000, 0x0010_0073), // ebreak
        (0x3004, 0x0020_0073), // uret, which no machine of this kind has
        (0x3008, 0x6805_4573), // hlv.w a0, (a0): a hypervisor's load
        (0x300C, 0x0000_00F3), // ecall with a register set: no instruction
    ] {
        assert_eq!(
            alone(at, word),
            found(at, Kind::Other, word),
            "{word:#010x}"
        );
    }
}

#[test]
fn the_instructions_are_read_one_after_another_by_the_length_their_first_two_bits_say() {
    // An instruction of two bytes, `c.nop`, low bits 01, and `csrw sie, t0` just after it:
    // an instruction begins there, so the write is found. Read as one of four, `c.nop` would
    // hide it.
    let mut bytes = run(0, &[(0x1002, 0x1042_9073)]);
    bytes[0..2].copy_from_slice(&[0x01, 0x00]);
    assert_eq!(looked(&bytes), found(0x1002, Kind::Write, 0x1042_9073));
    // A run of `nop`s, each four bytes, low bits 11: `csrw sie, t0` where one would begin is
    // found, at the last whole word too; two bytes into one, it is not.
    let nops = run(
        0,
        &(START..END)
            .step_by(4)
            .map(|k| (k, 0x13))
            .collect::<Vec<_>>(),
    );
    for at in [0x1000, 0x1004, 0x2_0000, 0x6_FFFC] {
        let mut bytes = nops.clone();
        bytes[at - START..at - START + 4].copy_from_slice(&0x1042_9073_u32.to_le_bytes());
        assert_eq!(
            looked(&bytes),
            found(at, Kind::Write, 0x1042_9073),
            "{at:#x}"
        );
    }
    let mut bytes = nops.clone();
    bytes[0x2002 - START..0x2006 - START].copy_from_slice(&0x1042_9073_u32.to_le_bytes());
    bytes[0x2000 - START..0x2002 - START].copy_from_slice(&[0x13, 0x00]);
    assert_eq!(looked(&bytes), Ok(()));
    // An instruction of four bytes that begins at a word's last two bytes runs on into the
    // next word, `csrw sie, t0` hidden in it; the next begins two bytes into that word, of
    // two bytes, and `csrw sie, t0` after it is found.
    let bytes = run(
        0,
        &[
            (0x1006, 0x9073_0013),
            (0x100A, 0x0000_1042),
            (0x100C, 0x1042_9073),
        ],
    );
    assert_eq!(looked(&bytes), found(0x100C, Kind::Write, 0x1042_9073));
}

#[test]
fn where_no_instruction_begins_a_write_of_the_trap_address_the_table_s_word_or_the_status_is_found()
{
    for (at, word) in [
        (0x1002, 0x1052_9073),   // csrw stvec, t0
        (0x1006, 0x1800_1073),   // csrw satp, zero: writes zero, across two words
        (0x100A, 0x1002_9073),   // csrw sstatus, t0
        (0x2002, 0x1001_6073),   // csrsi sstatus, 2: interrupts opened
        (0x2006, 0x1001_7073),   // csrci sstatus, 2
        (0x200A, 0x1802_A073),   // csrs satp, t0
        (0x200E, 0x1052_B073),   // csrc stvec, t0
        (0x2012, 0x1050_5573),   // csrrwi a0, stvec, 0: writes zero
        (0x6_FFFA, 0x1802_9073), // csrw satp, t0, the run's last whole word
    ] {
        assert_eq!(
            looked(&hidden(at, word)),
            between(at, Kind::Write, word),
            "{at:#x}"
        );
    }
}

#[test]
fn where_no_instruction_begins_a_return_to_user_mode_and_a_call_of_the_firmware_are_found() {
    assert_eq!(
        looked(&hidden(0x3002, 0x1020_0073)),
        between(0x3002, Kind::Return, 0x1020_0073)
    );
    assert_eq!(
        looked(&hidden(0x4006, 0x0000_0073)),
        between(0x4006, Kind::Call, 0x0000_0073)
    );
}

#[test]
fn where_no_instruction_begins_nothing_else_is_found() {
    for word in [
        0x1042_9073, // csrw sie, t0
        0x1442_9073, // csrw sip, t0
        0x14D2_9073, // csrw stimecmp, t0
        0x1000_22F3, // csrr t0, sstatus: a read
        0xA835_7473, // csrrci s0, 0xa83, 10: found so in the optimised kernels of H0, H1, H2
        0x0E13_26F3, // csrrs a3, 0xe1, t1: found so in H3's
        0x3020_0073, // mret
        0x1200_0073, // sfence.vma zero, zero
        0x6200_0073, // hfence.gvma zero, zero
        0x0010_0073, // ebreak
        0x1050_0073, // wfi
    ] {
        assert_eq!(looked(&hidden(0x1002, word)), Ok(()), "{word:#010x}");
    }
}

#[test]
fn an_odd_place_is_never_one_an_instruction_begins_at() {
    let mut bytes = run(0, &[]);
    bytes[0x1001 - START..0x1005 - START].copy_from_slice(&0x1052_9073_u32.to_le_bytes());
    assert_eq!(looked(&bytes), Ok(()));
}

#[test]
fn the_first_of_two_is_found() {
    assert_eq!(
        looked(&run(0, &[(0x2000, 0x0000_0073), (0x1FF0, 0x1020_0073)])),
        found(0x1FF0, Kind::Return, 0x1020_0073)
    );
}

#[test]
fn an_instruction_of_the_system_s_begun_in_the_run_s_last_two_bytes_is_found() {
    let mut bytes = run(0, &[]);
    let last = bytes.len() - 2;
    // `csrr t0, sstatus`'s low half, which would be a read, where an instruction begins: it
    // runs past the run, all the same.
    bytes[last..].copy_from_slice(&[0xF3, 0x22]);
    assert_eq!(looked(&bytes), found(0x6_FFFE, Kind::Across, 0x0000_22F3));
    // Two bytes that are not the system's there pass.
    bytes[last..].copy_from_slice(&[0x01, 0x45]);
    assert_eq!(looked(&bytes), Ok(()));
    // The same, where no instruction begins: inside `addi zero, t1, ...` from two bytes before.
    let mut bytes = run(0, &[(0x6_FFFC, 0x22F3_0013)]);
    assert_eq!(bytes.len(), END - START);
    assert_eq!(looked(&bytes), between(0x6_FFFE, Kind::Across, 0x0000_22F3));
    bytes[last..].copy_from_slice(&[0x01, 0x45]);
    assert_eq!(looked(&bytes), Ok(()));
}

#[test]
fn a_run_handed_short_or_with_a_word_not_read_is_refused_where_it_was() {
    let bytes = run(0, &[]);
    let short = look(
        bytes[..bytes.len() - 8]
            .as_chunks::<8>()
            .0
            .iter()
            .map(|chunk| Ok::<[u8; 8], ()>(*chunk)),
    );
    assert_eq!(short, Err(Past::Short { at: 0x6_FFF8 }));
    assert_eq!(
        look(core::iter::empty::<Result<[u8; 8], ()>>()),
        Err(Past::Short { at: 0x1000 })
    );
    let refused = look(
        bytes
            .as_chunks::<8>()
            .0
            .iter()
            .enumerate()
            .map(|(k, chunk)| if k == 3 { Err('r') } else { Ok(*chunk) }),
    );
    assert_eq!(
        refused,
        Err(Past::Unread {
            at: 0x1018,
            why: 'r'
        })
    );
}

#[test]
fn the_look_reads_no_word_past_the_run() {
    // Past the run, the read-only data: a call of the firmware, which is not looked at.
    let mut bytes = run(0, &[]);
    bytes.extend_from_slice(&0x0000_0073_u64.to_le_bytes());
    let mut words = bytes
        .as_chunks::<8>()
        .0
        .iter()
        .map(|chunk| Ok::<[u8; 8], ()>(*chunk));
    assert_eq!(look(words.by_ref()), Ok(()));
    assert_eq!(words.count(), 1);
}

#[test]
fn each_finding_is_said_in_one_line() {
    use alloc::string::ToString;
    let said: Vec<alloc::string::String> = [
        Past::Found(Forbidden {
            at: 0x1A2C,
            by: By::Instructions,
            kind: Kind::Write,
            word: 0x1040_1073,
        }),
        Past::Found(Forbidden {
            at: 0x2002,
            by: By::Halves,
            kind: Kind::Call,
            word: 0x0000_0073,
        }),
        Past::Found(Forbidden {
            at: 0x6_FFFE,
            by: By::Instructions,
            kind: Kind::Across,
            word: 0x0000_22F3,
        }),
        Past::Short { at: 0x1000 },
        Past::Unread {
            at: 0x1018,
            why: 'r',
        },
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    assert_eq!(
        said,
        [
            "at 0x1a2c, where an instruction begins, a write of a register of control: \
             csrrw zero, sie, zero",
            "at 0x2002, where no instruction begins, a call of the firmware: ecall",
            "at 0x6fffe, where an instruction begins, the start of an instruction of the \
             system's that runs past the instructions: csrrs t0, 0x0, zero",
            "at 0x1000, the instructions end early",
            "at 0x1018, a word not read: 'r'",
        ]
    );
}
