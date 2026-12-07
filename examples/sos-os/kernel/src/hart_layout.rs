//! Where each hart's kernel is linked to run from, and the numbers its own link is given.
//! `harts.md`, "The harts": each hart has a kernel of its own, built apart and linked to
//! run from one address, the address every kernel is linked to run from; it lies in pages
//! of its own, and its own page table maps its code there. How a hart begins: the routine's
//! start lies at a distance from the start of the kernel's image written once in `parts`.
//!
//! The numbers are worked out from `parts`, never written here: where a hart's kernel's
//! code page runs from is `parts`' `Page::kernel_address`, its bound is its code pages,
//! `KERNEL_CODE_PAGES` of them, the routine's three places are `routine::START`,
//! `routine::STOP` and `routine::ON` past the first, and the word that says the kernel's
//! number is `routine::NUMBER` past it. They are worked out for each of the four harts'
//! kernels, and [`HartLayout::of`] gives them only if all four agree: one address, for
//! every kernel. The distances written here are the rest of a kernel's first code page and
//! the three ways out of it (`harts.md`, "How it is built, in order", step 6). In the page:
//! where a kernel's ordinary trap entry lies, [`TRAP`], the trap address while a trap may be
//! an edge; where that entry's stop on no stack lies past it, [`TRAP_STOP`], the trap
//! address from every entry until the timer is opened, and in every stop; where the wait
//! lies, [`WAIT`]; the routine between two pieces, [`AFRESH`]; the way into user mode,
//! [`WAY_IN`]; and the two that open the timer for a kernel's piece and close interrupts for
//! a stop, [`OPEN`] and [`CLOSE`]; three calls of the firmware, [`LINE`], [`TIMER`] and
//! [`END`]; the routine every stop a kernel's own code makes on its stack ends in,
//! [`SILENT`]; and the fourth call of the firmware, the read of what was typed, [`READ`]
//! (`records/briefs/113`). Every instruction of a kernel that writes the trap
//! address, the table's word or the status, or returns to user mode, is one of these, and
//! lies in the page. Past the page: where the routine's last jump goes, [`BEGUN`]; where the
//! entry's call goes, [`AT_TRAP`]; and where the routine between two pieces' call goes,
//! [`AT_AFRESH`]; each a function the link holds there. Every other byte of the first code
//! page is zero, which the reader of a built kernel, `built`, holds with the rest of the
//! page. Boot's link takes the routine's third place too, for its stop there.
//!
//! The four kernels' build, `sos-hart-kernels`, writes [`HartLayout::symbols`] into its
//! linker's script, so the script and `parts` share every number.

use sos_parts::domain::Domain;
use sos_parts::page::{Holds, Page, KERNEL_CODE_PAGES, KERNEL_INSTRUCTION_PAGES, PAGE_LEN};
use sos_parts::routine;
use sos_types::{Hart, HARTS};

