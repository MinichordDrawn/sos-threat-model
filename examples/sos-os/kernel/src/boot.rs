//! What the kernel's memory holds before the first period. `protocol.md`, "Slots and
//! labels"; `design.md`, "What nothing watches", beginning: whatever fills the instances
//! at boot is looked at by nothing. `spaces.md`, "What each domain can touch": boot fills
//! every place first, with translation off.
//!
//! Boot is no entry and has no writer, so it is not a write through the store: every
//! name's place in its page is filled from `period`'s `at_boot`, through `write`, the one
//! routine every write goes through. But not a real thing's, nor a member's reference of
//! one: the link put each domain's code in its pages, boot's building of the tables makes
//! the tables, and boot's copy, `references`, then copies each to its references. The fill
//! goes through `OnePage::all`, the names that lie in one page, so it has no real name to
//! hand `at_boot`.
//! `spaces.md`, "Code and page tables become real": boot "writes no real thing".
//!
//! The machine's program's stored things are filled the same way, from
//! `period::program`'s `program_at_boot` for the program's row (`records/briefs/133`,
//! decided 6): every name of the program but its pieces' code and page tables and the OS
//! members' references of them, its real things, which the link, the tables and the copy
//! make as the kernel's scope's.

use crate::description::Clear;
use crate::named::Named;
use sos_pages::pages::{put, Pages};
use sos_pages::place::Place;
use sos_parts::one_page::OnePage;
use sos_parts::page::PAGE_LEN;
use sos_parts::program::{Name as ProgramName, MACHINE_PROGRAM};
use sos_period::at_boot;
use sos_period::program::program_at_boot;

/// That every name's place but a real thing's and a reference of one is filled: what
/// building the page tables is handed, so the fill is the first link of boot's chain and
/// cannot be left out or moved. Only [`fill`] makes one, and building the tables uses it
/// up:
///
/// ```compile_fail,E0423
/// let _ = sos_kernel::boot::Filled(());
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Filled(());

/// Fills every name's place in `pages` with what it holds at boot, but a real thing's and a
/// member's reference of one, and says so with a [`Filled`]. Gives back the first name
/// whose place could not be filled otherwise; the places before it are filled.
///
/// It takes the [`Clear`] that only boot's look at the machine's description gives, so
/// nothing is written to memory before that look, nor without it:
///
/// ```compile_fail,E0061
/// let mut pages = sos_pages::fake::Fake::filled(0);
/// let _ = sos_kernel::boot::fill(&mut pages);
/// ```
///
/// and it takes it by value, and there is one, so it fills once:
///
/// ```compile_fail,E0382
/// use sos_kernel::description::Clear;
/// fn twice(pages: &mut sos_pages::fake::Fake, clear: Clear) {
///     let _first = sos_kernel::boot::fill(pages, clear);
///     let _second = sos_kernel::boot::fill(pages, clear);
/// }
/// ```
///
/// Boot hands it the `Clear` of the first link of its chain, by `started::Link::then`.
///
/// It fills the machine's program's stored things too, as `period::program`'s boot does
/// (`records/briefs/133`, decided 6): every name of the program that lies in one page, from
/// `program_at_boot` for the program's row, through the same one routine. A piece's code
/// and page table, and an OS member's reference of one, are the program's real things, and
/// the fill writes none of them.
pub fn fill(pages: &mut dyn Pages, _clear: Clear) -> Result<Filled, Named> {
    // Every name but those lies inside one page, so a page's worth of bytes holds any of
    // them.
    let mut held = [0; PAGE_LEN];
    for one in OnePage::all() {
        let name = one.name();
        let place = Place::of(name);
        let bytes = held.get_mut(..place.length()).ok_or(name)?;
        at_boot(one, bytes).map_err(|_| name)?;
        put(pages, place, bytes).map_err(|_| name)?;
    }
    for name in ProgramName::all().filter(|name| !name.is_large()) {
        let place = Place::of_program(name);
        let bytes = held.get_mut(..place.length()).ok_or(name)?;
        program_at_boot(MACHINE_PROGRAM, name, bytes).map_err(|_| name)?;
        put(pages, place, bytes).map_err(|_| name)?;
    }
    Ok(Filled(()))
}

