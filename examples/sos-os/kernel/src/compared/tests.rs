//! The tests of `compared`: each hart's kernel's code and page table compared by the members
//! as real things, over memory as boot leaves it.
//!
//! The changes are made to the pages themselves, a page of a kernel's code or of its table,
//! and not to a name, so that they are made where the machine holds the thing whatever the
//! names say. Whole periods are run entry by entry, as the harts run them, over the store of
//! the pages.

extern crate alloc;

use alloc::vec::Vec;
use sos_pages::fake::Fake;
use sos_pages::pages::put;
use sos_pages::place::Place;
use sos_pages::store::Memory;
use sos_parts::domain::Domain;
use sos_parts::fixed::{Fixed, Kind, Owner};
use sos_parts::map::Name;
use sos_parts::page::{Holds, Page, KERNEL_CODE_PAGES, PAGE_LEN};
use sos_period::{run_entry, schedule, Period};
use sos_types::{Hart, Round, Third, Tick};

/// Memory as boot leaves it.
fn booted() -> Fake {
    crate::boot::booted(Fake::filled(0))
}

/// Runs every entry of `periods` over `memory`, in order, the send's piece among them.
fn periods(memory: &mut Fake, periods: core::ops::RangeInclusive<u64>) {
    for period in periods {
        let now = Period::new(Tick::new(period)).unwrap();
        for entry in schedule() {
            let _ = run_entry(&mut Memory::without_device(memory), now, entry);
        }
    }
}

/// Whether every hart's round number is `round`.
fn all_at(memory: &Fake, round: u64) -> bool {
    Hart::ALL
        .into_iter()
        .all(|hart| memory.name(Name::Round(hart)) == Round::new(round).encode())
}

/// The bytes of `pages` pages from `first`, copied out page by page as they lie.
fn lying(memory: &Fake, first: Page, pages: usize) -> Vec<u8> {
    (first.number()..first.number() + pages)
        .flat_map(|number| memory.kept_of(Page::at(number).unwrap()))
        .collect()
}

/// `place`, a large place of whole pages, with its byte `at` turned over where it lies.
fn turn(memory: &mut Fake, place: Place, at: usize) {
    let mut bytes = lying(memory, place.page(), place.length() / PAGE_LEN);
    bytes[at] ^= 0xFF;
    put(memory, place, &bytes).unwrap();
}

/// The places changed in each hart's kernel, with the byte turned over: its instructions,
/// a byte 50 pages in, past its first code page; and the fourth page of its page table.
fn changes(kernel: Domain) -> [(Place, usize); 2] {
    [
        (
            Place::of_hart_instructions(kernel).unwrap(),
            50 * PAGE_LEN + 8,
        ),
        (Place::of_table(kernel, 3).unwrap(), 16),
    ]
}

/// `protocol.md`: "A hart's kernel code or page table | any time | Found at the next first
/// look. Not put right." A byte of each of the four kernels' code or table changed after
/// period 1 recorded: no round is recorded after, and the byte stays changed.
#[test]
fn a_byte_of_each_hart_s_kernel_s_code_or_table_changed_is_found_and_never_put_right() {
    for hart in Hart::ALL {
        for (place, at) in changes(Domain::HartKernel(hart)) {
            let mut memory = booted();
            periods(&mut memory, 1..=1);
            assert!(all_at(&memory, 1), "{hart:?}: period 1 did not record");
            turn(&mut memory, place, at);
            let changed = lying(&memory, place.page(), place.length() / PAGE_LEN);
            periods(&mut memory, 2..=3);
            assert!(
                all_at(&memory, 1),
                "{hart:?} {place:?}: a round was recorded"
            );
            let after = lying(&memory, place.page(), place.length() / PAGE_LEN);
            assert!(after == changed, "{hart:?} {place:?}: it was put right");
        }
    }
}

/// `protocol.md`: "A member's reference | before the first look | It and the member that
/// checks it find it. No work. The member sets it from the other two." A byte of member 2's
/// reference of each kernel's code and of each kernel's table changed after period 1:
/// period 2 records nothing, its repair sets the reference again, byte for byte the kernel's
/// code as it lies on its own 128 pages or its table, and period 3 records.
#[test]
fn a_byte_of_a_member_s_reference_of_each_kernel_s_code_or_table_is_put_right_from_the_other_two() {
    for hart in Hart::ALL {
        let kernel = Domain::HartKernel(hart);
        for kind in Kind::ALL {
            let of = Fixed::of(Owner::Kernel(hart), kind).unwrap();
            let reference = Name::Reference {
                member: Third::Two,
                of,
            };
            let (first, pages) = match kind {
                Kind::Code => (
                    Holds::Code {
                        domain: kernel,
                        nth: 0,
                    },
                    KERNEL_CODE_PAGES,
                ),
                Kind::PageTable => (
                    Holds::PageTable {
                        domain: kernel,
                        nth: 0,
                    },
                    sos_parts::page::PAGE_TABLE_PAGES,
                ),
            };
            let thing = |memory: &Fake| lying(memory, Page::of(first).unwrap(), pages);
            let mut memory = booted();
            periods(&mut memory, 1..=1);
            assert!(
                memory.name(reference) == thing(&memory),
                "{hart:?} {kind:?}"
            );
            memory.edit(reference, |held| {
                let middle = held.len() / 2;
                held[middle] ^= 0xFF;
            });
            periods(&mut memory, 2..=2);
            assert!(all_at(&memory, 1), "{hart:?} {kind:?}: period 2 recorded");
            assert!(
                memory.name(reference) == thing(&memory),
                "{hart:?} {kind:?}"
            );
            periods(&mut memory, 3..=3);
            assert!(
                all_at(&memory, 2),
                "{hart:?} {kind:?}: period 3 did not record"
            );
        }
    }
}
