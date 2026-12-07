//! Tests of the first table compared before a user piece is entered: what it is compared
//! with comes from `parts` and the link alone; the table as boot builds it is the same;
//! one changed bit of any entry of any user domain's first table differs; and so does a
//! table that cannot be read.

use super::*;
use crate::agreed::{Agreed, Agreement};
use crate::boot::fill;
use crate::description::where_1280_mib_puts_it;
use crate::harts::CARRIERS;
use crate::routine::{Handed, Own};
use crate::table::build;
use crate::way_in::Registers;
use sos_pages::apart::Apart;
use sos_pages::fake::{Fake, Short, Tables};
use sos_pages::pages::{put, Key, Lying};
use sos_pages::store::Memory;
use sos_parts::address::{Region, ENTRIES, REGION_LEN};
use sos_parts::domain::Domain;
use sos_parts::page_table::PageTable;
use sos_types::Hart;

/// Where the middle table of `hart`'s kernel lies, as that kernel works it out.
fn middle_of(hart: Hart) -> u64 {
    Handed::of(&CARRIERS, hart).unwrap().middle
}

/// Where the middle table of the kernel of the hart that enters `user` lies: what its first
/// table points at.
fn middle(user: User) -> u64 {
    middle_of(user.domain().entered_by().unwrap())
}

/// Every user domain.
fn users() -> impl Iterator<Item = User> {
    Domain::users().map(|domain| User::of(domain).unwrap())
}

/// The place of `user`'s first table, its whole page.
fn first(user: User) -> Place {
    Place::of_table(user.domain(), ROOT).unwrap()
}

/// The word entry `index` of `user`'s first table holds in `pages`.
fn word_at(pages: &Tables, user: User, index: usize) -> u64 {
    let bytes = pages.kept_of(first(user).page());
    let at = index * ENTRY_LEN;
    u64::from_le_bytes(bytes[at..at + ENTRY_LEN].try_into().unwrap())
}

/// Puts `word` in entry `index` of `user`'s first table in `pages`, low byte first, by
/// putting the whole page again with every other entry as it was.
fn put_word(pages: &mut Tables, user: User, index: usize, word: u64) {
    let mut bytes = [0; PAGE_LEN];
    bytes.copy_from_slice(&pages.kept_of(first(user).page()));
    let at = index * ENTRY_LEN;
    bytes[at..at + ENTRY_LEN].copy_from_slice(&word.to_le_bytes());
    put(pages, first(user), &bytes).unwrap();
}

/// Every page table built into its pages as boot builds them, over noise, after boot's
/// fill.
fn as_boot_builds() -> Tables {
    let mut pages = Tables::filled(0xEE);
    let filled = fill(&mut pages, where_1280_mib_puts_it().unwrap()).unwrap();
    build(&mut pages, filled).unwrap();
    pages
}

/// The own of the kernel of the hart that enters `user`.
fn own_of(user: User) -> Own {
    Own::of(user.domain().entered_by().unwrap()).unwrap()
}

/// `user`, as the kernel of the hart that enters it holds it.
fn enters(user: User) -> Enters {
    Enters::of(&own_of(user), user).unwrap()
}

/// The domain `enters` holds, as the first comparison finds it over memory whose every
/// byte is one, where every thing equals every reference of it: what the second comparison
/// is made from.
fn agreed_of(enters: &Enters) -> Agreed {
    let mut pages = Fake::filled(0x5A);
    match crate::agreed::compared(&Memory::without_device(&mut pages), enters) {
        Agreement::Agreed(agreed) => Some(agreed),
        Agreement::Refused | Agreement::NoWayIn | Agreement::Stopped(_) => None,
    }
    .unwrap()
}

/// `user` agreed, as the kernel of the hart that enters it holds it.
fn agreed(user: User) -> Agreed {
    agreed_of(&enters(user))
}

/// What `user`'s first table must hold, to the kernel of the hart that enters it, made from
/// `user` agreed.
fn expected(user: User) -> Expected {
    Expected::of(agreed(user))
}

