//! Boot's copy of every real thing to each member's reference of it. `spaces.md`, "Code and
//! page tables become real": "Boot copies each real thing to its three references, with
//! translation off, after the page tables are built. It writes no real thing: the link put
//! the code where it lies, and boot's own building made the tables."
//!
//! [`copy`] is handed the [`Held`] that boot's hold of every laid image gives, which takes
//! in turn what building every table gives: so it cannot come before the tables whose bytes
//! it copies, nor before every image boot was laid with is held to the file its build laid,
//! and no reference is made of an image boot has not held (`records/briefs/69`, decided 2).
//! It gives back a [`Referenced`], which only it makes and which boot's reading of the
//! kernels takes, so it cannot come after. It writes the
//! references alone, each one whole through `pages::copy`, the one way to copy a place,
//! from the thing where it lies: nothing holds a thing's bytes between, and no real thing is
//! ever the place written. Every fixed thing is real (`harts.md`, step 8), so this copy makes
//! all sixty references, each a whole run as long as its thing, the four kernels' code and
//! page tables among them; boot's fill fills no reference. Then the machine's program's: each
//! of its five pieces' code and page table to each OS member's reference of it, thirty more
//! (`records/briefs/133`, decided 6).

use crate::held::Held;
use crate::named::Named;
use sos_pages::pages::{copy as copy_place, Pages};
use sos_pages::place::Place;
use sos_parts::map::Name;
use sos_parts::program::{Fixed as ProgramFixed, Name as ProgramName};
use sos_parts::real::Real;
use sos_types::Third;

/// That every member's reference of every real thing is a copy of the thing: what boot's
/// look at the kernels and the programs is handed. Only [`copy`] makes one.
#[derive(Debug, PartialEq, Eq)]
pub struct Referenced(());

