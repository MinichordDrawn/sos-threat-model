//! The harts' kernels' page tables, walked from each first table as the machine walks them:
//! `harts.md`, "The harts" and "What each kernel can touch". Each maps its kernel's code at
//! the addresses every kernel is linked to run from, which are where boot's code lies, and
//! its stack at boot's stack's addresses, with the page below it not mapped, and neither
//! anywhere else; and in the table's region its row alone. Where boot's pages lie is written
//! out here, from the machine's numbers above, and not taken from the code's own address in
//! the kernel's region.

use super::*;

/// Where the page that holds `holds` lies, with its code from `kernel_at`.
fn lies(kernel_at: usize, holds: Holds) -> usize {
    physical(kernel_at, Page::of(holds).unwrap())
}

/// The address a hart's kernel's page of code or stack is mapped at in the kernel's region,
/// written out from `harts.md`: its code page `nth` where boot's code page `nth` lies, its
/// stack page `nth` where boot's stack page `nth` lies.
fn linked(kernel_at: usize, holds: Holds) -> Option<usize> {
    match holds {
        Holds::Code {
            domain: Domain::HartKernel(_),
            nth,
        } => Some(lies(kernel_at, Holds::Boot(Boot::Code(nth)))),
        Holds::Stack {
            domain: Domain::HartKernel(_),
            nth,
        } => Some(lies(kernel_at, Holds::Boot(Boot::Stack(nth)))),
        _ => None,
    }
}

/// What a hart's kernel's table should give, from the data: its own code to run and read
/// and its own stack to read and write at the linked addresses, for supervisor mode; in the
/// table's region its leave on every page, for supervisor mode; nothing in a user domain's
/// own region.
fn of_data(kernel: Domain, kernel_at: usize) -> Expected {
    let mut expected = Expected::empty();
    for page in Page::all() {
        let at = physical(kernel_at, page);
        match kernel.own(page) {
            Some(Own::Code) => {
                expected.add(linked(kernel_at, page.holds()).unwrap(), at, READ | RUN)
            }
            Some(Own::ReadOnly) => expected.add(linked(kernel_at, page.holds()).unwrap(), at, READ),
            Some(Own::Stack) => {
                expected.add(linked(kernel_at, page.holds()).unwrap(), at, READ | WRITE);
            }
            None => {}
        }
        if let Some(address) = page.table_address() {
            match kernel.leave(page) {
                Leave::None => {}
                Leave::Read => expected.add(address.get(), at, READ),
                Leave::ReadWrite => expected.add(address.get(), at, READ | WRITE),
            }
        }
    }
    expected.sorted()
}

/// The page of the order that lies at `at` in the machine's memory, with the kernel's code
/// from `kernel_at`.
fn page_at(kernel_at: usize, at: usize) -> Page {
    let from = at - kernel_at;
    let page = Page::at(from % BLOCK / PAGE).unwrap();
    assert_eq!(
        block_of(page),
        from / BLOCK,
        "{at:#x} is no page of the order"
    );
    page
}

/// Whose page `holds` is, of the pages of boot and of the kernels: a hart's kernel's code,
/// page table, stack or the page below its stack, by its kernel; boot's code, stack or the
/// page below it, by `None`. Not one of them at all, for every other page.
fn kernel_s(holds: Holds) -> Option<Option<Domain>> {
    match holds {
        Holds::Code { domain, .. }
        | Holds::PageTable { domain, .. }
        | Holds::Stack { domain, .. }
            if !domain.is_user() =>
        {
            Some(Some(domain))
        }
        Holds::Boot(_) => Some(None),
        Holds::HartGuard(hart) => Some(Some(Domain::HartKernel(hart))),
        _ => None,
    }
}