#[test]
fn a_kernel_holds_a_domain_to_be_entered_only_where_its_hart_enters_it() {
    let mut held = [0; 4];
    for hart in Hart::ALL {
        let own = Own::of(hart).unwrap();
        for user in users() {
            let enters = Enters::of(&own, user);
            let its = user.domain().entered_by() == Some(hart);
            assert_eq!(enters.is_some(), its, "{hart:?} {user:?}");
            if let Some(enters) = enters {
                assert_eq!(enters.user(), user, "{hart:?}");
                held[hart.index()] += 1;
            }
        }
    }
    assert_eq!(held, [2, 1, 2, 1]);
}

/// What the second comparison makes for `user` where its first table is the one expected:
/// what the way in takes, with the registers to enter that domain.
fn same(user: User) -> Compared {
    Compared::Same(Admitted {
        registers: Registers::of(user).unwrap(),
    })
}

/// A leaf of a gigabyte for user mode over the machine's memory, to read, write and run,
/// accessed and dirty: what the check of the way in put in a step's first table.
const USER_GIGABYTE: u64 = (0x8000_0000 >> 12 << 10) | 0b1101_1111;

#[test]
fn the_fixed_word_of_a_hart_s_kernel_is_the_entry_every_first_table_of_a_domain_it_enters_holds() {
    // Every user domain's table, each with its own row and no owner's, and each hart's
    // kernel's own.
    for user in users() {
        let table = PageTable::of(user.domain()).unwrap();
        let words = table.page(ROOT).unwrap();
        assert_eq!(
            words[Region::Kernel.entry()],
            fixed(middle(user)),
            "{table:?}"
        );
    }
    for hart in Hart::ALL {
        let table = PageTable::of(Domain::HartKernel(hart)).unwrap();
        let words = table.page(ROOT).unwrap();
        let want = fixed(middle_of(hart));
        assert_eq!(words[Region::Kernel.entry()], want, "{table:?}");
    }
    // Each user domain's points at its entering hart's kernel's, and at no other kernel's.
    for user in users() {
        let others = Hart::ALL
            .into_iter()
            .filter(|hart| Some(*hart) != user.domain().entered_by());
        for other in others {
            assert_ne!(middle(user), middle_of(other), "{user:?} {other:?}");
        }
    }
}

#[test]
fn each_kernel_expects_of_each_domain_it_enters_that_domain_s_first_table_and_of_no_other() {
    let pages = as_boot_builds();
    let mut entered = [0; 4];
    for hart in Hart::ALL {
        let own = Own::of(hart).unwrap();
        for user in users() {
            // Of a domain another hart enters, the kernel can make no expected table.
            let Some(enters) = Enters::of(&own, user) else {
                assert_ne!(user.domain().entered_by(), Some(hart), "{user:?}");
                continue;
            };
            let expected = Expected::of(agreed_of(&enters));
            let words = PageTable::of(user.domain()).unwrap().page(ROOT).unwrap();
            let (entries, _) = expected.bytes().as_chunks::<ENTRY_LEN>();
            let built = entries
                .iter()
                .zip(words)
                .all(|(at, word)| u64::from_le_bytes(*at) == word);
            assert!(built, "{hart:?} {user:?}");
            assert_eq!(compared(&pages, &expected), same(user), "{hart:?} {user:?}");
            entered[hart.index()] += 1;
        }
    }
    assert_eq!(entered, [2, 1, 2, 1]);
}

#[test]
fn the_fixed_word_is_valid_points_at_the_middle_table_and_is_no_leaf() {
    let middle = middle_of(Hart::H2);
    let word = fixed(middle);
    assert_eq!(
        word & 0x3FF,
        0b1,
        "valid, and not read, write, run, user or global"
    );
    assert_eq!((word >> 10) << 12, middle);
    assert_eq!(fixed(0x8020_3000), (0x8020_3000 >> 12 << 10) | 1);
    assert_eq!(fixed(0), 1);
}

#[test]
fn the_words_the_build_wrote_are_those_parts_gives_each_user_domain_in_order() {
    // The kernel's scope's six and the program's five (`records/briefs/135`, decided 4).
    assert_eq!(FROM_PARTS.len(), Domain::entered().count());
    assert_eq!(FROM_PARTS.len(), 11);
    for (domain, from_parts) in Domain::entered().zip(FROM_PARTS) {
        let words = PageTable::of(domain).unwrap().page(ROOT).unwrap();
        assert_eq!(from_parts.table, words[Region::Table.entry()], "{domain:?}");
        assert_eq!(from_parts.own, words[Region::Own.entry()], "{domain:?}");
    }
}

