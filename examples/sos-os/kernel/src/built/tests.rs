//! The tests of the reader of a built kernel's first code page. The bytes kept here,
//! [`KEPT`], are H1's kernel's first code page as the optimised build laid it (the
//! unoptimised build laid the same bytes): the routine, its stops, the word that says its
//! number and its complement, the ordinary trap entry, its stop, the wait, the routine
//! between two pieces, the way into user mode, the opening, a stop where H0's kernel writes
//! to the console, the call that sets the timer, a stop where H0's kernel ends the run, the
//! silent stop, and zeros to the end of the page. The calls H0's kernel alone holds are
//! read as the device's hart's kernel would hold them, with H1's numbers but for that. The changes are made to a description of the same page, which a small
//! assembler of the tests' own lays out, branches, jumps, calls and addresses worked out
//! from labels: a test holds the description, assembled, to the kept bytes, so each change
//! is the page as the assembler would lay it with that change. A change made to a built
//! file by hand is made to the kept bytes. Every expected finding is written out here, not
//! taken from the code under test.

extern crate alloc;

use super::*;
use crate::first_page::{Act, Stop};
use crate::harts::CARRIERS;
use crate::instruction::{Csr, CsrOp, Set, Source};
use crate::routine::Device;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Write as _;
use sos_types::Hart;

/// H1's kernel's first code page, from its optimised build, in hexadecimal, to 0x8a0;
/// zeros from there to the end of the page.
const KEPT: [&str; 69] = [
    "93021040939252019382020c7390521093021000939212027390021073104010",
    "7310406093021000631655060f00300373000012b702f0ff938272a793d21200",
    "93c2f2ff6f008003000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000073900218",
    "737001107310401073104060730050106ff0dfff737001107310401073104060",
    "730050106ff0dfff00000000000000000100000000000000feffffffffffffff",
    "93021000631e550af32220141303c0006398620af322101437c3490113031382",
    "13137300639e6208f322001013030010b3f2620063966208f32200183703f0ff",
    "130373a7135313001343f3ff639a620873000012731020149302104093925201",
    "9382023073905210930210009392120273900210930200027390421093020000",
    "7390426093020000739002149302000073904214370108001301112a1311c100",
    "6f00106a00000000000000000000000000000000000000000000000000000000",
    "737001107310401073104060730050106ff0dfff000000000000000000000000",
    "737001107310401073104060730050106ff0dfff000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "7325001093021040939252019382023073905210b702f0ff938272a793d21200",
    "93c2f2ff73900218730000129302100093921202739002109302000273904210",
    "9302000073904260930200007390021493020000739042149300000093010000",
    "1302000093020000130300009303000013040000930400009305000013060000",
    "93060000130700009307000013080000930800001309000093090000130a0000",
    "930a0000130b0000930b0000130c0000930c0000130d0000930d0000130e0000",
    "930e0000130f0000930f0000370108001301112a1311c10097100000e7808052",
    "6f00000200000000000000000000000000000000000000000000000000000000",
    "737001107310401073104060730050106ff0dfff000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "9302104093925201938202207390521073600110730050106ff0dfff00000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "7370011093021040939252019382023073905210b702f0ff938272a793d21200",
    "93c2f2ff73900218730000129302100093921202739002109302000273904210",
    "9302000073904260930200007390021493020000739042149300000093010000",
    "1302000093020000130300009303000013040000930400009306000013070000",
    "9307000013080000930800001309000093090000130a0000930a0000130b0000",
    "930b0000130c0000930c0000130d0000930d0000130e0000930e0000130f0000",
    "930f0000370108001301112a1311c10097100000e78000736ff09fe200000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "7370011093021040939252019382023073905210b702f0ff938272a793d21200",
    "93c2f2ff73900218730000129302100093921202739002109302000273904210",
    "9302000073904260930200007390021493020000739042147390051073100860",
    "731066107390a61073101714b74205109382f21f939232002fb0021813810700",
    "7300001273100518730000120f10000093021040939252019382022073905210",
    "9300000093010000130200009302000013030000930300001304000093040000",
    "1305000093050000130600009306000013070000930700001308000093080000",
    "1309000093090000130a0000930a0000130b0000930b0000130c0000930c0000",
    "130d0000930d0000130e0000930e0000130f0000930f00007300201000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "9302104093925201938202207390521073600110678000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "7370011093021040939252019382023073905210678000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "737001107310401073104060730050106ff0dfff000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "b7584954938858d4130800007300000067800000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "737001107310401073104060730050106ff0dfff000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "130e0500938e0500130f0600938f060073700110731040107310406073005010",
    "6ff0dfff00000000000000000000000000000000000000000000000000000000",
    "737001107310401073104060730050106ff0dfff000000000000000000000000",
];

/// The kept bytes: H1's first code page as the build laid it, which `as_laid`'s tests
/// read too.
pub(crate) fn kept() -> [u8; READ] {
    let mut bytes = [0; READ];
    let text: String = KEPT.concat();
    for k in 0..text.len() / 2 {
        bytes[k] = u8::from_str_radix(&text[2 * k..2 * k + 2], 16).unwrap();
    }
    bytes
}

/// The kept bytes, with `words` laid over them from `at` on.
fn patched(at: usize, words: &[u32]) -> [u8; READ] {
    let mut bytes = kept();
    for (k, word) in words.iter().enumerate() {
        bytes[at + 4 * k..at + 4 * k + 4].copy_from_slice(&word.to_le_bytes());
    }
    bytes
}

/// The numbers of `hart`'s kernel.
fn handed(hart: Hart) -> Handed {
    Handed::of(&CARRIERS, hart).unwrap()
}

/// What the reader finds in `bytes`, read with H1's numbers on a machine with the
/// hypervisor's registers.
fn h1(bytes: &[u8; READ]) -> Result<(), Unlike> {
    read(bytes, &handed(Hart::H1), Hypervisor::Present)
}