#[test]
fn each_hart_s_kernel_s_table_maps_its_row_and_its_own_code_and_stack_and_nothing_else() {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        for kernel in Domain::hart_kernels() {
            let want = of_data(kernel, kernel_at);
            let leaves = machine.leaves(kernel);
            assert!(want.count > 0, "{kernel:?}");
            assert_eq!(leaves.list(), want.list(), "{kernel:?} {kernel_at:#x}");
            // The one function the table is built from gives the same.
            let of_mappings = Expected::of_mappings(kernel, kernel_at);
            assert_eq!(of_mappings.list(), want.list(), "{kernel:?} {kernel_at:#x}");
        }
    }
}

#[test]
fn every_page_of_a_hart_s_kernel_s_row_is_reached_with_its_leave_and_no_other_page_is() {
    let machine = Machine::new(KERNEL_AT);
    for kernel in Domain::hart_kernels() {
        let mut reached = 0;
        for page in Page::all() {
            let Some(address) = page.table_address() else {
                continue;
            };
            let leave = kernel.leave(page);
            let walked = machine.walk(kernel, address.get());
            let want = match leave {
                Leave::None => None,
                Leave::Read => Some((physical(KERNEL_AT, page), READ)),
                Leave::ReadWrite => Some((physical(KERNEL_AT, page), READ | WRITE)),
            };
            assert_eq!(walked, want, "{kernel:?} {page:?}");
            reached += usize::from(walked.is_some());
        }
        // Read alone and written, as `leave`'s count by hand has them: H0 writes the three
        // input copies too and reads the program's value, and H2, the program's step's hart,
        // reads them and writes the program's stage and value; each reads the OS members'
        // references of the program's pieces its hart enters alone, H2 two of them.
        let want = match kernel {
            Domain::HartKernel(Hart::H0) => 2527 + 121,
            Domain::HartKernel(Hart::H2) => 2634 + 157,
            _ => 2527 + 80,
        };

        assert_eq!(reached, want, "{kernel:?}");
    }
}

#[test]
fn a_hart_s_kernel_s_code_runs_at_the_linked_addresses_and_its_stack_is_at_boot_s_stack_s() {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        for hart in Hart::ALL {
            let me = Domain::HartKernel(hart);
            for nth in 0..32 {
                let at = lies(kernel_at, Holds::Boot(Boot::Stack(nth)));
                let mine = lies(kernel_at, Holds::Stack { domain: me, nth });
                assert_eq!(
                    machine.walk(me, at),
                    Some((mine, READ | WRITE)),
                    "{hart:?} {nth}"
                );
            }
            // The page below the stack, and the page above it, are not mapped.
            let below = lies(kernel_at, Holds::Boot(Boot::Guard));
            let above = lies(kernel_at, Holds::Boot(Boot::Stack(31))) + PAGE;
            assert_eq!(machine.walk(me, below), None, "{hart:?} below the stack");
            assert_eq!(machine.walk(me, above), None, "{hart:?} above the stack");
            // Not at all in a user domain's own region.
            for at in [CODE_AT.get(), STACK_AT.get(), start_of(OWN_REGION)] {
                assert_eq!(machine.walk(me, at), None, "{hart:?} {at:#x}");
            }
        }
    }
}

#[test]
fn a_hart_s_kernel_s_code_and_stack_are_mapped_nowhere_but_the_linked_addresses() {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        for kernel in Domain::hart_kernels() {
            let mut own = 0;
            for (address, at, _) in machine.leaves(kernel).list() {
                let page = page_at(kernel_at, *at);
                if kernel.own(page).is_some() {
                    assert_eq!(Some(*address), linked(kernel_at, page.holds()), "{page:?}");
                    assert_eq!(region_of(*address), KERNEL_REGION, "{page:?}");
                    own += 1;
                }
            }
            assert_eq!(own, 128 + 32, "{kernel:?}");
            // Its own pages, where they lie in memory and in the table's region, are not
            // mapped: no kernel lies where it is linked.
            for page in Page::all().filter(|page| kernel_s(page.holds()) == Some(Some(kernel))) {
                let at = physical(kernel_at, page);
                assert_eq!(machine.walk(kernel, at), None, "{kernel:?} {page:?}");
                if let Some(address) = page.table_address() {
                    let walked = machine.walk(kernel, address.get());
                    assert_eq!(walked, None, "{kernel:?} {page:?}");
                }
            }
        }
    }
}

