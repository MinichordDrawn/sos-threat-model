//! The numbers a hart's kernel's routine is handed: every number the routine a hart begins
//! at uses, each worked out here, from `parts` and the data of which hart carries which,
//! and handed to the assembler as the kernel is compiled. `harts.md`, "The harts", how a
//! hart begins: the routine uses no stack, loads nothing and calls nothing, and every
//! number it uses is in its instructions.
//!
//! [`Handed::of`] gives a hart's kernel's numbers. It is a `const fn`, so each hart's
//! kernel works its own out where it is compiled, from the one thing its source says,
//! which hart it is: no build writes them, so none can hand a kernel another hart's.
//! Boot's build works them out again, on the host, to read each built kernel's first
//! code page against, by `built`. [`start`] says where a hart's kernel's routine begins in the
//! machine's memory, which boot asks the firmware to start that hart at, and the booting
//! hart goes to itself. A hart's kernel's line lies on its stack, which its table maps where every kernel's stack is linked; the
//! firmware reads it at its place in the machine's memory, which [`Handed::line_at`] works
//! out from where the stack lies.
//!
//! The list of registers every entry writes, which the routine writes at its act 8, is not
//! here: it is `at_entry`'s, and the machine's half writes it from there, in one place, for
//! every entry and for the routine.

use crate::at_entry;
use crate::cause::FETCH_PAGE_FAULT;
use crate::first_table::ENTERED;
use crate::first_table::{self, FromParts};
use crate::hart_layout::HartLayout;
use crate::harts::{Carriers, Number, CARRIERS};
use crate::registers::SPP;
use crate::satp;
use sos_parts::domain::Domain;
use sos_parts::input::DEVICE;
use sos_parts::page::{Holds, Page, KERNEL_STACK_PAGES, PAGE_LEN};
use sos_parts::page_table::{KERNEL_MIDDLE, ROOT};
use sos_parts::routine;
use sos_period::{IN, OUT};
use sos_types::Hart;

/// Every number one hart's kernel's routine uses, and where its stack lies, which its line
/// is handed to the firmware by. Each is a whole register's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handed {
    /// Act 1: the address traps come to, the place the routine goes on at, as linked.
    pub trap: u64,
    /// Act 2: the status, written whole, interrupts off.
    pub status: u64,
    /// Acts 3 and 6: the number of the machine's hart that carries this kernel's hart.
    pub number: u64,
    /// Acts 5 and 7: the word that makes this kernel's own page table the machine's.
    pub word: u64,
    /// Act 6: the cause of the fault that follows the write of the word: a fetch of a page
    /// the table does not map to run.
    pub cause: u64,
    /// Act 6: where the stop just after the write lies in the machine's memory, which is
    /// where the machine says the hart was at that fault.
    pub stop: u64,
    /// Act 6: the bit of the status that says the trap came from the supervisor.
    pub supervisor: u64,
    /// The ordinary trap address, the kernel's trap entry, as linked: what the wait, the
    /// opening and the way into user mode write, and, with `hart_layout::TRAP_STOP` past
    /// it, where the entry's stop on no stack lies, which act 8 and every entry write.
    pub ordinary: u64,
    /// Act 9: the top of the kernel's stack, as linked: where every kernel's stack is.
    pub top: u64,
    /// Where the kernel's stack's lowest byte lies in the machine's memory: its own pages.
    pub stack: u64,
    /// Where the kernel's middle table for the kernel's region lies in the machine's memory:
    /// what the first table of every user domain its hart enters points at, and what the
    /// entry the kernel expects there before it enters is made from (`harts.md`, "Before any
    /// user piece is entered").
    pub middle: u64,
    /// What lies at the places of the three calls of the firmware only the device's hart
    /// makes, the call that writes to the console, the end of the run and the call that
    /// reads what was typed, in the kernel's first code page: the calls in the device's
    /// hart's kernel, and stops in every other.
    pub device: Device,
}

