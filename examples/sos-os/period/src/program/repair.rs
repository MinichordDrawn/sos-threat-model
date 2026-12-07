//! A hart's repair for a program, after the kernel's in its own repair slice: on a member's
//! hart the OS member's references, then the hart's round number and its pieces' code and
//! page tables. `programs.md`, "Repair", and "A period, with a program", the repair row,
//! which puts the references last; `records/briefs/135` puts them first, so the machine
//! enters the member's domain once in the slice, for its step 4 and its references.
//!
//! Each is the kernel's scope's rule, said once, in the order they run: first, on a member's
//! hart, the OS member's reference of each of the program's things set from the other two
//! when they agree and its own differs, by the rule of step 4; then the hart's round number
//! for the program by the rule for round numbers that differ; and then a piece's code or page
//! table that the hart enters copied back from the references when two or more agree and it
//! differs, by the rule of repair's step 3. A bare program's value has one instance and
//! nothing puts it right.

use super::did::Repaired;
use super::read::{self, Compared};
use super::store::{copy, write, ProgramStore, Running};
use sos_parts::program::{Fixed, Name};
use sos_rules::program::numbers::{self, NumberRepair};
use sos_rules::repair::{fixed_repair, reference_repair, FixedRepair, ReferenceRepair};
use sos_types::{Hart, Third};

/// The kernel's piece of `hart`'s repair for the program: its round number, then the code
/// and page tables of the program's pieces it enters.
pub(super) fn kernel<S: ProgramStore>(
    store: &mut S,
    running: &Running,
    hart: Hart,
    repaired: &mut Repaired,
) -> Result<(), S::Stop> {
    if let NumberRepair::Take(round) = numbers::settle(hart, &read::rounds(store)?) {
        write(store, running, Name::Round(hart), &round.encode())?;
        repaired.took = Some(round);
    }
    for fixed in Fixed::all().filter(|fixed| fixed.hart() == hart) {
        let compared = Compared::of(store, fixed)?;
        if let FixedRepair::Copy { from } = fixed_repair(&compared.view(fixed)) {
            let reference = Name::Reference {
                member: from,
                of: fixed,
            };
            copy(store, running, reference, Name::Fixed(fixed))?;
            repaired.copied = repaired.copied.saturating_add(1);
        }
    }
    Ok(())
}

/// The OS member `me`'s piece of its hart's repair for the program: each of its references
/// of the program's things set from the other two members' when they agree and its own
/// differs.
pub(super) fn references<S: ProgramStore>(
    store: &mut S,
    running: &Running,
    me: Third,
) -> Result<usize, S::Stop> {
    let mut set = 0_usize;
    for fixed in Fixed::all() {
        let compared = Compared::of(store, fixed)?;
        if let ReferenceRepair::Copy { from } = reference_repair(me, &compared.view(fixed)) {
            let theirs = Name::Reference {
                member: from,
                of: fixed,
            };
            let mine = Name::Reference {
                member: me,
                of: fixed,
            };
            copy(store, running, theirs, mine)?;
            set = set.saturating_add(1);
        }
    }
    Ok(set)
}