/// Memory as boot leaves it, with translation off as boot runs, for the tests on the host:
/// `pages` filled, every table built, and every real thing copied to its references, in
/// boot's order, each handed what the one before gives. A refusal of any of them fails the test.
#[cfg(test)]
pub(crate) fn booted(mut pages: sos_pages::fake::Fake) -> sos_pages::fake::Fake {
    let referenced = crate::description::where_1280_mib_puts_it()
        .and_then(|clear| fill(&mut pages, clear).ok())
        .and_then(|filled| crate::table::build(&mut pages, filled).ok())
        .and_then(|built| crate::references::copy(&mut pages, crate::held::as_built(built)).ok());
    assert!(referenced.is_some(), "boot was refused");
    pages
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::description::where_1280_mib_puts_it;
    use sos_pages::fake::Fake;
    use sos_pages::store::Memory;
    use sos_parts::map::Name;
    use sos_parts::paged::WORD_LEN;
    use sos_parts::program::MACHINE;
    use sos_period::program::ProgramStore;
    use sos_period::{Seen, Store};

    /// Bytes no place holds at boot, to fill memory with before boot fills it.
    const NOISE: u8 = 0xEE;

    #[test]
    fn every_name_but_a_real_one_reads_through_the_store_as_period_s_boot_gives_it() {
        let mut pages = Fake::filled(NOISE);
        assert_eq!(
            fill(&mut pages, where_1280_mib_puts_it().unwrap()),
            Ok(Filled(()))
        );
        let memory = Memory::without_device(&mut pages);
        for one in OnePage::all() {
            let name = one.name();
            let mut want = [0; 128];
            let want = &mut want[..Place::of(name).length()];
            at_boot(one, want).unwrap();
            if want.len() == WORD_LEN {
                assert_eq!(memory.word(name).unwrap(), want, "{name:?}");
            } else {
                let mut held = [0; 128];
                let held = &mut held[..want.len()];
                assert_eq!(memory.twice(name, held), Ok(Seen::There), "{name:?}");
                assert_eq!(held, want, "{name:?}");
            }
        }
    }

    /// `records/briefs/133`, decided 6: boot fills the program's stored things as
    /// `period::program`'s boot does: every name of the machine's program that lies in one
    /// page reads through the store as `program_at_boot` gives it for the program's row, and
    /// no piece's code or page table, nor a reference of one, is written by the fill.
    #[test]
    fn every_name_of_the_program_but_a_large_one_reads_as_period_s_program_s_boot_gives_it() {
        let mut pages = Fake::filled(NOISE);
        assert_eq!(
            fill(&mut pages, where_1280_mib_puts_it().unwrap()),
            Ok(Filled(()))
        );
        let row = MACHINE.program().unwrap();
        let memory = Memory::without_device(&mut pages);
        let mut filled = 0;
        // As long as the longest such name, a slot's bytes, its state and its rows
        // (`records/briefs/141`, decided 2).
        const LONGEST: usize = sos_parts::program::VALUE_LEN;
        for name in ProgramName::all().filter(|name| !name.is_large()) {
            let mut want = [0; LONGEST];
            let want = &mut want[..name.place().length()];
            program_at_boot(row, name, want).unwrap();
            if want.len() == WORD_LEN {
                assert_eq!(memory.program_word(name).unwrap(), want, "{name:?}");
            } else {
                let mut held = [0; LONGEST];
                let held = &mut held[..want.len()];
                assert_eq!(
                    memory.program_twice(name, held),
                    Ok(Seen::There),
                    "{name:?}"
                );
                assert_eq!(held, want, "{name:?}");
            }
            filled += 1;
        }
        assert_eq!(filled, ProgramName::all().count() - 10 * (1 + 3));
        for name in ProgramName::all().filter(|name| name.is_large()) {
            let bytes = pages.program_name(name);
            assert!(bytes.iter().all(|byte| *byte == NOISE), "{name:?}");
        }
    }

    #[test]
    fn boot_fills_every_byte_of_every_name() {
        let mut one = Fake::filled(NOISE);
        let mut other = Fake::filled(!NOISE);
        fill(&mut one, where_1280_mib_puts_it().unwrap()).unwrap();
        fill(&mut other, where_1280_mib_puts_it().unwrap()).unwrap();
        for name in Name::all().filter(|name| name.real().is_none()) {
            assert_eq!(one.name(name), other.name(name), "{name:?}");
        }
    }

    #[test]
    fn boot_writes_each_name_at_its_page_and_nothing_between_them() {
        let mut pages = Fake::filled(NOISE);
        fill(&mut pages, where_1280_mib_puts_it().unwrap()).unwrap();
        // Noise with every name's place taken from what boot left, the kernel's scope's and
        // the program's: the same as what boot left only if boot wrote nothing outside the
        // names' places.
        let mut names_alone = Fake::filled(NOISE);
        for name in Name::all() {
            let bytes = pages.name(name);
            names_alone.edit(name, |held| held.copy_from_slice(&bytes));
        }
        for name in ProgramName::all() {
            let bytes = pages.program_name(name);
            names_alone.program_edit(name, |held| held.copy_from_slice(&bytes));
        }
        assert_eq!(names_alone, pages, "boot wrote outside every name's place");
        assert_ne!(pages, Fake::filled(NOISE));
    }

    #[test]
    fn boot_s_fill_writes_no_real_thing_and_no_reference_of_one() {
        let mut pages = Fake::filled(NOISE);
        assert_eq!(
            fill(&mut pages, where_1280_mib_puts_it().unwrap()),
            Ok(Filled(()))
        );
        let mut real = 0;
        for name in Name::all().filter(|name| name.real().is_some()) {
            assert!(
                pages.name(name).iter().all(|byte| *byte == NOISE),
                "{name:?}"
            );
            real += 1;
        }
        // All twenty fixed things and each member's reference of each.
        assert_eq!(real, 20 * 4);
    }
}
