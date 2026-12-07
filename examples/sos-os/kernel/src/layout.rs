//! Where boot lies in the machine's memory, and the whole table of pages of `parts`, in its
//! order, from where the firmware starts boot. `spaces.md`, "Pages" and "Addresses";
//! `design.md`, "How it is built and tested", stage 3; `harts.md`, "The harts": boot lies
//! in its own 128 pages of code and on its own stack, `parts`' `Boot` pages, which are in no
//! domain.
//!
//! Boot's code is the first pages of the order, so the firmware's start, `parts`'
//! [`KERNEL_AT`], is where the order begins in block 0, and in every block as far into it,
//! and a page's place in memory is `parts`' `Page::machine_address`: its number past that
//! beginning, in its run's block (`harts.md`, "A stray write, on four harts"). The pages end
//! in the last block that holds pages, block 18, at the stack of the program's member 2
//! (`records/briefs/133`). Every number here
//! is worked out from those,
//! never written twice; the build of `parts` already fails if the start leaves the kernel's
//! region.
//!
//! Boot's build, `sos-boot`'s `build.rs`, takes this module from the library as well, and
//! writes [`Layout::symbols`] into the linker's script, so the script and the code take
//! every number from here: the start boot is linked at, where boot's code's bound ends, the
//! page below boot's stack, its stack, the end of the pages, the kernel's region and the
//! emulator's memory.

use sos_parts::address::{Region, KERNEL_AT, MEMORY_AT, PAGES_END, REGION_LEN};
use sos_parts::block::{BLOCKS, BLOCK_LEN};
use sos_parts::page::{Boot, Holds, Page, BOOT_STACK_PAGES, KERNEL_CODE_PAGES, PAGE_LEN};

/// How many bytes of memory the emulator's machine has: the blocks that hold pages and one
/// block more, twenty, 1280 MiB, the `-m` of the runner in `.cargo/config.toml`, which a
/// test reads and holds this to. Nineteen blocks hold the pages, the twelve and the
/// program's seven (`records/briefs/133`, decided 3), and the last holds none:
/// the firmware puts the machine's description at the top of memory, which is then in a
/// block no page lies in, past every place a page has (`harts.md`, "A stray write, on four
/// harts"; `records/briefs/73`, decided 6, and `records/briefs/80`, decided 1). Boot looks,
/// by `description`.
pub const MEMORY_LEN: usize = (BLOCKS + 1) * BLOCK_LEN;

/// Where `holds`' page lies in the machine's memory, or just past it if `past`.
fn place(holds: Holds, past: bool) -> Option<usize> {
    let at = Page::of(holds)?.machine_address();
    if past {
        at.checked_add(PAGE_LEN)
    } else {
        Some(at)
    }
}

/// The numbers the linker's script and the code share, each a place in the machine's
/// memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    /// Just past the last page boot's code and read-only data may fill: its bound.
    pub code_end: usize,
    /// The page below boot's stack, which no table maps.
    pub guard: usize,
    /// Boot's stack's lowest page.
    pub stack: usize,
    /// Just past boot's stack's highest page: where the stack pointer begins.
    pub stack_top: usize,
    /// Just past the last page of the order in memory, in whichever block it lies: the
    /// stack of the program's member 2, in block 18.
    pub end: usize,
}

/// Just past the last page boot's code and read-only data may fill, its bound, in the
/// machine's memory: boot's last code page's place and a page. `None`
/// past the machine's numbers. It is a `const fn`, so boot's code carries it to its link,
/// worked out as boot is compiled, and the link holds its image to it.
pub const fn code_end() -> Option<usize> {
    let last = Boot::Code(KERNEL_CODE_PAGES.saturating_sub(1));
    match Page::of_boot(last) {
        Some(page) => page.machine_address().checked_add(PAGE_LEN),
        None => None,
    }
}

/// Where the page below boot's stack lies in the machine's memory, which boot lays with a
/// pattern as its first act on its stack and holds to it as its last act before it leaves
/// (`below`). It is a `const fn`, so boot's code works it out as it is compiled, and it is
/// the one place the layout takes that page from too, [`Layout::guard`], which the linker's
/// script is handed: said once.
pub const fn below_stack() -> Option<usize> {
    match Page::of_boot(Boot::Guard) {
        Some(page) => Some(page.machine_address()),
        None => None,
    }
}

