//! Where a hart is, from its program counter and its registers: each place written out here
//! from `hart_layout` and the first code page's design as `harts.md` and `edge.md` give them,
//! for QEMU's `virt` machine, which has the hypervisor's registers, so each stop closes three
//! registers before its `wfi`.

use super::*;
use sos_kernel::stop::Why;

/// Where every kernel is linked, as a register holds it.
const AT: u64 = 0x8020_0000;

/// A hart seen at `pc` as linked, its registers zero but `t3` to `t6`, which hold `four`.
fn seen(pc: u64, four: [u64; 4]) -> Seen {
    let mut registers = [0; GENERAL];
    registers[28..32].copy_from_slice(&four);
    Seen { pc, registers }
}

#[test]
fn a_hart_in_its_wait_for_the_edge_is_waiting() {
    for hart in Hart::ALL {
        for pc in [AT + 0x380, AT + 0x390, AT + 0x3FC] {
            assert_eq!(where_is(hart, &seen(pc, [0; 4])), Where::Waiting);
        }
    }
}

/// The silent stop's `wfi`, at 0x840 past its four copies and the closing's three, 0x85c,
/// and the jump back to it, 0x860: the four registers read back into the reason.
#[test]
fn a_hart_at_the_silent_stop_s_wait_has_stopped_with_its_four_registers_read_back() {
    let trap = silent::registers(&Why::Trap {
        cause: 13,
        at: 0x8020_5678,
        value: 0x4000_0000,
    })
    .four();
    for hart in Hart::ALL {
        for pc in [AT + 0x85C, AT + 0x860] {
            assert_eq!(
                where_is(hart, &seen(pc, trap)),
                Where::Silent {
                    four: [0x0601, 13, 0x8020_5678, 0x4000_0000],
                    kept: Some(Kept::Trap {
                        cause: 13,
                        at: 0x8020_5678,
                        value: 0x4000_0000
                    })
                },
                "{hart:?} {pc:#x}"
            );
        }
        // Registers that hold no reason are said as they are.
        assert_eq!(
            where_is(hart, &seen(AT + 0x85C, [0x0101, 7, 0, 0])),
            Where::Silent {
                four: [0x0101, 7, 0, 0],
                kept: None
            }
        );
        // On its way to the wait, the silent stop is running still.
        for pc in [AT + 0x840, AT + 0x850, AT + 0x858] {
            assert_eq!(where_is(hart, &seen(pc, trap)), Where::Running);
        }
    }
}

/// Each stop on no stack, at its `wfi` or the jump back: the routine's four, the entry's,
/// and in the kernels of H1, H2 and H3 the three at the places of the device's calls, the
/// write's at 0x780, the end of the run's at 0x800 and the read's at 0x880, each `wfi` 0xc
/// past its place (`records/briefs/113`).
#[test]
fn a_hart_at_a_stop_on_no_stack_has_stopped_there() {
    use sos_kernel::first_page::Stop;
    let every = [
        (0x8C, Part::Stop(Stop::AfterWrite)),
        (0xA0, Part::Stop(Stop::Act3)),
        (0x18C, Part::Stop(Stop::Act6)),
        (0x1AC, Part::Stop(Stop::Act7)),
        (0x30C, Part::Stop(Stop::Entry)),
    ];
    let device = [(0x78C, Part::Line), (0x80C, Part::End), (0x88C, Part::Read)];
    for hart in Hart::ALL {
        for (wfi, part) in every {
            for pc in [AT + wfi, AT + wfi + 4] {
                assert_eq!(where_is(hart, &seen(pc, [0; 4])), Where::NoStack(part));
            }
        }
        for (wfi, part) in device {
            let want = if hart == Hart::H0 {
                Where::Running
            } else {
                Where::NoStack(part)
            };
            for pc in [AT + wfi, AT + wfi + 4] {
                assert_eq!(where_is(hart, &seen(pc, [0; 4])), want, "{hart:?} {pc:#x}");
            }
        }
    }
}

/// A hart at the stop of boot's first code page, at its `wfi`, 0xfee past where every kernel
/// is linked, with the three closings before it, or at the jump back after it, has stopped
/// there: a hart whose kernel began, or went on, with translation off, and the hart that ran
/// boot, whose every stop ends there. In a kernel's own first code page those places hold
/// zeros, which no hart waits at. On its way to the wait, in the closings, it runs still.
#[test]
fn a_hart_at_the_stop_of_boot_s_first_code_page_has_stopped_there() {
    for hart in Hart::ALL {
        for pc in [AT + 0xFEE, AT + 0xFF2] {
            assert_eq!(
                where_is(hart, &seen(pc, [0; 4])),
                Where::BootPage,
                "{hart:?} {pc:#x}"
            );
        }
        for pc in [AT + 0xFE0, AT + 0xFE4, AT + 0xFEA] {
            assert_eq!(where_is(hart, &seen(pc, [0; 4])), Where::Running);
        }
    }
    let wait = seen(AT + 0x384, [0; 4]);
    assert!(still(&[wait, seen(AT + 0xFEE, [0; 4]), wait, wait]));
}

#[test]
fn a_hart_anywhere_else_is_running() {
    for pc in [
        0,
        AT - 4,
        AT,
        AT + 0x1000,
        AT + 0x200,
        AT + 0x7_FFFC,
        u64::MAX,
    ] {
        assert_eq!(where_is(Hart::H1, &seen(pc, [0; 4])), Where::Running);
    }
}

/// The machine is still where every hart waits for the edge or has stopped for good, and not
/// where one runs.
#[test]
fn the_machine_is_still_where_every_hart_waits_or_has_stopped() {
    let wait = seen(AT + 0x384, [0; 4]);
    let done = seen(AT + 0x85C, silent::registers(&Why::RefusedShutDown).four());
    let stop = seen(AT + 0x30C, [0; 4]);
    let running = seen(AT + 0x1000, [0; 4]);
    assert!(still(&[wait; 4]));
    assert!(still(&[wait, done, wait, stop]));
    assert!(still(&[done; 4]));
    assert!(!still(&[wait, wait, running, wait]));
    assert!(!still(&[running; 4]));
    // A shutdown the firmware refused is a stop of the kernel's own, read back as such.
    assert_eq!(
        silent::read(done.registers[28..32].try_into().unwrap()),
        Some(Kept::Bare(silent::Kind::RefusedShutDown))
    );
}