/// What a kernel's first code page holds at the places of the three calls of the firmware
/// only the device's hart makes: the call that writes to the console, `hart_layout::LINE`,
/// the end of the run, `hart_layout::END`, and the call that reads what was typed,
/// `hart_layout::READ` (`records/briefs/63`, decided 3; `records/briefs/101`, decided 2;
/// `records/briefs/113`). All three follow from which hart is the device's, said once, in
/// `parts`, as `sos_parts::input::DEVICE`, whose kernel alone drains and sends: only its
/// kernel can ask the firmware to write, to end the run or to read, and any other that calls
/// any of the three places stops on no stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    /// The device's hart's kernel: the call that writes, the call that shuts the machine
    /// down, and the call that reads.
    Calls,
    /// Every other kernel: a stop on no stack at each place.
    Stops,
}

// The hart whose kernel sends, `period`'s `OUT`, and the hart whose kernel drains, its `IN`,
// are the device's hart, which `parts` says once: a hart that held the calls of the first
// code page without being the one that sends and drains, or the other way, does not build.
const _: () = assert!(
    OUT.index() == DEVICE.index() && IN.index() == DEVICE.index(),
    "the hart that sends or drains is not the device's hart"
);

impl Device {
    /// What `hart`'s kernel holds at the three places: the calls, for the device's hart,
    /// `sos_parts::input::DEVICE`, and stops for every other.
    pub const fn of(hart: Hart) -> Device {
        if hart.index() == DEVICE.index() {
            Device::Calls
        } else {
            Device::Stops
        }
    }
}

/// A hart's kernel's own: which hart it is, every number its routine is handed, where its
/// own middle table lies among them, and the words `parts` gives the first tables of the
/// user domains its hart enters and of no other. `records/briefs/65`, decided 1 and 2: the
/// machine a kernel hands the library carries this, and no call of the library names a
/// hart, so a kernel cannot ask as another hart by changing a call, nor be handed where its
/// middle table lies apart from which hart it is.
///
/// Made only by [`Own::of`], from the hart alone, through the data of which hart carries
/// which, `harts::CARRIERS`, in one place: a `const fn`, so each kernel works its own out as
/// it is compiled, from the one constant its source says.
///
/// ```compile_fail,E0451
/// use sos_kernel::routine::{Handed, Own};
/// use sos_types::Hart;
///
/// fn by_hand(hart: Hart, handed: Handed) -> Own {
///     Own { hart, handed, entered: [None; 6] }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Own {
    hart: Hart,
    handed: Handed,
    entered: [Option<FromParts>; ENTERED],
}

impl Own {
    /// `hart`'s kernel's own, or `None` if the numbers of its routine cannot be worked out,
    /// which `parts` never gives.
    pub const fn of(hart: Hart) -> Option<Own> {
        match Handed::of(&CARRIERS, hart) {
            Some(handed) => Some(Own {
                hart,
                handed,
                entered: first_table::entered_by(hart),
            }),
            None => None,
        }
    }

    /// Which hart the kernel is.
    pub const fn hart(&self) -> Hart {
        self.hart
    }

    /// Every number its routine is handed, and where its stack and its middle table lie.
    pub const fn handed(&self) -> &Handed {
        &self.handed
    }

    /// The number of the machine's hart that carries it.
    pub const fn number(&self) -> Number {
        Number(self.handed.number)
    }

    /// For each user domain, at its place in `Domain::entered`, the words `parts` gives its
    /// first table where this kernel's hart enters it, and none where another does.
    pub(crate) const fn entered(&self) -> &[Option<FromParts>; ENTERED] {
        &self.entered
    }
}

/// Whose a machine is: the kernel's own, which says which hart it is. The library's order of
/// acts, `order::Acts`, and its stops, `stop::Stops`, ask it of the machine they are handed,
/// and are handed no hart (`records/briefs/65`, decided 1). A trait of its own, so that a
/// hart's kernel says it of each of its machines in the one file that says which hart it
/// is, and its other files name no `Own` (`records/briefs/71`, decided 2).
pub trait Whose {
    /// This hart's kernel's own: which hart it is and its numbers, made in one place.
    fn own(&self) -> &Own;
}

/// How many bytes a kernel's stack is.
const STACK_LEN: usize = KERNEL_STACK_PAGES * PAGE_LEN;