#[test]
fn no_hart_s_kernel_s_table_maps_a_page_of_another_kernel_in_either_region() {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        for kernel in Domain::hart_kernels() {
            let mut regions = [0; 2];
            for (address, at, _) in machine.leaves(kernel).list() {
                let page = page_at(kernel_at, *at);
                let whose = kernel_s(page.holds());
                assert!(
                    whose.is_none() || whose == Some(Some(kernel)),
                    "{kernel:?} maps {page:?} at {address:#x}"
                );
                // Of its own kernel's pages, its code and stack alone.
                if whose == Some(Some(kernel)) {
                    assert!(kernel.own(page).is_some(), "{kernel:?} maps {page:?}");
                }
                regions[usize::from(region_of(*address) == TABLE_REGION)] += 1;
            }
            assert!(regions.iter().all(|count| *count > 0), "{kernel:?}");
        }
    }
}

#[test]
fn a_hart_s_kernel_s_first_table_points_at_its_own_lower_tables_for_the_kernel_s_region() {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        for kernel in Domain::hart_kernels() {
            let root = machine.tables[number(kernel)][ROOT];
            let word = root[KERNEL_REGION];
            assert!(is_pointer(word), "{kernel:?} {word:#x}");
            for other in Domain::hart_kernels().filter(|other| *other != kernel) {
                let other_s = machine.tables[number(other)][ROOT][KERNEL_REGION];
                assert_ne!(word, other_s, "{kernel:?} {other:?}");
            }
            assert_eq!(machine.table_of(named(word)), (kernel, KERNEL_MIDDLE));
            for (index, word) in root.iter().enumerate() {
                let used = index == KERNEL_REGION || index == TABLE_REGION;
                assert_eq!(*word != 0, used, "{kernel:?} entry {index}");
            }
        }
    }
}

#[test]
fn every_entry_of_a_hart_s_kernel_s_table_the_data_does_not_give_is_zero() {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        for kernel in Domain::hart_kernels() {
            let mut reached = [false; PAGE_TABLE_PAGES];
            reached[ROOT] = true;
            for (_, level, entry) in machine.reached(kernel).list() {
                if is_pointer(*entry) && *level > 0 {
                    let (owner, nth) = machine.table_of(named(*entry));
                    assert_eq!(owner, kernel, "a table that is not its own");
                    reached[nth] = true;
                }
            }
            for (nth, words) in machine.tables[number(kernel)].iter().enumerate() {
                if !reached[nth] {
                    assert!(words.iter().all(|word| *word == 0), "{kernel:?} page {nth}");
                }
            }
        }
    }
}

#[test]
fn walking_every_address_through_a_hart_s_kernel_s_table_gives_what_the_one_function_gives() {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        for kernel in Domain::hart_kernels() {
            let expected = Expected::of_mappings(kernel, kernel_at);
            let mut mapped = 0;
            for address in addresses() {
                let walked = machine.walk(kernel, address);
                assert_eq!(walked, expected.at(address), "{kernel:?} at {address:#x}");
                mapped += usize::from(walked.is_some());
            }
            assert!(mapped > 0, "{kernel:?}");
        }
    }
}

/// How many of a hart's kernel's 128 code pages hold its instructions, from its first, and
/// how many after them its read-only data, written out from `records/briefs/63`, and `135`,
/// which gave the first run 16 pages of the second's: the first run to read and to run, the
/// second to read alone.
const INSTRUCTION_PAGES: usize = 112;
/// The second run.
const READ_ONLY_PAGES: usize = 16;

