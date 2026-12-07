//! Memory as the kernel's boot leaves it, for the tests on the host. `spaces.md`, "Code and
//! page tables become real": the link puts each domain's code in its pages, boot fills every
//! other place, builds the tables and copies each real thing to its three references.
//!
//! The tests here stand in for the link and the tables with a byte of each real thing's own
//! through its run, put by hand, and then do as boot does: every name but the real ones
//! filled from `at_boot` through the one way to write a place, and every real thing copied
//! to each member's reference of it through the one way to copy one.

use sos_pages::fake::Fake;
use sos_pages::pages::{copy, put};
use sos_pages::place::Place;
use sos_pages::store::{Unanswered, WayIn};
use sos_parts::input::TYPED;
use sos_parts::map::Name;
use sos_parts::one_page::OnePage;
use sos_parts::program::{Fixed as ProgramFixed, Name as ProgramName, MACHINE};
use sos_parts::real::Real;
use sos_period::program::program_at_boot;
use sos_period::{at_boot, Period};
use sos_types::{Third, Tick};

/// The firmware's read as the tests type: in the first period a space, which chooses
/// the machine's program, Bonk, from the menu shown at boot, so that it is shown from round 1 and
/// steps from period 2 (`records/briefs/138`); in any later period nothing.
pub(crate) struct Typing {
    /// Whether the period is the first.
    first: bool,
}

impl Typing {
    /// What the tests type in `now`.
    pub(crate) fn in_period(now: Period) -> Typing {
        Typing {
            first: now.tick() == Tick::new(1),
        }
    }
}

impl WayIn for Typing {
    fn read(&mut self, into: &mut [u8; TYPED]) -> Result<usize, Unanswered> {
        if self.first {
            into[0] = b' ';
            Ok(1)
        } else {
            Ok(0)
        }
    }
}

/// Memory as the kernel's boot leaves it, with each real thing a byte of its own, and every
/// other byte 0.
pub(crate) fn booted() -> Fake {
    let mut pages = Fake::filled(0);
    for one in OnePage::all() {
        let place = Place::of(one.name());
        let mut bytes = [0; 128];
        let bytes = &mut bytes[..place.length()];
        at_boot(one, bytes).unwrap();
        put(&mut pages, place, bytes).unwrap();
    }
    for (k, real) in Real::all().enumerate() {
        let thing = Name::Fixed(real.fixed());
        pages.edit(thing, |held| held.fill(u8::try_from(k + 1).unwrap()));
        for member in Third::ALL {
            let reference = Name::Reference {
                member,
                of: real.fixed(),
            };
            copy(&mut pages, Place::of(thing), Place::of(reference)).unwrap();
        }
    }
    // The machine's program, as boot leaves it too (`records/briefs/133`, decided 6): every
    // name of it in one page as `period::program` fills it, each piece's code and page table
    // a byte of its own, and each OS member's reference a copy of it.
    let row = MACHINE.program().unwrap();
    for name in ProgramName::all().filter(|name| !name.is_large()) {
        let place = Place::of_program(name);
        // As long as the longest such name, a slot's bytes, its state and its rows
        // (`records/briefs/141`, decided 2).
        let mut bytes = [0; sos_parts::program::VALUE_LEN];
        let bytes = &mut bytes[..place.length()];
        program_at_boot(row, name, bytes).unwrap();
        put(&mut pages, place, bytes).unwrap();
    }
    for (k, fixed) in ProgramFixed::all().enumerate() {
        let thing = ProgramName::Fixed(fixed);
        pages.program_edit(thing, |held| held.fill(u8::try_from(k + 0x41).unwrap()));
        for member in Third::ALL {
            let reference = ProgramName::Reference { member, of: fixed };
            copy(
                &mut pages,
                Place::of_program(thing),
                Place::of_program(reference),
            )
            .unwrap();
        }
    }
    pages
}