#[test]
fn what_is_expected_is_the_first_table_parts_gives_each_user_domain_low_byte_first() {
    for user in users() {
        let words = PageTable::of(user.domain()).unwrap().page(ROOT).unwrap();
        let bytes = expected(user);
        let (entries, rest) = bytes.bytes().as_chunks::<ENTRY_LEN>();
        assert!(rest.is_empty());
        assert_eq!(entries.len(), ENTRIES);
        for (index, (at, word)) in entries.iter().zip(words).enumerate() {
            assert_eq!(u64::from_le_bytes(*at), word, "{user:?} entry {index}");
        }
    }
}

#[test]
fn what_is_expected_has_the_three_regions_entries_and_every_other_entry_zero() {
    for user in users() {
        let bytes = expected(user);
        let (entries, _) = bytes.bytes().as_chunks::<ENTRY_LEN>();
        for (index, at) in entries.iter().enumerate() {
            let word = u64::from_le_bytes(*at);
            let region = Region::ALL.into_iter().find(|r| r.entry() == index);
            match region {
                Some(Region::Kernel) => assert_eq!(word, fixed(middle(user)), "{user:?}"),
                Some(Region::Table | Region::Own) => {
                    // A pointer to a lower table of the domain's own: valid alone of the
                    // flags.
                    assert_eq!(word & 0x3FF, 0b1, "{user:?} entry {index}");
                }
                None => assert_eq!(word, 0, "{user:?} entry {index}"),
            }
        }
    }
}

#[test]
fn the_kernel_s_entry_is_its_hart_s_own_middle_table_s_and_the_others_are_parts_s() {
    for (number, user) in users().enumerate() {
        let here = expected(user);
        let (here, _) = here.bytes().as_chunks::<ENTRY_LEN>();
        let at = |region: Region| u64::from_le_bytes(here[region.entry()]);
        let middle = own_of(user).handed().middle;
        assert_eq!(at(Region::Kernel), fixed(middle), "{user:?}");
        assert_eq!(at(Region::Table), FROM_PARTS[number].table, "{user:?}");
        assert_eq!(at(Region::Own), FROM_PARTS[number].own, "{user:?}");
    }
}

#[test]
fn every_user_domain_is_expected_to_hold_a_table_of_its_own() {
    for (k, one) in users().enumerate() {
        for other in users().skip(k + 1) {
            assert_ne!(expected(one), expected(other), "{one:?} {other:?}");
        }
    }
}

#[test]
fn the_held_bytes_are_the_whole_first_table_of_that_user_and_no_other() {
    let mut pages = Tables::filled(0);
    for (k, user) in users().enumerate() {
        for index in 0..ENTRIES {
            let word = u64::try_from(k * ENTRIES + index).unwrap();
            put_word(&mut pages, user, index, word);
        }
    }
    for (k, user) in users().enumerate() {
        let held = pages.kept_of(first(user).page());
        assert_eq!(held.len(), PAGE_LEN, "{user:?}");
        let (entries, _) = held.as_chunks::<ENTRY_LEN>();
        for (index, at) in entries.iter().enumerate() {
            let want = u64::try_from(k * ENTRIES + index).unwrap();
            assert_eq!(u64::from_le_bytes(*at), want, "{user:?} entry {index}");
        }
    }
}

#[test]
fn the_table_as_boot_builds_it_is_the_same_for_every_user_domain() {
    let pages = as_boot_builds();
    for user in users() {
        assert_eq!(compared(&pages, &expected(user)), same(user), "{user:?}");
    }
}

#[test]
fn what_it_is_compared_with_is_of_the_domain_that_agreed_and_its_registers_go_on_to_the_way_in() {
    let pages = as_boot_builds();
    for user in users() {
        let expected = expected(user);
        assert_eq!(expected.user(), user);
        let admitted = match compared(&pages, &expected) {
            Compared::Same(admitted) => Some(*admitted.registers()),
            Compared::Differs => None,
        };
        assert_eq!(admitted, Registers::of(user), "{user:?}");
    }
}