/// The numbers a hart's kernel's own link is given, each an address the kernel is linked
/// at, the same for all four.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HartLayout {
    /// Where every kernel is linked to run from: where its image's first byte runs.
    pub at: usize,
    /// Just past the last of its code pages, as linked: the bound its image must fit.
    pub code_end: usize,
    /// Where the routine a hart begins at starts, as linked: `routine::START` past `at`.
    pub start: usize,
    /// Where the stop just after the routine's write of the table's word lies, as linked:
    /// `routine::STOP` past `at`.
    pub stop: usize,
    /// Where the routine goes on at, as linked: `routine::ON` past `at`.
    pub on: usize,
    /// Where a kernel's ordinary trap entry lies, as linked: [`TRAP`] past `at`.
    pub trap: usize,
    /// Where the word that says the kernel's number lies, as linked: `routine::NUMBER` past
    /// `at`. The kernel's own link holds the word there.
    pub number: usize,
    /// Where that word's complement lies, as linked: `routine::COMPLEMENT` past `at`, just
    /// after the word. The kernel's own link holds it there.
    pub complement: usize,
    /// Where a kernel's wait for the edge lies, as linked: [`WAIT`] past `at`.
    pub wait: usize,
    /// Where the routine between two pieces lies, as linked: [`AFRESH`] past `at`.
    pub afresh: usize,
    /// Where the way into user mode lies, as linked: [`WAY_IN`] past `at`.
    pub way_in: usize,
    /// Where the opening of the timer for a kernel's piece lies, as linked: [`OPEN`] past
    /// `at`.
    pub open: usize,
    /// Where the closing of interrupts for a stop lies, as linked: [`CLOSE`] past `at`.
    pub close: usize,
    /// Where the call of the firmware that writes a line lies, as linked: [`LINE`] past
    /// `at`.
    pub line: usize,
    /// Where the call of the firmware that sets the timer lies, as linked: [`TIMER`] past
    /// `at`.
    pub timer: usize,
    /// Where the place of the end of the run lies, as linked: [`END`] past `at`. H0's kernel
    /// holds the call of the firmware that ends the run there, and every other kernel a stop.
    pub end: usize,
    /// Where the routine every stop a kernel's own code makes on its stack ends in lies, as
    /// linked: [`SILENT`] past `at`.
    pub silent: usize,
    /// Where the place of the read of what was typed lies, as linked: [`READ`] past `at`.
    /// H0's kernel holds the call of the firmware that reads there, and every other kernel a
    /// stop.
    pub read: usize,
    /// Where the routine's last jump goes, the kernel's ordinary code once the routine has
    /// ended, `begun`, as linked: [`BEGUN`] past `at`. The kernel's own link holds the
    /// function there.
    pub begun: usize,
    /// Where the ordinary trap entry's call goes, `at_trap`, as linked: [`AT_TRAP`] past
    /// `at`. The kernel's own link holds the function there, and that what lies at `begun`
    /// ends before it.
    pub at_trap: usize,
    /// Where the routine between two pieces' call goes, `at_afresh`, as linked:
    /// [`AT_AFRESH`] past `at`. The kernel's own link holds the function there, and that
    /// what lies at `at_trap` ends before it.
    pub at_afresh: usize,
    /// Where the second run of the kernel's code pages, its read-only data, begins, as
    /// linked: `parts`' `KERNEL_INSTRUCTION_PAGES` pages past `at`. The kernel's own link
    /// holds its instructions before it and begins its read-only data there.
    pub read_only: usize,
}

/// How many bytes from the start of every hart's kernel's image its ordinary trap entry
/// lies, the trap address the routine writes last.
pub const TRAP: usize = 0x200;

/// How many bytes past a kernel's ordinary trap entry its stop on no stack lies: the trap
/// address every entry writes first, and every stop, so that a trap in the kernel's own
/// code while no trap may be an edge ends there and not at the entry again. It is in the
/// kernel's first code page.
pub const TRAP_STOP: usize = 0x100;

/// How many bytes from the start of every hart's kernel's image its wait for the edge lies:
/// past the trap entry's stop on no stack, in the kernel's first code page.
pub const WAIT: usize = 0x380;

/// How many bytes from the start of every hart's kernel's image the routine between two
/// pieces lies, which begins the next piece of an entry afresh: past the wait.
pub const AFRESH: usize = 0x400;

/// How many bytes from the start of every hart's kernel's image the way into user mode
/// lies: past the routine between two pieces.
pub const WAY_IN: usize = 0x500;

/// How many bytes from the start of every hart's kernel's image the opening of the timer
/// for a kernel's piece lies: past the way into user mode.
pub const OPEN: usize = 0x700;

/// How many bytes from the start of every hart's kernel's image the closing of interrupts
/// for a stop lies: past the opening.
pub const CLOSE: usize = 0x740;

/// How many bytes from the start of every hart's kernel's image the call of the firmware
/// that writes a line lies: past the closing (`records/briefs/63`, decided 3).
pub const LINE: usize = 0x780;

/// How many bytes from the start of every hart's kernel's image the call of the firmware
/// that sets the timer lies: past the line's.
pub const TIMER: usize = 0x7C0;

/// How many bytes from the start of every hart's kernel's image the place of the end of the
/// run lies: past the timer's. In H0's kernel the call of the firmware that ends the run, in
/// every other a stop.
pub const END: usize = 0x800;

/// How many bytes from the start of every hart's kernel's image the routine every stop a
/// kernel's own code makes on its stack ends in lies, the silent stop: past the end of the
/// run's place (`edge.md`, "A hart that stops sends nothing").
pub const SILENT: usize = 0x840;