/// Of a hart's kernel's code pages, `holds`, which of the two runs it is in: `Some(true)`
/// for the first, its instructions; `Some(false)` for the second, its read-only data; `None`
/// for every other page.
fn of_instructions(holds: Holds) -> Option<bool> {
    match holds {
        Holds::Code {
            domain: Domain::HartKernel(_),
            nth,
        } => Some(nth < INSTRUCTION_PAGES),
        _ => None,
    }
}

#[test]
fn a_hart_s_kernel_s_instructions_run_and_its_read_only_data_is_read_alone_at_the_linked_addresses()
{
    assert_eq!(INSTRUCTION_PAGES + READ_ONLY_PAGES, 128);
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        for hart in Hart::ALL {
            let me = Domain::HartKernel(hart);
            for nth in 0..128 {
                let at = lies(kernel_at, Holds::Boot(Boot::Code(nth)));
                let mine = lies(kernel_at, Holds::Code { domain: me, nth });
                let bits = if nth < INSTRUCTION_PAGES {
                    READ | RUN
                } else {
                    READ
                };
                assert_eq!(machine.walk(me, at), Some((mine, bits)), "{hart:?} {nth}");
            }
        }
    }
}

/// Every table that maps a page of a hart's kernel's code: that kernel's own, in the
/// kernel's region; each user domain's its hart enters, through the same lower tables; and
/// each member's, in the table's region, for each of the four, which are real things. Under
/// none is a
/// page of the second run mapped to run, nor a page of either run to write.
#[test]
fn no_page_of_a_kernel_s_read_only_data_runs_and_no_page_of_its_code_is_written_under_any_table() {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        let mut read_only = 0;
        let mut instructions = 0;
        for domain in Domain::all() {
            for (address, at, bits) in machine.leaves(domain).list() {
                let page = page_at(kernel_at, *at);
                let Some(first) = of_instructions(page.holds()) else {
                    continue;
                };
                assert_eq!(
                    bits & WRITE,
                    0,
                    "{domain:?} writes {page:?} at {address:#x}"
                );
                if first {
                    instructions += 1;
                } else {
                    assert_eq!(bits & RUN, 0, "{domain:?} runs {page:?} at {address:#x}");
                    read_only += 1;
                }
            }
        }
        // Each run under each kernel's own table, each user domain's, and each member's
        // reading of each of the four kernels: four kernels, six user domains and the
        // program's five, three members of four kernels each.
        assert_eq!(
            read_only,
            (4 + 6 + 5 + 3 * 4) * READ_ONLY_PAGES,
            "{kernel_at:#x}"
        );
        assert_eq!(
            instructions,
            (4 + 6 + 5 + 3 * 4) * INSTRUCTION_PAGES,
            "{kernel_at:#x}"
        );
    }
}

#[test]
fn each_hart_s_kernel_s_table_fits_the_bound_and_needs_what_is_counted() {
    for kernel in Domain::hart_kernels() {
        let table = PageTable::of(kernel).unwrap();
        let used = (0..PAGE_TABLE_PAGES)
            .filter(|nth| !matches!(table.plan.kind(*nth), Some(Kind::Unused)))
            .count();
        assert_eq!(used, super::used(kernel), "{kernel:?}");
        assert_eq!(table.plan.middle(Region::Kernel), Some(KERNEL_MIDDLE));
        assert!(PageTable::bounded(kernel, KERNEL_AT, used).is_ok());
        assert_eq!(
            PageTable::bounded(kernel, KERNEL_AT, used - 1).map(|_| ()),
            Err(Unfit::TooManyTables { needs: used }),
            "{kernel:?}"
        );
        // Across 2 MiB its code and stack need a second last-level table, and still
        // fit.
        assert_eq!(
            PageTable::bounded(kernel, ACROSS, used).map(|_| ()),
            Err(Unfit::TooManyTables { needs: used + 1 }),
            "{kernel:?}"
        );
        assert!(built(kernel, ACROSS).is_ok());
    }
}