#[test]
fn one_changed_bit_of_any_entry_of_any_user_domain_s_first_table_differs() {
    let mut pages = as_boot_builds();
    let mut count = 0;
    for user in users() {
        let want = expected(user);
        for index in 0..ENTRIES {
            let was = word_at(&pages, user, index);
            for bit in 0..u64::BITS {
                let changed = was ^ 1 << bit;
                put_word(&mut pages, user, index, changed);
                assert_eq!(
                    compared(&pages, &want),
                    Compared::Differs,
                    "{user:?} entry {index} bit {bit}"
                );
                count += 1;
            }
            put_word(&mut pages, user, index, was);
            assert_eq!(compared(&pages, &want), same(user));
        }
    }
    assert_eq!(count, 6 * ENTRIES * 64);
}

#[test]
fn a_change_in_another_domain_s_table_is_not_this_domain_s() {
    let mut pages = as_boot_builds();
    for (k, changed) in users().enumerate() {
        for index in [0, Region::Own.entry(), Region::Kernel.entry(), ENTRIES - 1] {
            let was = word_at(&pages, changed, index);
            put_word(&mut pages, changed, index, !was);
            for (j, user) in users().enumerate() {
                let want = if j == k {
                    Compared::Differs
                } else {
                    same(user)
                };
                let found = compared(&pages, &expected(user));
                assert_eq!(found, want, "{changed:?} entry {index}, {user:?}");
            }
            put_word(&mut pages, changed, index, was);
        }
    }
}

#[test]
fn the_check_s_gigabyte_leaf_for_user_mode_in_an_empty_entry_differs() {
    // The check of the way in put it in a fourth entry of a step's first table; here in
    // every entry that is zero, of every user domain.
    let mut pages = as_boot_builds();
    const { assert!(0x8000_0000 % REGION_LEN == 0) };
    let mut count = 0;
    for user in users() {
        let want = expected(user);
        for index in 0..ENTRIES {
            if word_at(&pages, user, index) != 0 {
                continue;
            }
            put_word(&mut pages, user, index, USER_GIGABYTE);
            let found = compared(&pages, &want);
            assert_eq!(found, Compared::Differs, "{user:?} entry {index}");
            put_word(&mut pages, user, index, 0);
            count += 1;
        }
    }
    assert_eq!(count, 6 * (ENTRIES - 3));
}

#[test]
fn a_table_that_cannot_be_read_or_is_not_a_whole_page_differs() {
    for user in users() {
        let want = expected(user);
        assert_eq!(compare(None, &want), Compared::Differs, "{user:?}");
        let whole = want.bytes();
        assert_eq!(compare(Some(&whole[..]), &want), same(user));
        for short in [0, ENTRY_LEN, PAGE_LEN - 1] {
            let found = compare(Some(&whole[..short]), &want);
            assert_eq!(found, Compared::Differs, "{user:?} {short}");
        }
        let mut longer = [0; PAGE_LEN + 1];
        longer[..PAGE_LEN].copy_from_slice(whole);
        let found = compare(Some(&longer[..]), &want);
        assert_eq!(found, Compared::Differs, "{user:?}");
    }
}

/// Memory that gives no place to read or write: no first table can be read from it.
struct Nowhere;

impl Pages for Nowhere {
    fn read(&self, _: Place) -> Option<Lying<'_>> {
        None
    }

    fn place(&mut self, _: Place, _: Key) -> Option<Lying<'_>> {
        None
    }

    fn pair(&mut self, _: Apart, _: Key) -> Option<(Lying<'_>, Lying<'_>)> {
        None
    }
}

#[test]
fn a_first_table_that_cannot_be_read_where_it_lies_admits_nobody() {
    // Memory too short to hold any first table, whose routines refuse the place, and memory
    // that has no place for it at all.
    let short = Short::of(9, 0);
    for user in users() {
        let want = expected(user);
        assert_eq!(compared(&short, &want), Compared::Differs, "{user:?}");
        assert_eq!(compared(&Nowhere, &want), Compared::Differs, "{user:?}");
    }
}

#[test]
fn a_table_of_every_byte_one_value_differs() {
    for byte in [0x00, 0xEE, 0xFF] {
        let pages = Tables::filled(byte);
        for user in users() {
            let found = compared(&pages, &expected(user));
            assert_eq!(found, Compared::Differs, "{byte:#x} {user:?}");
        }
    }
}