/// How many bytes from the start of every hart's kernel's image the place of the read of
/// what was typed lies: past the silent stop, so that no place before it moves
/// (`records/briefs/113`). In H0's kernel the call of the firmware that reads its debug
/// console, in every other a stop (`edge.md`, "The device, and its hart").
pub const READ: usize = 0x880;

/// How many bytes each of the opening, the closing, the four calls of the firmware and the
/// silent stop may take: their instructions, with room for the assembler to build a number
/// in more.
const SHORT_ROOM: usize = 0x40;

/// How many bytes the routine between two pieces may take, and the way into user mode.
const LONG_ROOM: usize = 0x100;

/// How many bytes from the start of every hart's kernel's image the routine's last jump
/// goes: the kernel's ordinary code once the routine has ended, `begun`, at the first byte of
/// its second code page, past everything the first holds.
pub const BEGUN: usize = PAGE_LEN;

/// How many bytes from the start of every hart's kernel's image the ordinary trap entry's
/// call goes: `at_trap`, 2 KiB past [`BEGUN`], which what lies at `begun` must end before.
pub const AT_TRAP: usize = BEGUN + 0x800;

/// How many bytes from the start of every hart's kernel's image the call of the routine
/// between two pieces goes: `at_afresh`, 1 KiB past [`AT_TRAP`], which what lies at
/// `at_trap` must end before.
pub const AT_AFRESH: usize = AT_TRAP + 0x400;

// The ordinary trap entry lies past the routine's places, inside a kernel's code pages, on
// a multiple of four, as a trap address must be. A distance that breaks this does not
// build.
const _: () = assert!(
    routine::ON < TRAP
        && TRAP < KERNEL_CODE_PAGES * PAGE_LEN
        && TRAP.is_multiple_of(routine::ON_A_MULTIPLE_OF),
    "the ordinary trap entry does not lie past the routine on a multiple of four"
);

// The routine's last stop ends before the ordinary trap entry; the entry's stop, with room
// for five instructions, before the wait; the wait, the routine between two pieces, the
// way into user mode, the opening and the closing, each with its room, in order in the
// first code page; and the three ways out of that page past it, in order, inside the
// kernel's code pages. Each place of code is on a multiple of four. Distances that break
// this do not build.
const _: () = assert!(
    routine::ACT_7_STOP + routine::STOP_ROOM <= TRAP
        && TRAP + TRAP_STOP + routine::STOP_ROOM <= WAIT
        && WAIT + SHORT_ROOM <= AFRESH
        && AFRESH + LONG_ROOM <= WAY_IN
        && WAY_IN + 2 * LONG_ROOM <= OPEN
        && OPEN + SHORT_ROOM <= CLOSE
        && CLOSE + SHORT_ROOM <= LINE
        && LINE + SHORT_ROOM <= TIMER
        && TIMER + SHORT_ROOM <= END
        && END + SHORT_ROOM <= SILENT
        && SILENT + SHORT_ROOM <= READ
        && READ + SHORT_ROOM <= PAGE_LEN
        && PAGE_LEN <= BEGUN
        && BEGUN < AT_TRAP
        && AT_TRAP < AT_AFRESH
        && AT_AFRESH < KERNEL_INSTRUCTION_PAGES * PAGE_LEN
        && WAIT.is_multiple_of(routine::ON_A_MULTIPLE_OF)
        && AFRESH.is_multiple_of(routine::ON_A_MULTIPLE_OF)
        && WAY_IN.is_multiple_of(routine::ON_A_MULTIPLE_OF)
        && OPEN.is_multiple_of(routine::ON_A_MULTIPLE_OF)
        && CLOSE.is_multiple_of(routine::ON_A_MULTIPLE_OF)
        && LINE.is_multiple_of(routine::ON_A_MULTIPLE_OF)
        && TIMER.is_multiple_of(routine::ON_A_MULTIPLE_OF)
        && END.is_multiple_of(routine::ON_A_MULTIPLE_OF)
        && SILENT.is_multiple_of(routine::ON_A_MULTIPLE_OF)
        && READ.is_multiple_of(routine::ON_A_MULTIPLE_OF)
        && BEGUN.is_multiple_of(routine::ON_A_MULTIPLE_OF)
        && AT_TRAP.is_multiple_of(routine::ON_A_MULTIPLE_OF)
        && AT_AFRESH.is_multiple_of(routine::ON_A_MULTIPLE_OF),
    "the places of a kernel's first code page, and the three ways out of it, are not in order"
);