/// Copies every real thing, in the order of their ids, to each member's reference of it, in
/// member order, once every table is built and every laid image held, which `_held` shows.
/// Says so with a [`Referenced`], and gives back the first reference that could not be
/// written otherwise; the references before it are written.
///
/// It takes the `Held` that only the hold gives, so what building the tables gives is not
/// enough:
///
/// ```compile_fail,E0308
/// fn unheld(pages: &mut sos_pages::fake::Fake, built: sos_kernel::table::Built) {
///     let _ = sos_kernel::references::copy(pages, built);
/// }
/// ```
pub fn copy(pages: &mut dyn Pages, _held: Held) -> Result<Referenced, Named> {
    for real in Real::all() {
        let thing = Place::of(Name::Fixed(real.fixed()));
        for member in Third::ALL {
            let reference = Name::Reference {
                member,
                of: real.fixed(),
            };
            copy_place(pages, thing, Place::of(reference)).map_err(|_| reference)?;
        }
    }
    // The machine's program's real things, each piece's code and page table, to each OS
    // member's reference of it (`records/briefs/133`, decided 6).
    for fixed in ProgramFixed::all() {
        let thing = Place::of_program(ProgramName::Fixed(fixed));
        for member in Third::ALL {
            let reference = ProgramName::Reference { member, of: fixed };
            copy_place(pages, thing, Place::of_program(reference)).map_err(|_| reference)?;
        }
    }
    Ok(Referenced(()))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    extern crate alloc;

    use super::*;
    use crate::boot::fill;
    use crate::description::where_1280_mib_puts_it;
    use crate::held::as_built;
    use crate::table::build;
    use alloc::vec::Vec;
    use sos_pages::apart::Apart;
    use sos_pages::fake::Tables;
    use sos_pages::pages::{put, Key, Lying};
    use sos_parts::one_page::OnePage;

    /// Bytes no place holds at boot.
    const NOISE: u8 = 0xEE;

    /// Memory as the kernel is loaded: noise everywhere, and each user domain's code, and the
    /// kernel's, bytes of their own in their pages, as the link puts them there.
    fn loaded() -> Tables {
        let mut pages = Tables::filled(NOISE);
        for (k, real) in Real::all().enumerate() {
            let bytes: Vec<u8> = (0..real.length())
                .map(|at| u8::try_from((at + 7 * k) % 251).unwrap())
                .collect();
            put(&mut pages, Place::of(Name::Fixed(real.fixed())), &bytes).unwrap();
        }
        // And each of the program's pieces' code, as the link puts it there too.
        for (k, fixed) in ProgramFixed::all().enumerate() {
            if fixed.kind() != sos_parts::fixed::Kind::Code {
                continue;
            }
            let bytes: Vec<u8> = (0..fixed.length())
                .map(|at| u8::try_from((at + 5 * k + 3) % 251).unwrap())
                .collect();
            put(
                &mut pages,
                Place::of_program(ProgramName::Fixed(fixed)),
                &bytes,
            )
            .unwrap();
        }
        pages
    }

    /// Memory as boot leaves it, with translation off as boot runs: filled, every table
    /// built, and every reference copied.
    fn booted() -> (Tables, Result<Referenced, Named>) {
        let mut pages = loaded();
        let filled = fill(&mut pages, where_1280_mib_puts_it().unwrap()).unwrap();
        let built = build(&mut pages, filled).unwrap();
        let referenced = copy(&mut pages, as_built(built));
        (pages, referenced)
    }

    #[test]
    fn boot_leaves_every_reference_equal_to_its_thing_as_it_lies_on_its_real_pages() {
        let (pages, referenced) = booted();
        assert_eq!(referenced, Ok(Referenced(())));
        for real in Real::all() {
            // The thing as it lies on its own code or page-table pages, page by page.
            let mut lying = Vec::new();
            for nth in 0..real.pages() {
                let page = sos_parts::page::Page::of(real.holds(nth)).unwrap();
                lying.extend_from_slice(&pages.kept_of(page));
            }
            assert_eq!(lying.len(), real.length());
            assert!(pages.name(Name::Fixed(real.fixed())) == lying.as_slice());
            for member in Third::ALL {
                let reference = pages.name(Name::Reference {
                    member,
                    of: real.fixed(),
                });
                assert!(reference == lying.as_slice(), "{real:?} {member:?}");
            }
        }
    }

    #[test]
    fn boot_writes_no_real_thing_s_code_and_fills_no_name_of_a_real_thing() {
        let before = loaded();
        let (pages, _) = booted();
        let mut kernels = 0;
        for real in Real::all() {
            // A domain's code is the link's, and boot writes none of it, every hart's
            // kernel's among them. A page table is boot's own building's, which comes before
            // the copy.
            let code = Name::Fixed(real.fixed());
            if real.fixed().kind() == sos_parts::fixed::Kind::Code {
                assert!(pages.name(code) == before.name(code), "{real:?}");
                kernels += usize::from(!real.domain().is_user());
            }
            // Boot's fill fills only names in one page: no real thing, nor a reference of
            // one, is one.
            for name in core::iter::once(code).chain(Third::ALL.map(|member| Name::Reference {
                member,
                of: real.fixed(),
            })) {
                assert_eq!(OnePage::of(name), None, "{name:?}");
            }
        }
        assert_eq!(kernels, 4);
    }

    #[test]
    fn the_copy_writes_the_references_and_nothing_else() {
        let mut pages = loaded();
        let filled = fill(&mut pages, where_1280_mib_puts_it().unwrap()).unwrap();
        let built = build(&mut pages, filled).unwrap();
        let before = pages.clone();
        copy(&mut pages, as_built(built)).unwrap();
        // Put every reference back as it was, the kernel's scope's and the program's: the
        // pages are then as they were.
        let mut undone = pages.clone();
        for real in Real::all() {
            for member in Third::ALL {
                let name = Name::Reference {
                    member,
                    of: real.fixed(),
                };
                let was = before.name(name);
                undone.edit(name, |held| held.copy_from_slice(&was));
            }
        }
        for fixed in ProgramFixed::all() {
            for member in Third::ALL {
                let name = ProgramName::Reference { member, of: fixed };
                let was = before.program_name(name);
                undone.program_edit(name, |held| held.copy_from_slice(&was));
            }
        }
        assert_eq!(undone, before);
        assert_ne!(pages, before);
    }

    /// Memory that refuses the copy to one place.
    struct Refusing {
        pages: Tables,
        at: Place,
    }

    impl Pages for Refusing {
        fn read(&self, place: Place) -> Option<Lying<'_>> {
            self.pages.read(place)
        }

        fn place(&mut self, place: Place, key: Key) -> Option<Lying<'_>> {
            self.pages.place(place, key)
        }

        fn pair(&mut self, apart: Apart, key: Key) -> Option<(Lying<'_>, Lying<'_>)> {
            if apart.to() == self.at {
                None
            } else {
                self.pages.pair(apart, key)
            }
        }
    }

    #[test]
    fn a_reference_that_cannot_be_written_is_named_and_none_after_it_is_written() {
        let last = Real::all().last().unwrap();
        let name = Name::Reference {
            member: Third::Two,
            of: last.fixed(),
        };
        let mut pages = loaded();
        let filled = fill(&mut pages, where_1280_mib_puts_it().unwrap()).unwrap();
        let built = build(&mut pages, filled).unwrap();
        let mut refusing = Refusing {
            pages,
            at: Place::of(name),
        };
        assert_eq!(copy(&mut refusing, as_built(built)), Err(name.into()));
        assert!(refusing.pages.name(name).iter().all(|byte| *byte == NOISE));
    }

    /// `records/briefs/133`, decided 6: boot copies the machine's program's real things to
    /// the OS members' references: each piece's code and page table, as it lies on its own
    /// pages in the block of the hart that enters the piece, equals each OS member's
    /// reference of it, its whole run.
    #[test]
    fn boot_leaves_every_os_member_s_reference_of_the_program_s_things_equal_to_its_thing() {
        let (pages, referenced) = booted();
        assert_eq!(referenced, Ok(Referenced(())));
        let mut held = 0;
        for fixed in ProgramFixed::all() {
            let thing = pages.program_name(ProgramName::Fixed(fixed));
            assert_eq!(thing.len(), fixed.pages() * 4096, "{fixed:?}");
            // Not the noise the memory was filled with: the thing's own bytes, the link's or
            // the tables'.
            assert!(thing.iter().any(|byte| *byte != NOISE), "{fixed:?}");
            for member in Third::ALL {
                let reference = pages.program_name(ProgramName::Reference { member, of: fixed });
                assert!(reference == thing, "{fixed:?} {member:?}");
                held += 1;
            }
        }
        assert_eq!(held, 10 * 3);
    }
}