impl Handed {
    /// The numbers of `hart`'s kernel's routine, with `carriers` the data of which hart
    /// carries which, or `None` if `parts` gives one of them no place or a number is past
    /// the machine's. It is a `const fn`: each hart's kernel works its own out as it is
    /// compiled, from the one thing its source says, which hart it is, so no build writes
    /// them and no kernel can be built with another hart's.
    pub const fn of(carriers: &Carriers, hart: Hart) -> Option<Handed> {
        let kernel = Domain::HartKernel(hart);
        let Number(number) = carriers.number(hart);
        let (Some(layout), Some(table), Some(top), Some(stop), Some(stack)) = (
            HartLayout::of_hart(hart),
            lies(Holds::PageTable {
                domain: kernel,
                nth: ROOT,
            }),
            linked_past(Holds::Stack {
                domain: kernel,
                nth: TOP_STACK_PAGE,
            }),
            in_memory(hart, routine::STOP),
            lies(Holds::Stack {
                domain: kernel,
                nth: 0,
            }),
        ) else {
            return None;
        };
        let (Some(word), Some(middle)) = (
            satp::of(wide(table)),
            lies(Holds::PageTable {
                domain: kernel,
                nth: KERNEL_MIDDLE,
            }),
        ) else {
            return None;
        };
        Some(Handed {
            trap: wide(layout.on),
            status: at_entry::status(),
            number,
            word,
            cause: FETCH_PAGE_FAULT,
            stop,
            supervisor: SPP,
            ordinary: wide(layout.trap),
            top: wide(top),
            stack: wide(stack),
            middle: wide(middle),
            device: Device::of(hart),
        })
    }

    /// The complement of the hart's number: every bit of it the other way. The routine's
    /// image holds it just after the word that says the number, and boot holds the two to
    /// each other, so no run of one byte, zeros among them, is a right pair.
    pub const fn complement(&self) -> u64 {
        !self.number
    }

    /// Where a line of `len` bytes at `at`, as linked, lies in the machine's memory, if it
    /// lies wholly on the kernel's stack; `None` if any byte of it does not.
    pub fn line_at(&self, at: usize, len: usize) -> Option<usize> {
        let top = usize::try_from(self.top).ok()?;
        let bottom = top.checked_sub(STACK_LEN)?;
        let into = at.checked_sub(bottom)?;
        let end = at.checked_add(len)?;
        if end > top {
            return None;
        }
        usize::try_from(self.stack).ok()?.checked_add(into)
    }

    /// Where `line` lies in the machine's memory, if it lies wholly on the kernel's stack, by
    /// [`Handed::line_at`] at its address: so a hart's kernel hands its line here, and makes
    /// no pointer of its own to find where it lies (`records/briefs/71`, decided 4).
    pub fn line_of(&self, line: &[u8]) -> Option<usize> {
        self.line_at(line.as_ptr().addr(), line.len())
    }
}

/// Where `hart`'s kernel's routine begins in the machine's memory: where its code lies,
/// from `parts`, and the routine's first distance. What boot asks the firmware to start
/// that hart at. `None` if `parts` gives its code no place.
pub fn start(hart: Hart) -> Option<u64> {
    in_memory(hart, routine::START)
}

/// Which page of a kernel's stack is its highest. It never saturates: a stack has pages.
const TOP_STACK_PAGE: usize = KERNEL_STACK_PAGES.saturating_sub(1);

/// A number of the machine's, which is 64 bits wide, as a register holds it. It compiles
/// only where an address is 64 bits wide, as on the machine and the host, so nothing is
/// cut, and no build is left with a number that does not fit.
const fn wide(number: usize) -> u64 {
    u64::from_le_bytes(number.to_le_bytes())
}

/// Where the byte `distance` past the start of `hart`'s kernel's image lies in the
/// machine's memory: its first code page's place, from `parts`, and the distance.
const fn in_memory(hart: Hart, distance: usize) -> Option<u64> {
    let Some(code) = lies(Holds::Code {
        domain: Domain::HartKernel(hart),
        nth: 0,
    }) else {
        return None;
    };
    match code.checked_add(distance) {
        Some(at) => Some(wide(at)),
        None => None,
    }
}

/// Where the page that holds `holds`, a kernel's own, lies in the machine's memory.
const fn lies(holds: Holds) -> Option<usize> {
    match Page::of_kernel(holds) {
        Some(page) => Some(page.machine_address()),
        None => None,
    }
}