/// Where byte `at` of the page below boot's stack lies in the machine's memory: the page's
/// place, [`below_stack`], and `at` past it; `None` at or past the page's length, or past the
/// machine's numbers. Boot reaches the page by this alone, a byte at a time, so its own code
/// names no page and works out no place, and what it holds of the page is one write and one
/// read (`records/briefs/99-handback.md`, breaks K8 and K9). It is inline, so it is compiled
/// only into boot, which calls it: compiled into the library, it moved the four optimised
/// kernels' functions, which call nothing of it.
#[inline]
pub const fn below_stack_at(at: usize) -> Option<usize> {
    if at >= PAGE_LEN {
        return None;
    }
    match BELOW_STACK {
        Some(page) => page.checked_add(at),
        None => None,
    }
}

/// The page below boot's stack, [`below_stack`], worked out once, as the library is
/// compiled: so each byte's place is an addition, not a walk of the pages each time.
const BELOW_STACK: Option<usize> = below_stack();

/// Just past boot's stack's highest page, its top, where the stack pointer begins, in the
/// machine's memory: boot's highest stack page's place and a page. `None`
/// past the machine's numbers. It is a `const fn`, so boot's code carries it to its link,
/// worked out as boot is compiled, and the link holds the script's top to it.
pub const fn stack_top() -> Option<usize> {
    let highest = Boot::Stack(BOOT_STACK_PAGES.saturating_sub(1));
    match Page::of_boot(highest) {
        Some(page) => page.machine_address().checked_add(PAGE_LEN),
        None => None,
    }
}

impl Layout {
    /// The layout, worked out from `parts` and [`KERNEL_AT`], or `None` if a number of it
    /// is past the end of the machine's numbers.
    pub fn of() -> Option<Layout> {
        Some(Layout {
            code_end: code_end()?,
            guard: below_stack()?,
            stack: place(Holds::Boot(Boot::Stack(0)), false)?,
            stack_top: place(
                Holds::Boot(Boot::Stack(BOOT_STACK_PAGES.checked_sub(1)?)),
                true,
            )?,
            end: KERNEL_AT.checked_add(PAGES_END)?,
        })
    }