/// One item of a page's description.
#[derive(Clone, Copy, Debug)]
enum Item {
    /// An instruction of four bytes, by its word.
    W(u32),
    /// An instruction of two bytes.
    H(u16),
    /// A word of data, eight bytes.
    D(u64),
    /// `bne` of two registers, by number, to a label.
    Bne(u32, u32, &'static str),
    /// `j` to a label.
    J(&'static str),
    /// `j` to a distance in the image.
    Out(i64),
    /// `call` of a distance in the image: `auipc ra` and `jalr ra`.
    Call(i64),
    /// The assembler's `.org`: zeros to a distance.
    Org(usize),
    /// A label, here.
    L(&'static str),
}

use Item::{Bne, Call, Org, Out, D, H, J, L, W};

/// The general registers the page names, by number.
const A0: u32 = 10;
/// `t0`.
const T0: u32 = 5;
/// `t1`.
const T1: u32 = 6;

/// A stop on no stack, as `no_stack` writes it on a machine with the hypervisor's
/// registers: `csrci sstatus, 2`, `csrw sie, zero`, `csrw hie, zero`, `wfi`, `j` back.
const STOP_ITEMS: [Item; 5] = [
    W(0x1001_7073),
    W(0x1040_1073),
    W(0x6040_1073),
    W(0x1050_0073),
    W(0xFFDF_F06F),
];

/// The one list every entry writes: `li t0, 1 << 33`, `csrw sstatus, t0`, `li t0, 0x20`,
/// `csrw sie, t0`, `li t0, 0`, `csrw hie, t0`, `li t0, 0`, `csrw sscratch, t0`, `li t0, 0`,
/// `csrw sip, t0`.
const LIST_ITEMS: [Item; 11] = [
    W(0x0010_0293),
    W(0x0212_9293),
    W(0x1002_9073),
    W(0x0200_0293),
    W(0x1042_9073),
    W(0x0000_0293),
    W(0x6042_9073),
    W(0x0000_0293),
    W(0x1402_9073),
    W(0x0000_0293),
    W(0x1442_9073),
];

/// `nop`: `addi zero, zero, 0`.
const NOP: u32 = 0x0000_0013;

/// `a1`, by number.
const A1: u32 = 11;
/// `a2`, by number.
const A2: u32 = 12;

/// `li t0, 0x80200300`, `csrw stvec, t0`: the entry's stop on no stack made the trap
/// address, as every entry and the closing write it.
const TRAP_STOP_ITEMS: [Item; 4] = [
    W(0x4010_0293),
    W(0x0152_9293),
    W(0x3002_8293),
    W(0x1052_9073),
];

/// `li t0, 0x80200200`, `csrw stvec, t0`: the ordinary trap entry made the trap address, as
/// the wait, the opening and the way into user mode write it.
const ORDINARY_ITEMS: [Item; 4] = [
    W(0x4010_0293),
    W(0x0152_9293),
    W(0x2002_8293),
    W(0x1052_9073),
];

/// `li t0, word`, `csrw satp, t0`: H1's own table's word written, as every entry writes it.
const WORD_ITEMS: [Item; 5] = [
    W(0xFFF0_02B7),
    W(0xA772_8293),
    W(0x0012_D293),
    W(0xFFF2_C293),
    W(0x1802_9073),
];

/// `li sp, 0x802a1000`: the stack's top.
const STACK_ITEMS: [Item; 3] = [W(0x0008_0137), W(0x2A11_0113), W(0x00C1_1113)];

/// `li x, 0` for every general register but `zero`, the stack pointer and those `kept`, by
/// number, in the order of their numbers: `addi x, zero, 0`.
fn zeros(kept: &[u32]) -> Vec<Item> {
    (1..32)
        .filter(|x| *x != 2 && !kept.contains(x))
        .map(|x| W(x << 7 | 0x13))
        .collect()
}

/// H1's first code page, as the assembler laid it, in named pieces.
fn pieces() -> Vec<(&'static str, Vec<Item>)> {
    vec![
        // 1: `li t0, 0x802000c0`, `csrw stvec, t0`.
        (
            "act 1",
            vec![
                W(0x4010_0293),
                W(0x0152_9293),
                W(0x0C02_8293),
                W(0x1052_9073),
            ],
        ),
        // 2: `li t0, 1 << 33`, `csrw sstatus, t0`, `csrw sie, zero`.
        (
            "act 2",
            vec![
                W(0x0010_0293),
                W(0x0212_9293),
                W(0x1002_9073),
                W(0x1040_1073),
            ],
        ),
        ("act 2's hie", vec![W(0x6040_1073)]),
        // 3: `li t0, 1`, `bne a0, t0, 3f`.
        ("act 3's number", vec![W(0x0010_0293)]),
        ("act 3's comparison", vec![Bne(A0, T0, "3")]),
        // 4: `fence rw, rw`, `sfence.vma zero, zero`.
        ("act 4's order", vec![W(0x0330_000F)]),
        ("act 4's forgetting", vec![W(0x1200_0073)]),
        // 5: `li t0, word`, `j 5f`, `.org 0x7c`, `5: csrw satp, t0`.
        (
            "act 5",
            vec![
                W(0xFFF0_02B7),
                W(0xA772_8293),
                W(0x0012_D293),
                W(0xFFF2_C293),
                J("5"),
                Org(0x7C),
                L("5"),
                W(0x1802_9073),
            ],
        ),
        (
            "the stop after the write",
            [&[L("after")][..], &STOP_ITEMS].concat(),
        ),
        (
            "the stop of act 3",
            [&[Org(0x94), L("3")][..], &STOP_ITEMS].concat(),
        ),
        ("the word", vec![Org(0xB0), D(1), D(!1), Org(0xC0)]),
        // 6: the number, the cause, where the hart was, from the supervisor.
        ("act 6's number", vec![W(0x0010_0293), Bne(A0, T0, "6")]),
        (
            "act 6's cause",
            vec![W(0x1420_22F3), W(0x00C0_0313), Bne(T0, T1, "6")],
        ),
        (
            "act 6's place",
            vec![
                W(0x1410_22F3),
                W(0x0149_C337),
                W(0x8213_0313),
                W(0x0073_1313),
                Bne(T0, T1, "6"),
            ],
        ),
        (
            "act 6's supervisor",
            vec![
                W(0x1000_22F3),
                W(0x1000_0313),
                W(0x0062_F2B3),
                Bne(T0, T1, "6"),
            ],
        ),
        // 7: `csrr t0, satp`, `li t1, word`, `bne t0, t1, 7f`.
        (
            "act 7",
            vec![
                L("7's start"),
                W(0x1800_22F3),
                W(0xFFF0_0337),
                W(0xA773_0313),
                W(0x0013_5313),
                W(0xFFF3_4313),
                Bne(T0, T1, "7"),
            ],
        ),
        // 8: `sfence.vma`, `csrw scause, zero`, the ordinary trap address, the list.
        ("act 8's forgetting", vec![W(0x1200_0073)]),
        ("act 8's cause", vec![W(0x1420_1073)]),
        (
            "act 8's trap address",
            vec![
                W(0x4010_0293),
                W(0x0152_9293),
                W(0x3002_8293),
                W(0x1052_9073),
            ],
        ),
        ("act 8's list", LIST_ITEMS.to_vec()),
        // 9: `li sp, 0x802a1000`, `j begun`, at 0x1000.
        (
            "act 9's stack",
            vec![W(0x0008_0137), W(0x2A11_0113), W(0x00C1_1113)],
        ),
        ("act 9's jump", vec![Out(0x1000)]),
        (
            "the stop of act 6",
            [&[Org(0x180), L("6")][..], &STOP_ITEMS].concat(),
        ),
        (
            "the stop of act 7",
            [&[Org(0x1A0), L("7")][..], &STOP_ITEMS].concat(),
        ),
        // The ordinary trap entry, at 0x200: `csrr a0, sstatus`.
        ("the entry's status", vec![Org(0x200), W(0x1000_2573)]),
        ("the entry's trap address", TRAP_STOP_ITEMS.to_vec()),
        ("the entry's word", WORD_ITEMS.to_vec()),
        ("the entry's forgetting", vec![W(0x1200_0073)]),
        ("the entry's list", LIST_ITEMS.to_vec()),
        ("the entry's zeros", zeros(&[A0])),
        ("the entry's stack", STACK_ITEMS.to_vec()),
        // `call at_trap`, at 0x1800; `j trap_stop`.
        ("the entry's call", vec![Call(0x1800)]),
        ("the entry's jump", vec![J("trap stop")]),
        (
            "the entry's stop",
            [&[Org(0x300), L("trap stop")][..], &STOP_ITEMS].concat(),
        ),
        // The wait, at 0x380: `li t0, 0x80200200`, `csrw stvec, t0`.
        (
            "the wait's trap address",
            [&[Org(0x380)][..], &ORDINARY_ITEMS].concat(),
        ),
        // `csrsi sstatus, 2`, `wfi`, `j` back.
        ("the wait's opening", vec![W(0x1001_6073)]),
        ("the wait's wfi", vec![L("wfi"), W(0x1050_0073)]),
        ("the wait's jump", vec![J("wfi")]),
        // The routine between two pieces, at 0x400: `csrci sstatus, 2` first.
        ("afresh's closing", vec![Org(0x400), W(0x1001_7073)]),
        ("afresh's trap address", TRAP_STOP_ITEMS.to_vec()),
        ("afresh's word", WORD_ITEMS.to_vec()),
        ("afresh's forgetting", vec![W(0x1200_0073)]),
        ("afresh's list", LIST_ITEMS.to_vec()),
        ("afresh's zeros", zeros(&[A0, A1, A2])),
        ("afresh's stack", STACK_ITEMS.to_vec()),
        // `call at_afresh`, at 0x1c00; `j trap_stop`.
        ("afresh's call", vec![Call(0x1C00)]),
        ("afresh's jump", vec![J("trap stop")]),
        // The way into user mode, at 0x500: `csrci sstatus, 2` first.
        ("the way in's closing", vec![Org(0x500), W(0x1001_7073)]),
        ("the way in's trap address", TRAP_STOP_ITEMS.to_vec()),
        ("the way in's word", WORD_ITEMS.to_vec()),
        ("the way in's forgetting", vec![W(0x1200_0073)]),
        ("the way in's list", LIST_ITEMS.to_vec()),
        // `csrw sstatus, a1`, `csrw hstatus, a6`, `csrw scounteren, a2`,
        // `csrw senvcfg, a3`, `csrw sepc, a4`.
        ("the way in's status", vec![W(0x1005_9073)]),
        ("the way in's hstatus", vec![W(0x6008_1073)]),
        (
            "the way in's registers",
            vec![W(0x1066_1073), W(0x10A6_9073), W(0x1417_1073)],
        ),
        // `li t0, 0x802a0ff8`, `sc.d zero, zero, (t0)`.
        (
            "the way in's reservation",
            vec![
                W(0x1005_42B7),
                W(0x1FF2_8293),
                W(0x0032_9293),
                W(0x1802_B02F),
            ],
        ),
        // `mv sp, a5`.
        ("the way in's stack", vec![W(0x0007_8113)]),
        // `sfence.vma`, `csrw satp, a0`, `sfence.vma`, `fence.i`.
        (
            "the way in's table",
            vec![W(0x1200_0073), W(0x1805_1073), W(0x1200_0073)],
        ),
        ("the way in's fence.i", vec![W(0x0000_100F)]),
        ("the way in's trap address last", ORDINARY_ITEMS.to_vec()),
        ("the way in's zeros", zeros(&[])),
        ("the way in's sret", vec![W(0x1020_0073)]),
        // The opening, at 0x700: the ordinary trap address, `csrsi sstatus, 2`, `ret`.
        (
            "the opening's trap address",
            [&[Org(0x700)][..], &ORDINARY_ITEMS].concat(),
        ),
        (
            "the opening's opening",
            vec![W(0x1001_6073), W(0x0000_8067)],
        ),
        // The closing, at 0x740: `csrci sstatus, 2`, the stop's address, `ret`.
        ("the closing's closing", vec![Org(0x740), W(0x1001_7073)]),
        ("the closing's trap address", TRAP_STOP_ITEMS.to_vec()),
        ("the closing's return", vec![W(0x0000_8067)]),
        // The place of the call that writes a line, at 0x780: in H1's kernel, a stop.
        ("the line's stop", [&[Org(0x780)][..], &STOP_ITEMS].concat()),
        // The timer's, at 0x7c0: `li a7, 0x54494d45` ("TIME"); `li a6, 0`; `ecall`; `ret`.
        (
            "the timer's extension",
            vec![Org(0x7C0), W(0x5449_58B7), W(0xD458_8893)],
        ),
        ("the timer's function", vec![W(0x0000_0813)]),
        ("the timer's call", vec![W(0x0000_0073), W(0x0000_8067)]),
        // The place of the end of the run, at 0x800: in H1's kernel, a stop.
        ("the end's stop", [&[Org(0x800)][..], &STOP_ITEMS].concat()),
        // The silent stop, at 0x840: `mv t3, a0`, `mv t4, a1`, `mv t5, a2`, `mv t6, a3`, then
        // a stop's closing and its wait for ever.
        (
            "the silent stop's four registers",
            vec![
                Org(0x840),
                W(0x0005_0E13),
                W(0x0005_8E93),
                W(0x0006_0F13),
                W(0x0006_8F93),
            ],
        ),
        ("the silent stop's wait", STOP_ITEMS.to_vec()),
        // The place of the call that reads what was typed, at 0x880: in H1's kernel, a stop.
        ("the read's stop", [&[Org(0x880)][..], &STOP_ITEMS].concat()),
    ]
}

/// The read's call of the firmware as H0's kernel holds it at 0x880: `li a7, 0x4442434e`
/// ("DBCN"), by `lui` and `addi`; `li a6, 1`, the debug console's read; `li a2, 0`;
/// `ecall`; `ret`.
fn read_items() -> Vec<Item> {
    vec![
        Org(0x880),
        W(0x4442_48B7),
        W(0x34E8_8893),
        W(0x0010_0813),
        W(0x0000_0613),
        W(0x0000_0073),
        W(0x0000_8067),
    ]
}

/// The line's call of the firmware as H0's kernel holds it at 0x780: `li a7, 0x4442434e`
/// ("DBCN"), by `lui` and `addi`; `li a6, 0`; `li a2, 0`; `ecall`; `ret`.
fn line_pieces() -> Vec<(&'static str, Vec<Item>)> {
    vec![
        (
            "the line's extension",
            vec![Org(0x780), W(0x4442_48B7), W(0x34E8_8893)],
        ),
        ("the line's function", vec![W(0x0000_0813)]),
        ("the line's high word", vec![W(0x0000_0613)]),
        ("the line's call", vec![W(0x0000_0073), W(0x0000_8067)]),
    ]
}

/// H1's numbers as the device's hart's kernel would have them: the calls that write to the
/// console, end the run and read what was typed in place of the three stops.
fn as_device() -> Handed {
    Handed {
        device: Device::Calls,
        ..handed(Hart::H1)
    }
}

/// H1's page as the device's hart's kernel would hold it, each piece named in `each` in
/// place of its own and those named in `left_out` left out: the line's call at 0x780, the
/// end of the run's at 0x800 and the read's at 0x880, in place of the three stops.
fn device(each: &[(&str, Vec<Item>)], left_out: &[&str]) -> [u8; READ] {
    let mut all = pieces();
    let at = all
        .iter()
        .position(|(piece, _)| *piece == "the line's stop")
        .unwrap();
    all.splice(at..=at, line_pieces());
    let end = all
        .iter_mut()
        .find(|(piece, _)| *piece == "the end's stop")
        .unwrap();
    end.1 = shut_down_items();
    let read = all
        .iter_mut()
        .find(|(piece, _)| *piece == "the read's stop")
        .unwrap();
    read.1 = read_items();
    for (name, items) in each {
        let piece = all.iter_mut().find(|(piece, _)| piece == name).unwrap();
        piece.1 = items.clone();
    }
    for name in left_out {
        let before = all.len();
        all.retain(|(piece, _)| piece != name);
        assert_eq!(all.len(), before - 1, "{name}");
    }
    assemble(&all)
}

/// What the reader finds in `bytes`, read with H1's numbers as the device's hart's kernel
/// would have them.
fn as_the_device(bytes: &[u8; READ]) -> Result<(), Unlike> {
    read(bytes, &as_device(), Hypervisor::Present)
}

/// The end of the run as H0's kernel holds it at 0x800: `li a7, 0x53525354` ("SRST");
/// `li a6, 0`; `li a0, 0`, a shutdown; `li a1, 0`, no reason; `ecall`; `ret`.
fn shut_down_items() -> Vec<Item> {
    vec![
        Org(0x800),
        W(0x5352_58B7),
        W(0x3548_8893),
        W(0x0000_0813),
        W(0x0000_0513),
        W(0x0000_0593),
        W(0x0000_0073),
        W(0x0000_8067),
    ]
}

/// `bne rs1, rs2` to `offset` bytes away, as the B form lays it.
fn bne(rs1: u32, rs2: u32, offset: i64) -> u32 {
    let imm = u32::try_from(offset.cast_unsigned() & 0x1FFF).unwrap();
    ((imm >> 12) & 1) << 31
        | ((imm >> 5) & 0x3F) << 25
        | rs2 << 20
        | rs1 << 15
        | 1 << 12
        | ((imm >> 1) & 0xF) << 8
        | ((imm >> 11) & 1) << 7
        | 0x63
}

/// `jal rd` to `offset` bytes away, as the J form lays it.
fn jal(rd: u32, offset: i64) -> u32 {
    let imm = u32::try_from(offset.cast_unsigned() & 0x1F_FFFF).unwrap();
    ((imm >> 20) & 1) << 31
        | ((imm >> 1) & 0x3FF) << 21
        | ((imm >> 11) & 1) << 20
        | ((imm >> 12) & 0xFF) << 12
        | rd << 7
        | 0x6F
}

/// `auipc rd` and the instruction after it, `opcode` with three bits zero, `rd` from `rd`,
/// to `offset` bytes away: the high twenty bits rounded, and the low twelve signed.
fn pair(rd: u32, opcode: u32, offset: i64) -> [u32; 2] {
    let upper = (offset + 0x800) >> 12;
    let lower = offset - (upper << 12);
    let upper = u32::try_from(upper & 0xF_FFFF).unwrap();
    let lower = u32::try_from(lower & 0xFFF).unwrap();
    [
        upper << 12 | rd << 7 | 0x17,
        lower << 20 | rd << 15 | rd << 7 | opcode,
    ]
}

/// How many bytes an item lays, but `.org`.
fn len(item: Item) -> usize {
    match item {
        W(_) | Bne(..) | J(_) | Out(_) => 4,
        Call(_) => 8,
        H(_) => 2,
        D(_) => 8,
        Org(_) | L(_) => 0,
    }
}

/// The bytes `pieces` lay, as the assembler would: each label where it falls, each branch,
/// jump, call and address to its label or distance, zeros to each `.org`, and zeros to the
/// end of the page.
fn assemble(pieces: &[(&'static str, Vec<Item>)]) -> [u8; READ] {
    let items: Vec<Item> = pieces.iter().flat_map(|(_, items)| items.clone()).collect();
    let mut labels: Vec<(&str, usize)> = Vec::new();
    let mut at = 0;
    for item in &items {
        match *item {
            L(name) => labels.push((name, at)),
            Org(to) => at = to,
            other => at += len(other),
        }
    }
    let label = |name: &str| {
        let at = labels.iter().find(|(label, _)| *label == name).unwrap().1;
        i64::try_from(at).unwrap()
    };
    let mut bytes = [0; READ];
    let mut at = 0;
    for item in items {
        let here = i64::try_from(at).unwrap();
        let laid: Vec<u8> = match item {
            W(word) => word.to_le_bytes().to_vec(),
            H(half) => half.to_le_bytes().to_vec(),
            D(word) => word.to_le_bytes().to_vec(),
            Bne(rs1, rs2, to) => bne(rs1, rs2, label(to) - here).to_le_bytes().to_vec(),
            J(to) => jal(0, label(to) - here).to_le_bytes().to_vec(),
            Out(to) => jal(0, to - here).to_le_bytes().to_vec(),
            Call(to) => pair(1, 0x67, to - here)
                .iter()
                .flat_map(|word| word.to_le_bytes())
                .collect(),
            Org(to) => {
                assert!(to >= at, "an .org back from {at:#x} to {to:#x}");
                at = to;
                Vec::new()
            }
            L(_) => Vec::new(),
        };
        bytes[at..at + laid.len()].copy_from_slice(&laid);
        at += laid.len();
    }
    bytes
}

/// H1's page with the piece `name` left out.
fn without(name: &str) -> [u8; READ] {
    let mut all = pieces();
    let before = all.len();
    all.retain(|(piece, _)| *piece != name);
    assert_eq!(all.len(), before - 1, "{name}");
    assemble(&all)
}

/// H1's page with each piece named in place of its own.
fn with_all(each: &[(&str, Vec<Item>)]) -> [u8; READ] {
    let mut all = pieces();
    for (name, items) in each {
        let piece = all.iter_mut().find(|(piece, _)| piece == name).unwrap();
        piece.1 = items.clone();
    }
    assemble(&all)
}

/// H1's page with the piece `name` in place of its own, `items`.
fn with(name: &str, items: Vec<Item>) -> [u8; READ] {
    with_all(&[(name, items)])
}

/// H1's page with `items` just after the piece `name`.
fn after(name: &str, items: Vec<Item>) -> [u8; READ] {
    let mut all = pieces();
    let at = all.iter().position(|(piece, _)| *piece == name).unwrap();
    all.insert(at + 1, ("inserted", items));
    assemble(&all)
}

/// H1's table's word, written out from `routine`'s tests; and H2's and H3's.
const WORD: u64 = 0x8000_0000_0008_02C4;
/// H2's table's word.
const H2_WORD: u64 = 0x8000_0000_0008_02D7;
/// H3's table's word.
const H3_WORD: u64 = 0x8000_0000_0008_02EA;

/// A finding: at `at`, in `part`, where `expected` should be, `found`.
fn unlike(at: usize, part: Part, expected: Is, found: Found) -> Result<(), Unlike> {
    Err(Unlike {
        at,
        part,
        expected,
        found,
    })
}

/// An instruction found, as the tests read it.
fn instruction(word: u32) -> Found {
    Found::Instruction(Instruction::of(word.to_le_bytes()))
}

/// `csrw csr, from`.
fn csrw(csr: Csr, from: Register) -> Instruction {
    Instruction::Csr {
        rd: Register::ZERO,
        csr,
        op: CsrOp::Write,
        source: Source::Register(from),
    }
}

/// `csrr rd, csr`.
fn csrr(rd: Register, csr: Csr) -> Instruction {
    Instruction::Csr {
        rd,
        csr,
        op: CsrOp::Set,
        source: Source::Register(Register::ZERO),
    }
}

/// A number the page builds in `rd`.
fn number(rd: Register, value: u64) -> Is {
    Is::Number { rd, value }
}

/// What a register holds after the instructions that set it.
fn set(rd: Register, value: u64) -> Found {
    Found::Set {
        rd,
        value: Some(value),
    }
}

const ONE: Part = Part::Act(Act::One);
const TWO: Part = Part::Act(Act::Two);
const THREE: Part = Part::Act(Act::Three);
const FOUR: Part = Part::Act(Act::Four);
const FIVE: Part = Part::Act(Act::Five);
const SIX: Part = Part::Act(Act::Six);
const SEVEN: Part = Part::Act(Act::Seven);
const EIGHT: Part = Part::Act(Act::Eight);
const NINE: Part = Part::Act(Act::Nine);

#[test]
fn the_description_of_h1_s_page_assembled_is_the_bytes_its_build_laid() {
    assert_eq!(assemble(&pieces()), kept());
}

#[test]
fn h1_s_page_as_built_is_the_page_as_designed_with_h1_s_numbers() {
    assert_eq!(h1(&kept()), Ok(()));
}

#[test]
fn a_kernel_built_with_another_hart_s_numbers_is_found_at_its_first_number() {
    for (hart, number) in [(Hart::H0, 0), (Hart::H2, 2), (Hart::H3, 3)] {
        assert_eq!(
            read(&kept(), &handed(hart), Hypervisor::Present),
            unlike(
                0x24,
                THREE,
                Is::Number {
                    rd: Register::T0,
                    value: number
                },
                set(Register::T0, 1)
            ),
            "{hart:?}"
        );
    }
}

// Brief 53's changes to H1's built routine that passed the reader, or were never read.

#[test]
fn change_11_act_3_failing_to_the_stop_after_the_write_is_found() {
    assert_eq!(
        h1(&with("act 3's comparison", vec![Bne(A0, T0, "after")])),
        unlike(
            0x28,
            THREE,
            Is::Bne {
                rs1: Register::A0,
                rs2: Register::T0,
                to: 0x94
            },
            Found::Instruction(Instruction::Bne {
                rs1: Register::A0,
                rs2: Register::T0,
                offset: 0x58
            })
        )
    );
}

#[test]
fn changes_19_and_20_the_last_jump_into_the_entry_or_to_the_wait_are_found() {
    for (to, offset) in [(0x204, 0xA4), (0x380, 0x220)] {
        assert_eq!(
            h1(&with("act 9's jump", vec![Out(to)])),
            unlike(
                0x160,
                NINE,
                Is::Jump { to: 0x1000 },
                Found::Instruction(Instruction::Jal {
                    rd: Register::ZERO,
                    offset
                })
            ),
            "{to:#x}"
        );
    }
}

#[test]
fn change_23_one_more_stop_after_the_last_is_found() {
    assert_eq!(
        h1(&after("the stop of act 7", STOP_ITEMS.to_vec())),
        unlike(
            0x1B4,
            Part::Between,
            Is::Zeros { to: 0x200 },
            Found::Byte(0x73)
        )
    );
}

#[test]
fn changes_28_and_29_a_read_of_a_register_the_machine_lacks_or_the_stack_pointer_written_early_are_found(
) {
    // `csrrs t1, 0x5c0, zero`, and `addi sp, zero, 0`, each at 0x44 with the jump after it.
    for word in [0x5C00_2373, 0x0000_0113] {
        assert_eq!(
            h1(&patched(0x44, &[word, jal(0, 0x7C - 0x48)])),
            unlike(0x44, FIVE, Is::Jump { to: 0x7C }, instruction(word)),
            "{word:#x}"
        );
    }
}

#[test]
fn change_31_act_7_failing_to_the_stop_of_act_6_is_found() {
    let to_6 = with(
        "act 7",
        vec![
            L("7's start"),
            W(0x1800_22F3),
            W(0xFFF0_0337),
            W(0xA773_0313),
            W(0x0013_5313),
            W(0xFFF3_4313),
            Bne(T0, T1, "6"),
        ],
    );
    assert_eq!(
        h1(&to_6),
        unlike(
            0x10C,
            SEVEN,
            Is::Bne {
                rs1: Register::T0,
                rs2: Register::T1,
                to: 0x1A0
            },
            Found::Instruction(Instruction::Bne {
                rs1: Register::T0,
                rs2: Register::T1,
                offset: 0x74
            })
        )
    );
}

#[test]
fn changes_44_to_47_an_instruction_of_an_entry_the_wait_or_an_opening_made_a_nop_are_found() {
    let t0 = Register::T0;
    for (at, part, expected) in [
        (0x200, Part::Entry, csrr(Register::A0, Csr::SSTATUS)),
        (0x224, Part::Entry, csrw(Csr::SATP, t0)),
        (0x210, Part::Entry, csrw(Csr::STVEC, t0)),
        (0x38C, Part::Wait, csrw(Csr::STVEC, t0)),
        (0x410, Part::Afresh, csrw(Csr::STVEC, t0)),
        (0x424, Part::Afresh, csrw(Csr::SATP, t0)),
        (0x510, Part::WayIn, csrw(Csr::STVEC, t0)),
        (0x524, Part::WayIn, csrw(Csr::SATP, t0)),
        (0x584, Part::WayIn, csrw(Csr::SATP, Register::A0)),
        (0x59C, Part::WayIn, csrw(Csr::STVEC, t0)),
        (0x70C, Part::Open, csrw(Csr::STVEC, t0)),
        (0x750, Part::Close, csrw(Csr::STVEC, t0)),
    ] {
        assert_eq!(
            h1(&patched(at, &[NOP])),
            unlike(at, part, Is::Instruction(expected), instruction(NOP)),
            "{at:#x}"
        );
    }
}

#[test]
fn an_entry_that_writes_another_kernel_s_table_s_word_is_found() {
    // H3's word, by the assembler's `lui` and `addi` of H3's build at 0x214.
    assert_eq!(
        h1(&patched(0x214, &[0xFFF0_02B7, 0xA2B2_8293])),
        unlike(
            0x214,
            Part::Entry,
            number(Register::T0, WORD),
            set(Register::T0, H3_WORD)
        )
    );
}

// Brief 53's breaks of the entry and the wait, made in the source, as the assembler lays them.

#[test]
fn k01_the_entry_that_does_not_write_its_table_s_word_is_found() {
    let words = with(
        "the entry's word",
        vec![
            W(0xFFF0_02B7),
            W(0xA772_8293),
            W(0x0012_D293),
            W(0xFFF2_C293),
        ],
    );
    assert_eq!(
        h1(&words),
        unlike(
            0x224,
            Part::Entry,
            Is::Instruction(csrw(Csr::SATP, Register::T0)),
            instruction(0x1200_0073)
        )
    );
}

#[test]
fn k02_the_entry_that_does_not_make_its_stop_the_trap_address_is_found() {
    // `li t0, 0x80200300` and no write: the next number runs on into it.
    let no_write = with(
        "the entry's trap address",
        vec![W(0x4010_0293), W(0x0152_9293), W(0x3002_8293)],
    );
    assert_eq!(
        h1(&no_write),
        unlike(
            0x204,
            Part::Entry,
            number(Register::T0, 0x8020_0300),
            set(Register::T0, WORD)
        )
    );
}

#[test]
fn k05_the_entry_that_does_not_set_the_stack_afresh_is_found() {
    // `li t1, 0x802a1000` for `li sp, 0x802a1000`.
    let t1 = with(
        "the entry's stack",
        vec![W(0x0008_0337), W(0x2A13_0313), W(0x00C3_1313)],
    );
    assert_eq!(
        h1(&t1),
        unlike(
            0x2CC,
            Part::Entry,
            number(Register::SP, 0x802A_1000),
            instruction(0x0008_0337)
        )
    );
}

#[test]
fn k06_and_k07_the_wait_that_does_not_make_the_entry_the_trap_address_or_opens_nothing_are_found() {
    let no_write = with(
        "the wait's trap address",
        vec![Org(0x380), W(0x4010_0293), W(0x0152_9293), W(0x2002_8293)],
    );
    assert_eq!(
        h1(&no_write),
        unlike(
            0x38C,
            Part::Wait,
            Is::Instruction(csrw(Csr::STVEC, Register::T0)),
            instruction(0x1001_6073)
        )
    );
    // `csrci sstatus, 2` for `csrsi sstatus, 2`.
    let closed = with("the wait's opening", vec![W(0x1001_7073)]);
    assert_eq!(
        h1(&closed),
        unlike(
            0x390,
            Part::Wait,
            Is::Instruction(Instruction::Csr {
                rd: Register::ZERO,
                csr: Csr::SSTATUS,
                op: CsrOp::Set,
                source: Source::Number(2)
            }),
            instruction(0x1001_7073)
        )
    );
}

#[test]
fn k11_the_entry_that_does_not_read_the_status_first_is_found() {
    // The trap address first, then `csrr a0, stvec`.
    let late = with_all(&[
        ("the entry's status", vec![Org(0x200)]),
        (
            "the entry's trap address",
            vec![
                W(0x4010_0293),
                W(0x0152_9293),
                W(0x3002_8293),
                W(0x1052_9073),
                W(0x1050_2573),
            ],
        ),
    ]);
    assert_eq!(
        h1(&late),
        unlike(
            0x200,
            Part::Entry,
            Is::Instruction(csrr(Register::A0, Csr::SSTATUS)),
            instruction(0x4010_0293)
        )
    );
}

#[test]
fn k12_and_k13_the_entry_s_and_the_wait_s_trap_addresses_moved_are_found() {
    // The entry writes itself, 0x80200200, and the wait four on, 0x80200204.
    let itself = with(
        "the entry's trap address",
        vec![
            W(0x4010_0293),
            W(0x0152_9293),
            W(0x2002_8293),
            W(0x1052_9073),
        ],
    );
    assert_eq!(
        h1(&itself),
        unlike(
            0x204,
            Part::Entry,
            number(Register::T0, 0x8020_0300),
            set(Register::T0, 0x8020_0200)
        )
    );
    let four_on = with(
        "the wait's trap address",
        vec![
            Org(0x380),
            W(0x4010_0293),
            W(0x0152_9293),
            W(0x2042_8293),
            W(0x1052_9073),
        ],
    );
    assert_eq!(
        h1(&four_on),
        unlike(
            0x380,
            Part::Wait,
            number(Register::T0, 0x8020_0200),
            set(Register::T0, 0x8020_0204)
        )
    );
}

#[test]
fn k14_the_entry_that_writes_the_next_kernel_s_table_s_word_is_found() {
    // H2's word, `{word} + 0x13`, as H2's build lays it.
    let next = with(
        "the entry's word",
        vec![
            W(0xFFF0_02B7),
            W(0xA512_8293),
            W(0x0012_D293),
            W(0xFFF2_C293),
            W(0x1802_9073),
        ],
    );
    assert_eq!(
        h1(&next),
        unlike(
            0x214,
            Part::Entry,
            number(Register::T0, WORD),
            set(Register::T0, H2_WORD)
        )
    );
}

// Brief 53's breaks of the reader's own code that nothing caught: B02, B03, B05 to B08, B10
// to B12, each now a change to the page the reader refuses.

#[test]
fn setting_bits_of_a_register_of_the_machine_s_is_found() {
    // `csrs sie, t0` after act 1.
    assert_eq!(
        h1(&after("act 1", vec![W(0x1042_A073)])),
        unlike(
            0x10,
            TWO,
            number(Register::T0, 0x2_0000_0000),
            instruction(0x1042_A073)
        )
    );
}

#[test]
fn a_comparison_that_goes_back_to_a_stop_is_found() {
    // Act 6's first comparison going back to the stop of act 3.
    let back = with("act 6's number", vec![W(0x0010_0293), Bne(A0, T0, "3")]);
    assert_eq!(
        h1(&back),
        unlike(
            0xC4,
            SIX,
            Is::Bne {
                rs1: Register::A0,
                rs2: Register::T0,
                to: 0x180
            },
            Found::Instruction(Instruction::Bne {
                rs1: Register::A0,
                rs2: Register::T0,
                offset: -0x30
            })
        )
    );
}

#[test]
fn a_read_of_a_register_of_the_machine_s_into_the_stack_pointer_is_found() {
    // `csrr sp, scause` after act 2.
    assert_eq!(
        h1(&after("act 2's hie", vec![W(0x1420_2173)])),
        unlike(
            0x24,
            THREE,
            number(Register::T0, 1),
            instruction(0x1420_2173)
        )
    );
}

#[test]
fn order_of_reads_and_writes_before_writes_alone_after_is_found() {
    // `fence rw, w`.
    assert_eq!(
        h1(&with("act 4's order", vec![W(0x0310_000F)])),
        unlike(
            0x2C,
            FOUR,
            Is::Instruction(Instruction::Fence { pred: 3, succ: 3 }),
            instruction(0x0310_000F)
        )
    );
}

#[test]
fn translations_forgotten_of_one_address_space_alone_are_found() {
    // `sfence.vma zero, t0`.
    assert_eq!(
        h1(&with("act 4's forgetting", vec![W(0x1250_0073)])),
        unlike(
            0x30,
            FOUR,
            Is::Instruction(Instruction::SfenceVma {
                rs1: Register::ZERO,
                rs2: Register::ZERO
            }),
            instruction(0x1250_0073)
        )
    );
}

#[test]
fn a_stop_that_runs_across_the_word_is_found() {
    // The stop of act 3 at 0xa0, running to 0xb4, and no word or complement after it.
    let across = with_all(&[
        (
            "the stop of act 3",
            [&[Org(0xA0), L("3")][..], &STOP_ITEMS].concat(),
        ),
        ("the word", vec![Org(0xC0)]),
    ]);
    assert_eq!(
        h1(&across),
        unlike(
            0x28,
            THREE,
            Is::Bne {
                rs1: Register::A0,
                rs2: Register::T0,
                to: 0x94
            },
            Found::Instruction(Instruction::Bne {
                rs1: Register::A0,
                rs2: Register::T0,
                offset: 0x78
            })
        )
    );
    // The same stop at 0x94, as it should be, and another running across 0xb0.
    let mut across = kept();
    across[0xA8..0xBC].copy_from_slice(&kept()[0x94..0xA8]);
    assert_eq!(
        h1(&across),
        unlike(
            0xA8,
            Part::Between,
            Is::Zeros { to: 0xB0 },
            Found::Byte(0x73)
        )
    );
}

#[test]
fn the_write_of_the_table_s_word_where_the_first_half_ends_is_found_there() {
    // No jump: `addi t0, t0, 0` from 0x44 to 0x80, the second distance, and the write
    // there, with no stop after it.
    let mut act_5 = vec![
        W(0xFFF0_02B7),
        W(0xA772_8293),
        W(0x0012_D293),
        W(0xFFF2_C293),
    ];
    act_5.extend([W(0x0002_8293); 15]);
    act_5.push(W(0x1802_9073));
    let late = with_all(&[("act 5", act_5), ("the stop after the write", vec![])]);
    assert_eq!(
        h1(&late),
        unlike(0x80, FIVE, Is::Jump { to: 0x7C }, instruction(0x1802_9073))
    );
}

#[test]
fn a_wait_among_the_acts_is_found() {
    // `wfi` after act 1.
    assert_eq!(
        h1(&after("act 1", vec![W(0x1050_0073)])),
        unlike(
            0x10,
            TWO,
            number(Register::T0, 0x2_0000_0000),
            instruction(0x1050_0073)
        )
    );
}

#[test]
fn the_complement_written_as_the_number_again_is_found() {
    assert_eq!(
        h1(&with("the word", vec![Org(0xB0), D(1), D(1), Org(0xC0)])),
        unlike(0xB8, Part::Complement, Is::Word(!1), Found::Word(1))
    );
}

// The routine's other changes, as the reader of the routine alone held them.

#[test]
fn the_comparisons_of_act_6_and_the_read_back_left_out_are_found() {
    assert_eq!(
        h1(&without("act 6's supervisor")),
        unlike(
            0xE8,
            SIX,
            Is::Instruction(csrr(Register::T0, Csr::SSTATUS)),
            instruction(0x1800_22F3)
        )
    );
    assert_eq!(
        h1(&without("act 6's number")),
        unlike(0xC0, SIX, number(Register::T0, 1), instruction(0x1420_22F3))
    );
    assert_eq!(
        h1(&without("act 7")),
        unlike(
            0xF8,
            SEVEN,
            Is::Instruction(csrr(Register::T0, Csr::SATP)),
            instruction(0x1200_0073)
        )
    );
}

#[test]
fn the_cause_not_written_over_is_found() {
    assert_eq!(
        h1(&without("act 8's cause")),
        unlike(
            0x114,
            EIGHT,
            Is::Instruction(csrw(Csr::SCAUSE, Register::ZERO)),
            instruction(0x4010_0293)
        )
    );
}

#[test]
fn a_load_a_store_or_an_atomic_is_found() {
    // `ld t0, 0(t0)` after the list, `sd t0, 0(t0)` after act 2, an atomic after act 1.
    assert_eq!(
        h1(&after("act 8's list", vec![W(0x0002_B283)])),
        unlike(
            0x154,
            NINE,
            number(Register::SP, 0x802A_1000),
            instruction(0x0002_B283)
        )
    );
    assert_eq!(
        h1(&after("act 2", vec![W(0x0052_B023)])),
        unlike(
            0x20,
            TWO,
            Is::Instruction(csrw(Csr::HIE, Register::ZERO)),
            instruction(0x0052_B023)
        )
    );
    assert_eq!(
        h1(&after("act 1", vec![W(0x0852_B2AF)])),
        unlike(
            0x10,
            TWO,
            number(Register::T0, 0x2_0000_0000),
            instruction(0x0852_B2AF)
        )
    );
}

#[test]
fn an_instruction_of_two_bytes_is_found() {
    // `c.li t0, 1` for act 3's `li t0, 1`.
    assert_eq!(
        h1(&with("act 3's number", vec![H(0x4285)])),
        unlike(
            0x24,
            THREE,
            number(Register::T0, 1),
            Found::Instruction(Instruction::Short(0x4285))
        )
    );
}

#[test]
fn order_not_asked_or_asked_of_more_is_found() {
    let order = Is::Instruction(Instruction::Fence { pred: 3, succ: 3 });
    assert_eq!(
        h1(&without("act 4's order")),
        unlike(0x2C, FOUR, order, instruction(0x1200_0073))
    );
    // `fence iorw, iorw`.
    assert_eq!(
        h1(&with("act 4's order", vec![W(0x0FF0_000F)])),
        unlike(0x2C, FOUR, order, instruction(0x0FF0_000F))
    );
}

#[test]
fn the_word_or_its_complement_not_as_they_should_be_is_found() {
    let mut zeroed = kept();
    zeroed[0xB0..0xC0].fill(0);
    assert_eq!(
        h1(&zeroed),
        unlike(0xB0, Part::Number, Is::Word(1), Found::Word(0))
    );
    let mut before = kept();
    before[0xB8..0xC0].fill(0);
    assert_eq!(
        h1(&before),
        unlike(0xB8, Part::Complement, Is::Word(!1), Found::Word(0))
    );
    assert_eq!(
        h1(&with("the word", vec![Org(0xB0), D(1), D(!2), Org(0xC0)])),
        unlike(0xB8, Part::Complement, Is::Word(!1), Found::Word(!2))
    );
    // The word eight bytes late.
    assert_eq!(
        h1(&with("the word", vec![Org(0xB8), D(1), Org(0xC0)])),
        unlike(0xB0, Part::Number, Is::Word(1), Found::Word(0))
    );
}

#[test]
fn an_image_written_as_an_elf_file_or_zeros_is_found_at_its_first_bytes() {
    let mut elf = [0; READ];
    elf[..16].copy_from_slice(b"\x7fELF\x02\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00");
    let trap = number(Register::T0, 0x8020_00C0);
    assert_eq!(h1(&elf), unlike(0, ONE, trap, instruction(0x464C_457F)));
    assert_eq!(
        h1(&[0; READ]),
        unlike(0, ONE, trap, Found::Instruction(Instruction::Short(0)))
    );
}

#[test]
fn a_stop_that_is_not_the_stop_is_found() {
    // The stop of act 6 without its wait.
    let no_wait = with(
        "the stop of act 6",
        vec![
            Org(0x180),
            L("6"),
            W(0x1001_7073),
            W(0x1040_1073),
            W(0x6040_1073),
            W(0xFFDF_F06F),
        ],
    );
    assert_eq!(
        h1(&no_wait),
        unlike(
            0x18C,
            Part::Stop(Stop::Act6),
            Is::Instruction(Instruction::Wfi),
            instruction(0xFFDF_F06F)
        )
    );
    // The stop of act 3 closing interrupts by another number: `csrci sstatus, 1`.
    let open = with(
        "the stop of act 3",
        [&[Org(0x94), L("3"), W(0x1000_F073)][..], &STOP_ITEMS[1..]].concat(),
    );
    assert_eq!(
        h1(&open),
        unlike(
            0x94,
            Part::Stop(Stop::Act3),
            Is::Instruction(Instruction::Csr {
                rd: Register::ZERO,
                csr: Csr::SSTATUS,
                op: CsrOp::Clear,
                source: Source::Number(2)
            }),
            instruction(0x1000_F073)
        )
    );
    // No stop after the write.
    assert_eq!(
        h1(&with(
            "the stop after the write",
            vec![L("after"), Org(0x94)]
        )),
        unlike(
            0x80,
            Part::Stop(Stop::AfterWrite),
            Is::Instruction(Instruction::Csr {
                rd: Register::ZERO,
                csr: Csr::SSTATUS,
                op: CsrOp::Clear,
                source: Source::Number(2)
            }),
            Found::Instruction(Instruction::Short(0))
        )
    );
}

#[test]
fn the_write_of_the_table_s_word_not_just_before_the_stop_after_it_is_found() {
    let early = with(
        "act 5",
        vec![
            W(0xFFF0_02B7),
            W(0xA772_8293),
            W(0x0012_D293),
            W(0xFFF2_C293),
            J("5"),
            Org(0x78),
            L("5"),
            W(0x1802_9073),
        ],
    );
    assert_eq!(
        h1(&early),
        unlike(
            0x44,
            FIVE,
            Is::Jump { to: 0x7C },
            Found::Instruction(Instruction::Jal {
                rd: Register::ZERO,
                offset: 0x34
            })
        )
    );
}

#[test]
fn the_stack_set_to_another_top_or_not_at_all_is_found() {
    // `addi sp, sp, 672` for 673: a page low.
    let low = with(
        "act 9's stack",
        vec![W(0x0008_0137), W(0x2A01_0113), W(0x00C1_1113)],
    );
    let top = number(Register::SP, 0x802A_1000);
    assert_eq!(
        h1(&low),
        unlike(0x154, NINE, top, set(Register::SP, 0x802A_0000))
    );
    assert_eq!(
        h1(&without("act 9's stack")),
        unlike(
            0x154,
            NINE,
            top,
            Found::Instruction(Instruction::Jal {
                rd: Register::ZERO,
                offset: 0xEAC
            })
        )
    );
}

#[test]
fn a_call_or_a_jump_through_a_register_or_elsewhere_is_found() {
    // `jal ra, begun`: a call.
    assert_eq!(
        h1(&with("act 9's jump", vec![W(jal(1, 0x1000 - 0x160))])),
        unlike(
            0x160,
            NINE,
            Is::Jump { to: 0x1000 },
            Found::Instruction(Instruction::Jal {
                rd: Register::RA,
                offset: 0xEA0
            })
        )
    );
    // `jalr zero, 0(t0)` after act 1.
    assert_eq!(
        h1(&after("act 1", vec![W(0x0002_8067)])),
        unlike(
            0x10,
            TWO,
            number(Register::T0, 0x2_0000_0000),
            instruction(0x0002_8067)
        )
    );
    // The entry's call to where `begun` lies, and back into the routine.
    assert_eq!(
        h1(&with("the entry's call", vec![Call(0x1000)])),
        unlike(
            0x2DC,
            Part::Entry,
            Is::Call { to: 0x1800 },
            Found::Instruction(Instruction::Jalr {
                rd: Register::RA,
                rs1: Register::RA,
                offset: -0x2D8
            })
        )
    );
    assert_eq!(
        h1(&with("act 9's jump", vec![Out(0)])),
        unlike(
            0x160,
            NINE,
            Is::Jump { to: 0x1000 },
            Found::Instruction(Instruction::Jal {
                rd: Register::ZERO,
                offset: -0x160
            })
        )
    );
}

#[test]
fn acts_out_of_order_or_another_register_written_are_found() {
    // Act 4 before act 3.
    let mut swapped = pieces();
    let order = swapped.remove(5);
    let forget = swapped.remove(5);
    swapped.insert(3, forget);
    swapped.insert(3, order);
    assert_eq!(
        h1(&assemble(&swapped)),
        unlike(
            0x24,
            THREE,
            number(Register::T0, 1),
            instruction(0x0330_000F)
        )
    );
    // `li a0, 1` before act 3: the number handed written over.
    assert_eq!(
        h1(&after("act 2's hie", vec![W(0x0010_0513)])),
        unlike(
            0x24,
            THREE,
            number(Register::T0, 1),
            instruction(0x0010_0513)
        )
    );
    // `beq` for act 3's `bne`; `bne t0, a0` for `bne a0, t0`.
    let act_3 = Is::Bne {
        rs1: Register::A0,
        rs2: Register::T0,
        to: 0x94,
    };
    assert_eq!(
        h1(&with("act 3's comparison", vec![W(0x0055_0463)])),
        unlike(0x28, THREE, act_3, instruction(0x0055_0463))
    );
    assert_eq!(
        h1(&with("act 3's comparison", vec![Bne(T0, A0, "3")])),
        unlike(0x28, THREE, act_3, instruction(bne(T0, A0, 0x6C)))
    );
    // Act 1's trap address eight bytes on.
    assert_eq!(
        h1(&with(
            "act 1",
            vec![
                W(0x4010_0293),
                W(0x0152_9293),
                W(0x0C82_8293),
                W(0x1052_9073)
            ]
        )),
        unlike(
            0,
            ONE,
            number(Register::T0, 0x8020_00C0),
            set(Register::T0, 0x8020_00C8)
        )
    );
}

#[test]
fn a_number_built_from_another_register_is_found() {
    // `addi t0, a0, 1` for `li t0, 1`: the number handed, and not a number alone.
    assert_eq!(
        h1(&with("act 3's number", vec![W(0x0015_0293)])),
        unlike(
            0x24,
            THREE,
            number(Register::T0, 1),
            instruction(0x0015_0293)
        )
    );
    // `addi t0, t0, 1` for `li t0, 1`: what t0 held before, which is not known.
    assert_eq!(
        h1(&with("act 3's number", vec![W(0x0012_8293)])),
        unlike(
            0x24,
            THREE,
            number(Register::T0, 1),
            Found::Set {
                rd: Register::T0,
                value: None
            }
        )
    );
}

#[test]
fn a_write_of_a_guest_s_register_is_held_where_the_machine_has_them_and_refused_where_not() {
    assert_eq!(
        h1(&without("act 2's hie")),
        unlike(
            0x20,
            TWO,
            Is::Instruction(csrw(Csr::HIE, Register::ZERO)),
            instruction(0x0010_0293)
        )
    );
    assert_eq!(
        read(&kept(), &handed(Hart::H1), Hypervisor::Absent),
        unlike(
            0x20,
            THREE,
            number(Register::T0, 1),
            instruction(0x6040_1073)
        )
    );
}

#[test]
fn every_other_byte_of_the_page_is_zero() {
    for (at, part, to) in [
        (0x50, FIVE, 0x7C),
        (0x1F0, Part::Between, 0x200),
        (0x2F0, Part::Between, 0x300),
        (0x37C, Part::Between, 0x380),
        (0x3AC, Part::Between, 0x400),
        (0x4F0, Part::Between, 0x500),
        (0x6F0, Part::Between, 0x700),
        (0x73C, Part::Between, 0x740),
        (0x77C, Part::Between, 0x780),
        (0x7BC, Part::Between, 0x7C0),
        (0x7F0, Part::Between, 0x800),
        (0x820, Part::Between, 0x840),
        (0x83C, Part::Between, 0x840),
        (0x864, Part::Between, 0x880),
        (0x87C, Part::Between, 0x880),
        (0x8A0, Part::Between, 0x1000),
        (0xFFF, Part::Between, 0x1000),
    ] {
        let mut spoilt = kept();
        spoilt[at] = 0x13;
        assert_eq!(
            h1(&spoilt),
            unlike(at, part, Is::Zeros { to }, Found::Byte(0x13)),
            "{at:#x}"
        );
    }
}

#[test]
fn each_finding_is_said_in_one_line() {
    let mut text = String::new();
    for finding in [
        Unlike {
            at: 0x28,
            part: THREE,
            expected: Is::Bne {
                rs1: Register::A0,
                rs2: Register::T0,
                to: 0x94,
            },
            found: Found::Instruction(Instruction::Bne {
                rs1: Register::A0,
                rs2: Register::T0,
                offset: 0x58,
            }),
        },
        Unlike {
            at: 0x214,
            part: Part::Entry,
            expected: number(Register::T0, WORD),
            found: set(Register::T0, H2_WORD),
        },
        Unlike {
            at: 0x284,
            part: Part::Entry,
            expected: Is::Call { to: 0x1800 },
            found: Found::Instruction(Instruction::Auipc {
                rd: Register::RA,
                offset: 0,
            }),
        },
        Unlike {
            at: 0x1B4,
            part: Part::Between,
            expected: Is::Zeros { to: 0x200 },
            found: Found::Byte(0x73),
        },
        Unlike {
            at: 0xB8,
            part: Part::Complement,
            expected: Is::Word(!1),
            found: Found::Word(1),
        },
        Unlike {
            at: 0x39C,
            part: Part::Wait,
            expected: Is::Instruction(csrw(Csr::STVEC, Register::T0)),
            found: Found::Instruction(Instruction::Set {
                rd: Register::ZERO,
                how: Set::AddNumber(Register::ZERO, 0),
            }),
        },
    ] {
        writeln!(text, "{finding}").unwrap();
    }
    assert_eq!(
        text,
        "at 0x28, in act 3, where bne a0, t0, to 0x94 should be, bne a0, t0, to 0x80\n\
         at 0x214, in the ordinary trap entry, where t0 set to 0x80000000000802c4 from \
         numbers and itself alone should be, t0 set to 0x80000000000802d7\n\
         at 0x284, in the ordinary trap entry, where a call of 0x1800, by auipc ra and jalr \
         ra should be, auipc ra, 0x0\n\
         at 0x1b4, in what lies between the parts, where zeros to 0x200 should be, the byte \
         0x73\n\
         at 0xb8, in its complement, where the word 0xfffffffffffffffe should be, the word \
         0x1\n\
         at 0x39c, in the wait, where csrrw zero, stvec, t0 should be, addi zero, zero, 0\n"
    );
}

// The calls of the firmware (`records/briefs/63`, decided 3): each a routine at its place,
// its numbers set by its own instructions; and at the places of the call that writes, of
// the end of the run and of the call that reads, a stop in H1's kernel and the call itself
// in H0's alone, the device's hart's (`records/briefs/101`, decided 2;
// `records/briefs/113`).

#[test]
fn a_call_of_the_firmware_with_another_extension_or_function_is_found() {
    assert_eq!(as_the_device(&device(&[], &[])), Ok(()));
    // `li a7` of "DBCO" for "DBCN": the line's extension one more.
    assert_eq!(
        as_the_device(&device(
            &[(
                "the line's extension",
                vec![Org(0x780), W(0x4442_48B7), W(0x34F8_8893)]
            )],
            &[]
        )),
        unlike(
            0x780,
            Part::Line,
            number(Register::A7, 0x4442_434E),
            set(Register::A7, 0x4442_434F)
        )
    );
    // `li a6, 1` for `li a6, 0`: the timer's function one more.
    assert_eq!(
        h1(&with("the timer's function", vec![W(0x0010_0813)])),
        unlike(
            0x7C8,
            Part::Timer,
            number(Register::A6, 0),
            set(Register::A6, 1)
        )
    );
}

#[test]
fn a_line_whose_routine_does_not_write_the_address_s_high_word_itself_is_found() {
    assert_eq!(
        as_the_device(&device(&[], &["the line's high word"])),
        unlike(
            0x78C,
            Part::Line,
            number(Register::A2, 0),
            instruction(0x0000_0073)
        )
    );
}

#[test]
fn a_routine_that_does_not_call_the_firmware_or_does_not_come_back_is_found() {
    // The timer's `ecall` made a `nop`.
    assert_eq!(
        h1(&with("the timer's call", vec![W(NOP), W(0x0000_8067)])),
        unlike(
            0x7CC,
            Part::Timer,
            Is::Instruction(Instruction::Ecall),
            instruction(NOP)
        )
    );
    // The line's `ret` made a jump back to its start, at 0x780.
    let again = device(
        &[
            (
                "the line's extension",
                vec![Org(0x780), L("line"), W(0x4442_48B7), W(0x34E8_8893)],
            ),
            ("the line's call", vec![W(0x0000_0073), J("line")]),
        ],
        &[],
    );
    assert_eq!(
        as_the_device(&again),
        unlike(
            0x794,
            Part::Line,
            Is::Instruction(Instruction::Jalr {
                rd: Register::ZERO,
                rs1: Register::RA,
                offset: 0
            }),
            Found::Instruction(Instruction::Jal {
                rd: Register::ZERO,
                offset: -0x14
            })
        )
    );
}

#[test]
fn h1_s_kernel_with_the_end_of_the_run_in_place_of_its_stop_is_found() {
    assert_eq!(
        h1(&with("the end's stop", shut_down_items())),
        unlike(
            0x800,
            Part::End,
            Is::Instruction(Instruction::Csr {
                rd: Register::ZERO,
                csr: Csr::SSTATUS,
                op: CsrOp::Clear,
                source: Source::Number(2)
            }),
            instruction(0x5352_58B7)
        )
    );
}

#[test]
fn h1_s_kernel_with_the_call_that_writes_in_place_of_its_stop_is_found() {
    let mut all = pieces();
    let at = all
        .iter()
        .position(|(piece, _)| *piece == "the line's stop")
        .unwrap();
    all.splice(at..=at, line_pieces());
    assert_eq!(
        h1(&assemble(&all)),
        unlike(
            0x780,
            Part::Line,
            Is::Instruction(Instruction::Csr {
                rd: Register::ZERO,
                csr: Csr::SSTATUS,
                op: CsrOp::Clear,
                source: Source::Number(2)
            }),
            instruction(0x4442_48B7)
        )
    );
}

/// The read's place (`records/briefs/113`): H1's kernel with the call that reads in place
/// of its stop is found at 0x880, the first step of the stop; and the device's hart's
/// kernel with a stop there, or with the read asking for the write's function, is found.
#[test]
fn the_read_s_place_holds_the_call_in_the_device_s_kernel_alone_and_a_stop_in_any_other() {
    let mut all = pieces();
    let at = all
        .iter()
        .position(|(piece, _)| *piece == "the read's stop")
        .unwrap();
    all[at].1 = read_items();
    assert_eq!(
        h1(&assemble(&all)),
        unlike(
            0x880,
            Part::Read,
            Is::Instruction(Instruction::Csr {
                rd: Register::ZERO,
                csr: Csr::SSTATUS,
                op: CsrOp::Clear,
                source: Source::Number(2)
            }),
            instruction(0x4442_48B7)
        )
    );
    assert_eq!(
        as_the_device(&device(
            &[("the read's stop", [&[Org(0x880)][..], &STOP_ITEMS].concat())],
            &[]
        )),
        unlike(
            0x880,
            Part::Read,
            number(Register::A7, 0x4442_434E),
            instruction(0x1001_7073)
        )
    );
    // `li a6, 0` for `li a6, 1`: the write's function at the read's place.
    let mut writes = read_items();
    writes[3] = W(0x0000_0813);
    assert_eq!(
        as_the_device(&device(&[("the read's stop", writes)], &[])),
        unlike(
            0x888,
            Part::Read,
            number(Register::A6, 1),
            set(Register::A6, 0)
        )
    );
}

#[test]
fn the_device_s_kernel_holds_its_two_calls_there_and_not_stops() {
    // H1's numbers as the device's hart's kernel would have them: its page with the call
    // that writes at 0x780 and the call of the end of the run at 0x800 passes, and with the
    // stops there it is found, at the first.
    assert_eq!(as_the_device(&device(&[], &[])), Ok(()));
    assert_eq!(
        as_the_device(&kept()),
        unlike(
            0x780,
            Part::Line,
            number(Register::A7, 0x4442_434E),
            instruction(0x1001_7073)
        )
    );
    assert_eq!(
        as_the_device(&device(
            &[("the end's stop", [&[Org(0x800)][..], &STOP_ITEMS].concat())],
            &[]
        )),
        unlike(
            0x800,
            Part::End,
            number(Register::A7, 0x5352_5354),
            instruction(0x1001_7073)
        )
    );
    // The call that asks for a reset of another type, `li a0, 1`, a cold reboot.
    let mut reboot = shut_down_items();
    reboot[4] = W(0x0010_0513);
    assert_eq!(
        as_the_device(&device(&[("the end's stop", reboot)], &[])),
        unlike(
            0x80C,
            Part::End,
            number(Register::A0, 0),
            set(Register::A0, 1)
        )
    );
}

// The breaks of the reader's own code that no test caught (`records/briefs/57-handback.md`,
// B05, B23, B25 and I05; `58-handback.md`, the reader no longer holding a part to its
// place): each test fails with its break and passes without.

/// B05: the word that says the number held by its low half alone.
#[test]
fn the_word_or_its_complement_changed_in_its_high_half_alone_is_found() {
    let mut high = kept();
    high[0xB4] = 1;
    assert_eq!(
        h1(&high),
        unlike(0xB0, Part::Number, Is::Word(1), Found::Word(1 | 1 << 32))
    );
    let mut high = kept();
    high[0xBF] = 0x7F;
    assert_eq!(
        h1(&high),
        unlike(
            0xB8,
            Part::Complement,
            Is::Word(!1),
            Found::Word(!1 & !(1 << 63))
        )
    );
}

/// B23: a number held but for its top bit. The table's word without its mode, its top bit,
/// built by `lui t0, 0x80` and `addiw t0, t0, 708`: 0x802c4.
#[test]
fn a_number_that_differs_in_its_top_bit_alone_is_found() {
    let without_its_mode = with(
        "act 5",
        vec![
            W(0x0008_02B7),
            W(0x2C42_829B),
            J("5"),
            Org(0x7C),
            L("5"),
            W(0x1802_9073),
        ],
    );
    assert_eq!(
        h1(&without_its_mode),
        unlike(
            0x34,
            FIVE,
            number(Register::T0, WORD),
            set(Register::T0, 0x8_02C4)
        )
    );
}

/// B25: a number step met by a set of another register. `li t0, 2` and then `li t1, 1`
/// where `li t0, 1` belongs: t1 holds the number, t0 does not.
#[test]
fn a_number_step_met_by_a_set_of_the_next_register_is_found() {
    assert_eq!(
        h1(&with(
            "act 3's number",
            vec![W(0x0020_0293), W(0x0010_0313)]
        )),
        unlike(0x24, THREE, number(Register::T0, 1), set(Register::T0, 2))
    );
}

/// I05: a number step that reads a second register: `and t0, t0, a0` after act 1's number,
/// which makes t0 depend on the number handed.
#[test]
fn a_number_step_that_reads_a_second_register_by_and_is_found() {
    assert_eq!(
        h1(&with(
            "act 1",
            vec![
                W(0x4010_0293),
                W(0x0152_9293),
                W(0x0C02_8293),
                W(0x00A2_F2B3),
                W(0x1052_9073),
            ],
        )),
        unlike(
            0xC,
            ONE,
            Is::Instruction(csrw(Csr::STVEC, Register::T0)),
            instruction(0x00A2_F2B3)
        )
    );
}

/// 58's break: the reader no longer holding a part to its place. No page as the assembler
/// lays this design reaches a step that must begin at a place where the step before did not
/// end, since the write before the stop after it ends just there; so the step is held alone.
#[test]
fn a_step_that_must_begin_at_its_place_and_does_not_is_found() {
    let step = Step {
        part: Part::Stop(Stop::AfterWrite),
        is: Is::At(0x80),
    };
    assert_eq!(one(&kept(), 0x80, step), Ok(0x80));
    for at in [0x7C, 0x84, 0] {
        assert_eq!(
            one(&kept(), at, step),
            unlike(at, Part::Stop(Stop::AfterWrite), Is::At(0x80), Found::Here).map(|()| at),
            "{at:#x}"
        );
    }
}

// Changes to the routine between two pieces, the way into user mode, the opening and the
// closing: each the page as the assembler would lay it with that change.

#[test]
fn a_way_into_user_mode_that_returns_there_with_the_entry_s_stop_the_trap_address_is_found() {
    assert_eq!(
        h1(&without("the way in's trap address last")),
        unlike(
            0x590,
            Part::WayIn,
            number(Register::T0, 0x8020_0200),
            instruction(0x0000_0093)
        )
    );
}

#[test]
fn a_way_into_user_mode_that_writes_the_user_s_table_before_its_own_word_is_found() {
    // `csrw satp, a0` where the kernel's own word is written.
    assert_eq!(
        h1(&with("the way in's word", vec![W(0x1805_1073)])),
        unlike(
            0x514,
            Part::WayIn,
            number(Register::T0, WORD),
            instruction(0x1805_1073)
        )
    );
}

#[test]
fn a_routine_between_two_pieces_that_writes_another_kernel_s_table_s_word_is_found() {
    // H2's word, by the `lui` and the `addi` of H2's build, at 0x414.
    assert_eq!(
        h1(&patched(0x414, &[0xFFF0_02B7, 0xA512_8293])),
        unlike(
            0x414,
            Part::Afresh,
            number(Register::T0, WORD),
            set(Register::T0, H2_WORD)
        )
    );
}

#[test]
fn a_routine_between_two_pieces_that_keeps_a_register_it_should_make_zero_is_found() {
    // `a3` kept: where `li a3, 0` should be, `li a4, 0`.
    assert_eq!(
        h1(&with("afresh's zeros", zeros(&[A0, A1, A2, 13]))),
        unlike(
            0x478,
            Part::Afresh,
            Is::Instruction(Instruction::Set {
                rd: Register::A3,
                how: Set::AddNumber(Register::ZERO, 0)
            }),
            instruction(0x0000_0713)
        )
    );
}

#[test]
fn the_entry_that_calls_where_the_routine_between_two_pieces_goes_is_found() {
    assert_eq!(
        h1(&with("the entry's call", vec![Call(0x1C00)])),
        unlike(
            0x2D8,
            Part::Entry,
            Is::Call { to: 0x1800 },
            Found::Instruction(Instruction::Auipc {
                rd: Register::RA,
                offset: 0x2000
            })
        )
    );
}

#[test]
fn an_opening_that_does_not_open_and_a_closing_that_makes_the_entry_the_trap_address_are_found() {
    assert_eq!(
        h1(&with("the opening's opening", vec![W(0x0000_8067)])),
        unlike(
            0x710,
            Part::Open,
            Is::Instruction(Instruction::Csr {
                rd: Register::ZERO,
                csr: Csr::SSTATUS,
                op: CsrOp::Set,
                source: Source::Number(2)
            }),
            instruction(0x0000_8067)
        )
    );
    assert_eq!(
        h1(&with("the closing's trap address", ORDINARY_ITEMS.to_vec())),
        unlike(
            0x744,
            Part::Close,
            number(Register::T0, 0x8020_0300),
            set(Register::T0, 0x8020_0200)
        )
    );
}

#[test]
fn a_return_to_user_mode_anywhere_else_in_the_page_is_found() {
    for at in [0x1B4, 0x2E4, 0x39C, 0x4DC, 0x61C, 0x718, 0x758, 0xFFC] {
        let mut returns = kept();
        returns[at..at + 4].copy_from_slice(&0x1020_0073_u32.to_le_bytes());
        assert!(
            matches!(h1(&returns), Err(Unlike { at: found, found: Found::Byte(0x73), .. }) if found == at),
            "{at:#x}"
        );
    }
}