/// Just past where the page that holds `holds`, a kernel's code or stack, is linked: its
/// address in the kernel's region, the same for every kernel, and a page.
const fn linked_past(holds: Holds) -> Option<usize> {
    let Some(page) = Page::of_kernel(holds) else {
        return None;
    };
    match page.kernel_address() {
        Some(at) => at.get().checked_add(PAGE_LEN),
        None => None,
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    //! The routine's numbers, each written out here from `harts.md`, the privileged
    //! specification and where `parts` lays each hart's kernel (`records/briefs/73`, `74`,
    //! `80`, `83`, `95`, `104` and `133`: the four kernels' code at 0xa0cb7000, 0xa4dc1000,
    //! 0xa8ea8000 and 0xacfd5000, in blocks 8 to 11, one to a hart: 128 of code, the code and
    //! page tables of the user domains and the program's pieces its hart enters, 16 + 19 each,
    //! three for H0, two for H1 and H3 and four for H2, the page below the stack and 32 of
    //! stack; and the four kernels' page tables of 19 in block 0, just past boot's stack of 48,
    //! from 0x802b1000), not taken from the code under test.

    use super::*;
    use crate::first_table;
    use crate::harts::CARRIERS;

    /// Where each hart's kernel's code begins in the machine's memory, in the order of the
    /// harts.
    const CODE: [u64; 4] = [0xA0CB_7000, 0xA4DC_1000, 0xA8EA_8000, 0xACFD_5000];

    /// Where each hart's kernel's page table begins in the machine's memory, in the order of
    /// the harts: in block 0, just past boot's stack's top, 0x802b1000, nineteen pages each.
    const TABLE: [u64; 4] = [0x802B_1000, 0x802C_4000, 0x802D_7000, 0x802E_A000];

    /// How many pages lie between each hart's kernel's code and the page below its stack, in
    /// the order of the harts: the code and page tables of the user domains and of the
    /// program's pieces it enters.
    const USERS: [u64; 4] = [3 * (16 + 19), 2 * (16 + 19), 4 * (16 + 19), 2 * (16 + 19)];

    fn handed(hart: Hart) -> Handed {
        Handed::of(&CARRIERS, hart).unwrap()
    }

    #[test]
    fn every_kernel_s_routine_writes_the_place_it_goes_on_at_as_linked_and_the_status_whole() {
        for hart in Hart::ALL {
            let handed = handed(hart);
            assert_eq!(handed.trap, 0x8020_00C0, "{hart:?}");
            assert_eq!(handed.status, 0x2_0000_0000, "{hart:?}");
            assert_eq!(handed.status, at_entry::status(), "{hart:?}");
        }
    }

    #[test]
    fn each_kernel_s_routine_holds_its_own_hart_s_number_by_the_data() {
        for (hart, number) in Hart::ALL.into_iter().zip(0..) {
            assert_eq!(handed(hart).number, number, "{hart:?}");
        }
        let board = Carriers::of([1, 2, 3, 4]).unwrap();
        for (hart, number) in Hart::ALL.into_iter().zip(1..) {
            assert_eq!(Handed::of(&board, hart).unwrap().number, number, "{hart:?}");
        }
    }

    #[test]
    fn each_kernel_s_word_is_sv39_address_space_0_and_its_own_first_table_s_page() {
        // Each first table is the first page of its kernel's page table, in block 0.
        for (hart, table) in Hart::ALL.into_iter().zip(TABLE) {
            assert_eq!(handed(hart).word, (8 << 60) | (table >> 12), "{hart:?}");
        }
        assert_eq!(handed(Hart::H0).word, 0x8000_0000_0008_02B1);
    }

    #[test]
    fn the_fault_after_the_write_is_a_fetch_page_fault_from_the_supervisor_at_the_stop() {
        for (hart, code) in Hart::ALL.into_iter().zip(CODE) {
            let handed = handed(hart);
            assert_eq!(handed.cause, 12, "an instruction page fault");
            assert_eq!(handed.supervisor, 1 << 8, "the status's previous mode");
            assert_eq!(handed.stop, code + 0x80, "{hart:?}");
        }
    }

    #[test]
    fn every_kernel_goes_on_with_its_trap_entry_and_its_stack_where_every_kernel_s_are_linked() {
        for ((hart, code), users) in Hart::ALL.into_iter().zip(CODE).zip(USERS) {
            let handed = handed(hart);
            assert_eq!(handed.ordinary, 0x8020_0200, "{hart:?}");
            // Where the lowest 32 pages of boot's stack lie: past its 128 pages of code and
            // the page below it.
            assert_eq!(handed.top, 0x8020_0000 + (128 + 1 + 32) * 4096, "{hart:?}");
            assert_eq!(handed.top, 0x802A_1000, "{hart:?}");
            // Its own stack: past its code, the code and page tables of the user domains its
            // hart enters, and the page below the stack.
            assert_eq!(handed.stack, code + (128 + users + 1) * 4096, "{hart:?}");
        }
    }

    #[test]
    fn each_kernel_s_middle_table_is_the_page_after_its_first_table() {
        for (hart, table) in Hart::ALL.into_iter().zip(TABLE) {
            assert_eq!(handed(hart).middle, table + 4096, "{hart:?}");
        }
    }

    #[test]
    fn no_two_kernels_share_a_number_a_word_a_stop_or_a_stack() {
        for hart in Hart::ALL {
            for other in Hart::ALL.into_iter().filter(|other| *other != hart) {
                let (a, b) = (handed(hart), handed(other));
                assert_ne!(a.number, b.number);
                assert_ne!(a.word, b.word);
                assert_ne!(a.stop, b.stop);
                assert_ne!(a.stack, b.stack);
            }
        }
    }

    #[test]
    fn boot_starts_each_hart_at_its_own_kernel_s_code_at_the_routine_s_first_distance() {
        for (hart, code) in Hart::ALL.into_iter().zip(CODE) {
            assert_eq!(start(hart), Some(code), "{hart:?}");
            assert_eq!(start(hart).unwrap() + 0x80, handed(hart).stop, "{hart:?}");
        }
    }

    #[test]
    fn a_line_on_the_stack_is_handed_at_its_place_in_memory_and_any_other_is_refused() {
        let handed = handed(Hart::H2);
        let bottom = 0x802A_1000 - 32 * 4096;
        let lies = 0xA8EA_8000 + (128 + 4 * (16 + 19) + 1) * 4096;
        assert_eq!(handed.line_at(bottom, 1), Some(lies));
        assert_eq!(handed.line_at(bottom + 100, 60), Some(lies + 100));
        assert_eq!(
            handed.line_at(0x802A_1000 - 512, 512),
            Some(lies + 32 * 4096 - 512)
        );
        // Below the stack, past its top, or across either end.
        for (at, len) in [
            (bottom - 1, 1),
            (bottom - 1, 2),
            (0x802A_1000, 1),
            (0x802A_1000 - 1, 2),
            (0, 1),
            (usize::MAX, 1),
            (bottom, usize::MAX),
        ] {
            assert_eq!(handed.line_at(at, len), None, "{at:#x} {len}");
        }
    }

    /// A line is handed at the place in memory of the byte its address names: the bytes of
    /// a line here, on a stack whose top is made to lie just past them, lie where
    /// `line_at` says the bytes at their address lie.
    #[test]
    fn a_line_is_handed_at_the_place_its_address_names_on_the_stack() {
        let bytes = [0x5A_u8; 64];
        let at = bytes.as_ptr().addr();
        let mut handed = handed(Hart::H2);
        handed.top = u64::try_from(at + 64).unwrap();
        let line = &bytes[8..24];
        let want = handed.line_at(at + 8, 16);
        assert_eq!(
            want,
            Some(0xA8EA_8000 + (128 + 4 * (16 + 19) + 1) * 4096 + STACK_LEN - 56)
        );
        assert_eq!(handed.line_of(line), want);
        handed.top -= 1;
        assert_eq!(handed.line_of(&bytes[..]), None, "past the top");
    }

    /// Each kernel's numbers are worked out as it is compiled, from which hart it is: the
    /// same as on the host, written out for H1 from where `parts` lays its kernel.
    #[test]
    fn each_kernel_s_numbers_are_worked_out_when_compiled_from_which_hart_it_is() {
        const EACH: [Option<Handed>; 4] = [
            Handed::of(&CARRIERS, Hart::H0),
            Handed::of(&CARRIERS, Hart::H1),
            Handed::of(&CARRIERS, Hart::H2),
            Handed::of(&CARRIERS, Hart::H3),
        ];
        for (hart, each) in Hart::ALL.into_iter().zip(EACH) {
            assert_eq!(each, Some(handed(hart)), "{hart:?}");
        }
        assert_eq!(
            EACH[1],
            Some(Handed {
                trap: 0x8020_00C0,
                status: 0x2_0000_0000,
                number: 1,
                word: 0x8000_0000_0008_02C4,
                cause: 0xC,
                stop: 0xA4DC_1080,
                supervisor: 0x100,
                ordinary: 0x8020_0200,
                top: 0x802A_1000,
                stack: 0xA4E8_8000,

                middle: 0x802C_5000,
                device: Device::Stops,
            })
        );
    }

    /// H0's kernel alone writes to the console, ends the run and reads what was typed, as
    /// `edge.md`, "The device, and its hart", has it: its first code page holds the
    /// firmware's three calls, and those of H1, H2 and H3 a stop at each place.
    #[test]
    fn h0_s_kernel_alone_holds_the_device_s_three_calls() {
        assert_eq!(handed(Hart::H0).device, Device::Calls);
        for hart in [Hart::H1, Hart::H2, Hart::H3] {
            assert_eq!(handed(hart).device, Device::Stops, "{hart:?}");
        }
    }

    /// A kernel's own, worked out as it is compiled from which hart it is: that hart, its
    /// routine's numbers, its middle table among them, and the number of the machine's hart
    /// that carries it, each the same as worked out apart.
    #[test]
    fn each_hart_s_own_says_its_hart_and_carries_its_numbers_worked_out_when_compiled() {
        const EACH: [Option<Own>; 4] = [
            Own::of(Hart::H0),
            Own::of(Hart::H1),
            Own::of(Hart::H2),
            Own::of(Hart::H3),
        ];
        for (hart, each) in Hart::ALL.into_iter().zip(EACH) {
            let own = each.unwrap();
            assert_eq!(own.hart(), hart);
            assert_eq!(*own.handed(), handed(hart), "{hart:?}");
            assert_eq!(own.number(), CARRIERS.number(hart), "{hart:?}");
        }
        assert_eq!(EACH[1].unwrap().handed().middle, 0x802C_5000);
    }

    /// The user domains a kernel holds first table words for, worked out as it is compiled,
    /// are those its hart enters by `parts`, each with the words `parts` gives its first
    /// table: H0 the coordinator and side A's step, H1 member 0, H2 member 1 and side B's
    /// step, H3 member 2.
    #[test]
    fn each_hart_s_own_holds_the_words_of_the_domains_its_hart_enters_and_of_no_other() {
        let mut held = [0; 4];
        for hart in Hart::ALL {
            let own = Own::of(hart).unwrap();
            for (number, domain) in Domain::users().enumerate() {
                let words = own.entered()[number];
                if domain.entered_by() == Some(hart) {
                    assert_eq!(words, Some(first_table::FROM_PARTS[number]), "{domain:?}");
                    held[hart.index()] += 1;
                } else {
                    assert_eq!(words, None, "{hart:?} {domain:?}");
                }
            }
        }
        assert_eq!(held, [2, 1, 2, 1]);
    }

    /// The word's complement is the number with every bit the other way, so the two differ
    /// in every byte: no run of one byte is a right pair, zeros among them, for any hart.
    #[test]
    fn each_kernel_s_complement_differs_from_its_number_in_every_byte() {
        assert_eq!(handed(Hart::H0).complement(), u64::MAX);
        for hart in Hart::ALL {
            let handed = handed(hart);
            assert_eq!(handed.complement(), !handed.number, "{hart:?}");
            let (number, complement) = (
                handed.number.to_le_bytes(),
                handed.complement().to_le_bytes(),
            );
            for byte in 0..8 {
                assert_eq!(number[byte] ^ complement[byte], 0xFF, "{hart:?} {byte}");
            }
            for run in 0..=u8::MAX {
                assert!(
                    !(number == [run; 8] && complement == [run; 8]),
                    "{hart:?} {run}"
                );
            }
        }
    }
}