    /// Every number the linker's script is given, by the name the script and the code
    /// use for it.
    pub fn symbols(&self) -> [(&'static str, usize); 10] {
        let region = Region::Kernel.start().get();
        [
            ("kernel_at", KERNEL_AT),
            ("boot_code_end", self.code_end),
            ("boot_guard", self.guard),
            ("boot_stack", self.stack),
            ("boot_stack_top", self.stack_top),
            ("pages_end", self.end),
            ("kernel_region", region),
            ("kernel_region_end", region.saturating_add(REGION_LEN)),
            ("memory_end", MEMORY_AT.saturating_add(MEMORY_LEN)),
            ("page_len", PAGE_LEN),
        ]
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    //! The layout's tests: every number agrees with the pages of `parts`, and holds what
    //! the linker's script checks again when the kernel is linked.

    use super::*;
    use sos_parts::domain::Domain;
    use sos_parts::page::PAGES;
    use sos_parts::page_table::PageTable;

    fn layout() -> Layout {
        Layout::of().unwrap()
    }

    #[test]
    fn every_number_is_where_the_pages_of_parts_lie_from_the_kernel_s_start() {
        let layout = layout();
        let page = |holds| Page::of(holds).unwrap().machine_address();
        assert_eq!(layout.stack, page(Holds::Boot(Boot::Stack(0))));
        assert_eq!(layout.guard, page(Holds::Boot(Boot::Guard)));
        assert_eq!(layout.code_end, KERNEL_AT + KERNEL_CODE_PAGES * PAGE_LEN);
        assert_eq!(layout.stack_top, layout.stack + BOOT_STACK_PAGES * PAGE_LEN);
        // The stack of the program's member 2, in block 18, ends the order's 4389 pages and
        // lies farthest.
        assert_eq!(layout.end, KERNEL_AT + 18 * BLOCK_LEN + 4389 * PAGE_LEN);
        assert_eq!(PAGES, 4389);
        let last = Page::all()
            .map(|page| page.machine_address() + PAGE_LEN)
            .max();
        assert_eq!(last, Some(layout.end));
        assert_eq!(page(Holds::Boot(Boot::Code(0))), KERNEL_AT);
    }

    /// The kernel's code's bound is worked out as the kernel is compiled, the one the
    /// layout gives: 128 pages from where the firmware starts the kernel.
    #[test]
    fn the_code_s_bound_is_worked_out_when_compiled() {
        const END: Option<usize> = code_end();
        assert_eq!(END, Some(layout().code_end));
        assert_eq!(END, Some(KERNEL_AT + 128 * PAGE_LEN));
    }

    /// The page below boot's stack, as boot works it out when compiled, is the one the
    /// layout gives and the script is handed: the page `parts` puts below the stack, just
    /// below its lowest page, past the 128 of code (`records/briefs/99-handback.md`, break
    /// K11).
    #[test]
    fn the_page_below_the_stack_is_worked_out_when_compiled_and_is_parts_guard() {
        const BELOW: Option<usize> = below_stack();
        let layout = layout();
        assert_eq!(BELOW, Some(layout.guard));
        assert_eq!(
            BELOW,
            Some(
                Page::of(Holds::Boot(Boot::Guard))
                    .unwrap()
                    .machine_address()
            )
        );
        assert_eq!(BELOW, Some(layout.stack - PAGE_LEN));
        assert_eq!(BELOW, Some(KERNEL_AT + 128 * PAGE_LEN));
    }

    /// Boot reaches the page below its stack only at the place this gives for each of its
    /// bytes, worked out when compiled: every place is in `parts`' page below the stack, the
    /// page's first byte first and its last just below the stack's lowest page; none is in the
    /// stack, and none is past the page (`records/briefs/99-handback.md`, breaks K8 and K9).
    #[test]
    fn each_byte_of_the_page_below_the_stack_is_reached_in_parts_guard_and_no_other_page() {
        const FIRST: Option<usize> = below_stack_at(0);
        let layout = layout();
        let guard = Page::of(Holds::Boot(Boot::Guard))
            .unwrap()
            .machine_address();
        for at in 0..PAGE_LEN {
            assert_eq!(below_stack_at(at), Some(guard + at), "{at}");
        }
        assert_eq!(FIRST, Some(layout.guard));
        assert_eq!(FIRST, Some(KERNEL_AT + 128 * PAGE_LEN));
        assert_eq!(below_stack_at(PAGE_LEN - 1), Some(layout.stack - 1));
        for past in [PAGE_LEN, PAGE_LEN + 1, usize::MAX] {
            assert_eq!(below_stack_at(past), None, "{past}");
        }
    }

    /// The kernel's stack's top is worked out as the kernel is compiled, the one the layout
    /// gives: past the 128 pages of code, the page below the stack and the stack's 48 pages,
    /// 0x802b1000.
    #[test]
    fn the_stack_s_top_is_worked_out_when_compiled() {
        const TOP: Option<usize> = stack_top();
        assert_eq!(TOP, Some(layout().stack_top));
        assert_eq!(TOP, Some(KERNEL_AT + (128 + 1 + 48) * PAGE_LEN));
        assert_eq!(TOP, Some(0x802B_1000));
    }

    #[test]
    fn the_page_below_the_stack_lies_past_the_code_s_bound_and_just_below_the_stack() {
        let layout = layout();
        assert!(layout.code_end <= layout.guard);
        assert_eq!(layout.guard + PAGE_LEN, layout.stack);
        assert!(layout.stack < layout.stack_top);
    }

    #[test]
    fn the_kernel_s_code_and_stack_lie_under_one_entry_of_a_first_table() {
        let layout = layout();
        let entry = |at: usize| at / REGION_LEN;
        assert_eq!(entry(KERNEL_AT), Region::Kernel.entry());
        assert_eq!(entry(layout.stack_top - 1), Region::Kernel.entry());
    }

    #[test]
    fn every_page_lies_in_the_emulator_s_memory_on_a_page() {
        let layout = layout();
        const { assert!(KERNEL_AT >= MEMORY_AT) };
        assert!(layout.end <= MEMORY_AT + MEMORY_LEN);
        for (name, at) in layout.symbols() {
            assert_eq!(at % PAGE_LEN, 0, "{name}");
        }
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
        let value = |name: &str| symbols.iter().find(|(n, _)| *n == name).unwrap().1;
        assert_eq!(value("kernel_at"), KERNEL_AT);
        assert_eq!(value("boot_code_end"), layout.code_end);
        assert_eq!(value("boot_guard"), layout.guard);
        assert_eq!(value("boot_stack"), layout.stack);
        assert_eq!(value("boot_stack_top"), layout.stack_top);
        assert_eq!(value("pages_end"), layout.end);
        assert_eq!(value("kernel_region"), Region::Kernel.start().get());
        assert_eq!(
            value("kernel_region_end"),
            Region::Kernel.start().get() + REGION_LEN
        );
        assert_eq!(value("memory_end"), MEMORY_AT + MEMORY_LEN);
        assert_eq!(value("page_len"), PAGE_LEN);
    }

    /// The workspace's Cargo settings, where the runner gives the emulator its memory.
    const CONFIG: &str = include_str!("../../.cargo/config.toml");

    /// How many bytes one `M` of the emulator's `-m` is.
    const MEBIBYTE: usize = 1024 * 1024;

    /// The bytes of memory the runner gives the emulator: the word after the `-m` of its
    /// one line, a whole number of mebibytes written with `M`. `None` if there is not one
    /// runner with one `-m`, or the word is written any other way.
    fn runner_memory(config: &str) -> Option<usize> {
        let mut runners = config
            .lines()
            .filter(|line| line.trim_start().starts_with("runner"));
        let runner = runners.next()?;
        if runners.next().is_some() || runner.split_whitespace().filter(|w| *w == "-m").count() != 1
        {
            return None;
        }
        let mut words = runner.split_whitespace().skip_while(|word| *word != "-m");
        let size = words.nth(1)?.strip_suffix('M')?;
        size.parse::<usize>().ok()?.checked_mul(MEBIBYTE)
    }

    /// The blocks that hold pages, nineteen, and one more, at whose top the firmware puts
    /// the machine's description: twenty of 64 MiB (`records/briefs/80`, decided 1;
    /// `records/briefs/133`, decided 3).
    #[test]
    fn the_memory_s_length_is_the_one_the_runner_gives_the_emulator() {
        assert_eq!(runner_memory(CONFIG), Some(MEMORY_LEN));
        assert_eq!(MEMORY_LEN, 1280 * MEBIBYTE, "twenty blocks");
        assert_eq!(MEMORY_LEN, (sos_parts::block::BLOCKS + 1) * BLOCK_LEN);
    }

    #[test]
    fn the_runner_s_memory_is_read_from_its_one_m_alone() {
        assert_eq!(
            runner_memory("runner = \"emulator -m 32M -kernel\""),
            Some(32 * MEBIBYTE)
        );
        for config in [
            "",
            "runner = \"emulator -kernel\"",
            "runner = \"emulator -m 32M -m 32M\"",
            "runner = \"emulator -m 32G\"",
            "runner = \"emulator -m 32\"",
            "runner = \"emulator -m\"",
            "runner = \"emulator -m 32M\"\nrunner = \"emulator -m 32M\"",
        ] {
            assert_eq!(runner_memory(config), None, "{config}");
        }
    }

    /// Every kernel runs at boot's addresses: each hart's kernel's table, which maps its
    /// code and stack there, fits its pages at this start.
    #[test]
    fn each_kernel_s_table_fits_its_pages_at_this_start_with_its_own_row_alone() {
        for kernel in Domain::hart_kernels() {
            assert!(PageTable::of(kernel).is_ok(), "{kernel:?}");
        }
    }
}