impl HartLayout {
    /// The numbers, worked out from `parts`, or `None` if a number is past the machine's
    /// numbers or the four harts' kernels do not agree on it.
    pub fn of() -> Option<HartLayout> {
        agreed(Hart::ALL.map(HartLayout::of_hart))
    }

    /// The numbers of `hart`'s kernel alone, worked out from `parts`, or `None` if one is
    /// past the machine's numbers. It is a `const fn`, so a hart's kernel works its own out
    /// as it is compiled, from which hart it is, with nothing written by a build.
    pub const fn of_hart(hart: Hart) -> Option<HartLayout> {
        let (Some(at), Some(last)) = (runs_from(hart, 0), runs_from(hart, LAST_CODE_PAGE)) else {
            return None;
        };
        let (Some(code_end), Some(start), Some(stop), Some(on), Some(trap)) = (
            last.checked_add(PAGE_LEN),
            at.checked_add(routine::START),
            at.checked_add(routine::STOP),
            at.checked_add(routine::ON),
            at.checked_add(TRAP),
        ) else {
            return None;
        };
        let (Some(number), Some(complement), Some(wait), Some(begun), Some(at_trap)) = (
            at.checked_add(routine::NUMBER),
            at.checked_add(routine::COMPLEMENT),
            at.checked_add(WAIT),
            at.checked_add(BEGUN),
            at.checked_add(AT_TRAP),
        ) else {
            return None;
        };
        let (Some(afresh), Some(way_in), Some(open), Some(close), Some(at_afresh)) = (
            at.checked_add(AFRESH),
            at.checked_add(WAY_IN),
            at.checked_add(OPEN),
            at.checked_add(CLOSE),
            at.checked_add(AT_AFRESH),
        ) else {
            return None;
        };
        let (Some(line), Some(timer), Some(end), Some(silent), Some(read_only)) = (
            at.checked_add(LINE),
            at.checked_add(TIMER),
            at.checked_add(END),
            at.checked_add(SILENT),
            runs_from(hart, KERNEL_INSTRUCTION_PAGES),
        ) else {
            return None;
        };
        let Some(read) = at.checked_add(READ) else {
            return None;
        };
        Some(HartLayout {
            at,
            code_end,
            start,
            stop,
            on,
            trap,
            number,
            complement,
            wait,
            afresh,
            way_in,
            open,
            close,
            line,
            timer,
            end,
            silent,
            read,
            begun,
            at_trap,
            at_afresh,
            read_only,
        })
    }

    /// Every number the linker's script is given, by the name the script uses for it.
    pub fn symbols(&self) -> [(&'static str, usize); 23] {
        [
            ("kernel_at", self.at),
            ("kernel_code_end", self.code_end),
            ("kernel_start", self.start),
            ("kernel_stop", self.stop),
            ("kernel_on", self.on),
            ("kernel_trap", self.trap),
            ("kernel_on_a_multiple_of", routine::ON_A_MULTIPLE_OF),
            ("kernel_number", self.number),
            ("kernel_complement", self.complement),
            ("kernel_wait", self.wait),
            ("kernel_afresh", self.afresh),
            ("kernel_way_in", self.way_in),
            ("kernel_open", self.open),
            ("kernel_close", self.close),
            ("kernel_line", self.line),
            ("kernel_timer", self.timer),
            ("kernel_end", self.end),
            ("kernel_silent", self.silent),
            ("kernel_read", self.read),
            ("kernel_begun", self.begun),
            ("kernel_at_trap", self.at_trap),
            ("kernel_at_afresh", self.at_afresh),
            ("kernel_read_only", self.read_only),
        ]
    }
}

/// Which of a kernel's code pages is its last. It never saturates: a kernel has code pages.
const LAST_CODE_PAGE: usize = KERNEL_CODE_PAGES.saturating_sub(1);

/// The numbers the four harts' kernels share, from `each`, every hart's own in the order of
/// the harts: the first, if every one was worked out and all four are the same, and `None`
/// otherwise. Every kernel is linked by one script with one set of numbers, so four that
/// differ give none.
fn agreed(each: [Option<HartLayout>; HARTS]) -> Option<HartLayout> {
    let [first, rest @ ..] = each;
    let first = first?;
    rest.into_iter()
        .all(|other| other == Some(first))
        .then_some(first)
}

/// Where `hart`'s kernel's code page `nth` runs from, as linked.
const fn runs_from(hart: Hart, nth: usize) -> Option<usize> {
    let Some(page) = Page::of_kernel(Holds::Code {
        domain: Domain::HartKernel(hart),
        nth,
    }) else {
        return None;
    };
    match page.kernel_address() {
        Some(at) => Some(at.get()),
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
    //! The tests of where a hart's kernel is linked: at boot's code, boot's own code pages,
    //! which is where every kernel is linked to run from, its code pages
    //! one after another from there, and its start at the routine's first distance; each
    //! number written out here from `harts.md` and boot's layout, not taken from the code
    //! under test.

    use super::*;
    use crate::layout::Layout;
    use sos_parts::address::KERNEL_AT;

    fn layout() -> HartLayout {
        HartLayout::of().unwrap()
    }

    #[test]
    fn every_hart_s_kernel_is_linked_where_boot_s_code_lies() {
        let layout = layout();
        assert_eq!(layout.at, KERNEL_AT);
        assert_eq!(layout.at, 0x8020_0000);
        // Its code's bound is boot's, 128 pages from there.
        assert_eq!(layout.code_end, Layout::of().unwrap().code_end);
        assert_eq!(layout.code_end, KERNEL_AT + 128 * PAGE_LEN);
        assert_eq!(KERNEL_CODE_PAGES, 128);
    }

    #[test]
    fn each_code_page_of_each_hart_s_kernel_runs_one_page_past_the_one_before() {
        let layout = layout();
        for hart in Hart::ALL {
            for nth in 0..KERNEL_CODE_PAGES {
                assert_eq!(
                    runs_from(hart, nth),
                    Some(layout.at + nth * PAGE_LEN),
                    "{hart:?} {nth}"
                );
            }
            assert_eq!(runs_from(hart, KERNEL_CODE_PAGES), None, "{hart:?}");
        }
    }

    #[test]
    fn the_routine_s_start_lies_at_its_first_distance_from_where_the_kernel_is_linked() {
        let layout = layout();
        assert_eq!(layout.start, layout.at + routine::START);
        assert!(layout.at <= layout.start && layout.start < layout.code_end);
    }

    #[test]
    fn the_script_is_given_each_number_once_by_its_own_name() {
        let layout = layout();
        let symbols = layout.symbols();
        for (i, (name, _)) in symbols.iter().enumerate() {
            assert!(
                symbols[i + 1..].iter().all(|(other, _)| other != name),
                "{name}"
            );
        }
        assert_eq!(
            symbols,
            [
                ("kernel_at", layout.at),
                ("kernel_code_end", layout.code_end),
                ("kernel_start", layout.start),
                ("kernel_stop", layout.stop),
                ("kernel_on", layout.on),
                ("kernel_trap", layout.trap),
                ("kernel_on_a_multiple_of", 4),
                ("kernel_number", layout.number),
                ("kernel_complement", layout.complement),
                ("kernel_wait", layout.wait),
                ("kernel_afresh", layout.afresh),
                ("kernel_way_in", layout.way_in),
                ("kernel_open", layout.open),
                ("kernel_close", layout.close),
                ("kernel_line", layout.line),
                ("kernel_timer", layout.timer),
                ("kernel_end", layout.end),
                ("kernel_silent", layout.silent),
                ("kernel_read", layout.read),
                ("kernel_begun", layout.begun),
                ("kernel_at_trap", layout.at_trap),
                ("kernel_at_afresh", layout.at_afresh),
                ("kernel_read_only", layout.read_only),
            ]
        );
    }

    /// The word's complement, as linked: just after the word, 0xb8 from where every kernel
    /// is linked, ending at the place the routine goes on at.
    #[test]
    fn the_complement_of_the_kernel_s_number_lies_just_after_the_word_as_linked() {
        let layout = layout();
        assert_eq!(layout.complement, 0x8020_00B8);
        assert_eq!(layout.complement, layout.number + 8);
        assert_eq!(layout.complement + 8, layout.on);
    }

    /// Each hart's kernel works out where it is linked as it is compiled, from which hart it
    /// is alone, and each gives what the four agree on.
    #[test]
    fn each_hart_s_kernel_s_numbers_are_worked_out_when_compiled() {
        const EACH: [Option<HartLayout>; 4] = [
            HartLayout::of_hart(Hart::H0),
            HartLayout::of_hart(Hart::H1),
            HartLayout::of_hart(Hart::H2),
            HartLayout::of_hart(Hart::H3),
        ];
        for each in EACH {
            assert_eq!(each, Some(layout()));
        }
    }

    /// The word that says a kernel's number, as linked: 0xb0 from where every kernel is
    /// linked, between the routine's stop after the write and the place it goes on at.
    #[test]
    fn the_word_that_says_the_kernel_s_number_lies_at_its_distance_as_linked() {
        let layout = layout();
        assert_eq!(layout.number, 0x8020_00B0);
        assert!(layout.stop < layout.number && layout.number + 8 <= layout.on);
    }

    /// The numbers of one hart's kernel, with `at` where it is linked.
    fn at(at: usize) -> HartLayout {
        HartLayout {
            at,
            code_end: at + 0x8_0000,
            start: at,
            stop: at + 0x80,
            on: at + 0xC0,
            trap: at + 0x200,
            number: at + 0xB0,
            complement: at + 0xB8,
            wait: at + 0x380,
            afresh: at + 0x400,
            way_in: at + 0x500,
            open: at + 0x700,
            close: at + 0x740,
            line: at + 0x780,
            timer: at + 0x7C0,
            end: at + 0x800,
            silent: at + 0x840,
            read: at + 0x880,
            begun: at + 0x1000,
            at_trap: at + 0x1800,
            at_afresh: at + 0x1C00,
            read_only: at + 0x7_0000,
        }
    }

    #[test]
    fn the_four_kernels_numbers_are_given_only_where_all_four_agree() {
        let one = at(0x8020_0000);
        assert_eq!(agreed([Some(one); 4]), Some(one));
        for differs in 0..4 {
            let mut each = [Some(one); 4];
            each[differs] = Some(at(0x8020_1000));
            assert_eq!(agreed(each), None, "{differs}");
            let mut each = [Some(one); 4];
            each[differs] = Some(HartLayout {
                number: one.number + 8,
                ..one
            });
            assert_eq!(agreed(each), None, "{differs}");
            let mut each = [Some(one); 4];
            each[differs] = None;
            assert_eq!(agreed(each), None, "{differs}");
        }
    }

    /// The routine's three places and the ordinary trap entry, as linked, written out from
    /// the distances `parts` and this module give: 0, 0x80, 0xc0 and 0x200 from where every
    /// kernel is linked.
    #[test]
    fn the_routine_s_places_and_the_ordinary_trap_entry_lie_at_their_distances_as_linked() {
        let layout = layout();
        assert_eq!(
            (layout.start, layout.stop, layout.on, layout.trap),
            (0x8020_0000, 0x8020_0080, 0x8020_00C0, 0x8020_0200)
        );
        assert_eq!(TRAP, 0x200);
    }

    /// The stop on no stack a kernel's every entry makes the trap address: 0x100 past
    /// the entry, 0x300 into the image, in its first code page, on a multiple of four.
    #[test]
    fn the_trap_entry_s_stop_lies_past_the_entry_in_the_first_code_page_on_a_multiple_of_four() {
        let layout = layout();
        assert_eq!(TRAP_STOP, 0x100);
        assert_eq!(layout.trap + TRAP_STOP, 0x8020_0300);
        assert!(layout.trap + TRAP_STOP < layout.at + PAGE_LEN);
        assert_eq!(TRAP_STOP % 4, 0);
    }

    /// The wait and the four routines after it, written out: the wait at 0x380, past the
    /// entry's stop, which ends at 0x314; the routine between two pieces at 0x400; the way
    /// into user mode at 0x500; the opening at 0x700 and the closing at 0x740. All of them
    /// in the first code page, each on a multiple of four.
    #[test]
    fn the_wait_and_the_routines_after_it_lie_at_their_own_distances_in_the_first_code_page() {
        assert_eq!(
            (WAIT, AFRESH, WAY_IN, OPEN, CLOSE),
            (0x380, 0x400, 0x500, 0x700, 0x740)
        );
        const { assert!(TRAP + TRAP_STOP + 5 * 4 <= WAIT && CLOSE + 0x40 <= PAGE_LEN) };
        let layout = layout();
        assert_eq!(
            (
                layout.wait,
                layout.afresh,
                layout.way_in,
                layout.open,
                layout.close
            ),
            (
                0x8020_0380,
                0x8020_0400,
                0x8020_0500,
                0x8020_0700,
                0x8020_0740
            )
        );
        for at in [WAIT, AFRESH, WAY_IN, OPEN, CLOSE] {
            assert_eq!(at % 4, 0, "{at:#x}");
        }
    }

    /// The three ways out of the first code page, written out: where the routine's last
    /// jump goes, `begun`, the first byte of the second code page, 0x1000; where the entry's
    /// call goes, `at_trap`, 0x800 past it, 0x1800, so that `begun` has 2 KiB to end in; and
    /// where the routine between two pieces' call goes, `at_afresh`, 0x400 past that, 0x1c00.
    #[test]
    fn the_three_ways_out_of_the_first_code_page_lie_at_their_own_distances_past_it() {
        assert_eq!((BEGUN, AT_TRAP, AT_AFRESH), (0x1000, 0x1800, 0x1C00));
        const {
            assert!(PAGE_LEN <= BEGUN && BEGUN < AT_TRAP && AT_TRAP < AT_AFRESH);
            assert!(AT_AFRESH < KERNEL_CODE_PAGES * PAGE_LEN);
        };
        let layout = layout();
        assert_eq!(
            (layout.begun, layout.at_trap, layout.at_afresh),
            (0x8020_1000, 0x8020_1800, 0x8020_1C00)
        );
    }

    /// The three calls of the firmware, written out (`records/briefs/63`, decided 3): the
    /// line at 0x780, just past the closing's room, the timer at 0x7c0 and the end of the
    /// run at 0x800, each with 0x40 bytes of room, in the first code page.
    #[test]
    fn the_three_calls_of_the_firmware_lie_at_their_own_places_in_the_first_code_page() {
        assert_eq!((LINE, TIMER, END), (0x780, 0x7C0, 0x800));
        let layout = layout();
        assert_eq!(
            (layout.line, layout.timer, layout.end),
            (0x8020_0780, 0x8020_07C0, 0x8020_0800)
        );
        const { assert!(CLOSE + 0x40 <= LINE && END + 0x40 <= PAGE_LEN) };
    }

    /// The routine every stop a kernel's own code makes on its stack ends in, written out
    /// (`edge.md`, "A hart that stops sends nothing"): at 0x840, just past the end of the
    /// run's place and its 0x40 bytes of room, with 0x40 of its own, in the first code page.
    #[test]
    fn the_silent_stop_lies_at_its_own_place_in_the_first_code_page() {
        assert_eq!(SILENT, 0x840);
        assert_eq!(layout().silent, 0x8020_0840);
        const { assert!(END + 0x40 <= SILENT && SILENT + 0x40 <= PAGE_LEN) };
    }

    /// The place of the call of the firmware that reads what was typed, written out
    /// (`edge.md`, "The device, and its hart"; `records/briefs/113`): at 0x880, just past the
    /// silent stop and its 0x40 bytes of room, with 0x40 of its own, in the first code page.
    #[test]
    fn the_read_s_place_lies_just_past_the_silent_stop_in_the_first_code_page() {
        assert_eq!(READ, 0x880);
        assert_eq!(layout().read, 0x8020_0880);
        const { assert!(SILENT + 0x40 <= READ && READ + 0x40 <= PAGE_LEN) };
        assert_eq!(READ % 4, 0);
    }

    /// The second run of a kernel's code pages, its read-only data, begins 112 pages past
    /// where every kernel is linked, as linked (`records/briefs/63`, decided 1, and `135`).
    #[test]
    fn a_kernel_s_read_only_data_begins_112_pages_past_where_it_is_linked() {
        let layout = layout();
        assert_eq!(layout.read_only, 0x8020_0000 + 112 * 4096);
        assert_eq!(layout.read_only, 0x8027_0000);
        assert!(layout.at_afresh < layout.read_only && layout.read_only < layout.code_end);
    }

    #[test]
    fn the_ordinary_trap_entry_lies_past_the_routine_s_places_on_a_multiple_of_four() {
        let layout = layout();
        assert!(layout.start < layout.stop && layout.stop < layout.on);
        assert!(layout.on < layout.trap && layout.trap < layout.code_end);
        for at in [layout.start, layout.stop, layout.on, layout.trap] {
            assert_eq!(at % 4, 0, "{at:#x}");
        }
    }
}
