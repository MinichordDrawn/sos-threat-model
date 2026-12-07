//! The first of the two comparisons before a user piece is entered: the domain's code and
//! its whole page table each equal two or more of its three references, compared where
//! they lie. `harts.md`, "Before any user piece is entered"; `protocol.md`, "One period",
//! step 7, part 4, whose rule this is.
//!
//! The rule is the one a member's step 4 is entered by, `rules::repair::may_enter`, which
//! `period::may_enter` asks of a store, and `period::program::may_enter` of a program's
//! piece, against the OS members' references of it (`programs.md`, "The bare ring": each
//! hart's kernel compares a piece with the references before it enters it): it is written
//! there once and nowhere here. The same
//! function is what `period::begins` asks just before every user piece wherever an entry is
//! run with no user mode, the simulator's run among them, so the kernel and the simulator
//! decide by one function whether a user piece is entered; the order's tests hold the two
//! to the same answer over the pages.
//! [`compared`] asks it anew before every entry of every user piece, of the store over the
//! pages through the kernel's own page table, and makes an [`Agreed`] only where it answers
//! yes. It is asked only of a domain the kernel's own hart enters, a `first_table::Enters`,
//! which the agreement keeps. Nothing else makes an `Agreed`, and the second comparison,
//! the first table's, is handed one and nothing else: so the first table cannot be compared
//! first, nor of a domain another hart enters, and what the way in takes is made only from
//! both, in that order.
//!
//! The registers to enter the domain with are worked out here too, before either
//! comparison, as they were before the one comparison there was: so nothing is worked out
//! between the last comparison and the leaving.

use crate::first_table::Enters;
use crate::mode::User;
use crate::way_in::Registers;
use sos_parts::fixed::Owner;
use sos_period::program::ProgramStore;
use sos_period::MayEnter;

/// A user domain the kernel's own hart enters whose code and page table each equal two or
/// more of its references, as [`compared`] found just now, with the registers to enter it.
/// Made only by `compared`:
///
/// ```compile_fail,E0451
/// use sos_kernel::agreed::Agreed;
/// use sos_kernel::first_table::Enters;
/// use sos_kernel::way_in::Registers;
///
/// fn by_hand(enters: Enters, registers: Registers) -> Agreed {
///     Agreed { enters, registers }
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Agreed {
    enters: Enters,
    registers: Registers,
}

impl Agreed {
    /// The user domain.
    pub const fn user(&self) -> User {
        self.enters.user()
    }

    /// The domain as the kernel's own hart enters it: what the first table must hold.
    pub const fn enters(&self) -> Enters {
        self.enters
    }

    /// The registers to enter it with.
    pub const fn registers(&self) -> Registers {
        self.registers
    }
}

/// What the comparison with the references came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Agreement<Stop> {
    /// The domain's code and page table each equal two or more of the references.
    Agreed(Agreed),
    /// One of them does not: the domain is not entered.
    Refused,
    /// `parts` gives no registers to enter the domain with, which the layout never gives.
    NoWayIn,
    /// The store stopped a comparison: the kernel's own map or table found wrong.
    Stopped(Stop),
}

/// Compares the code and the whole page table of the domain `enters` holds with their
/// references, where they lie in `store`, by the one rule, anew: `period::may_enter` for a
/// user domain of the kernel's scope, and `period::program::may_enter` for a piece of the
/// program's. [`Agreement::Agreed`] only where it answers yes. The registers are worked out
/// first, and none worked out is [`Agreement::NoWayIn`] with nothing compared.
pub fn compared<S: ProgramStore>(store: &S, enters: &Enters) -> Agreement<S::Stop> {
    let user = enters.user();
    let Some(registers) = Registers::of(user) else {
        return Agreement::NoWayIn;
    };
    let may = match user {
        User::Observer(seat) => sos_period::may_enter(store, Owner::Observer(seat)),
        User::Step(doing) => sos_period::may_enter(store, Owner::Doing(doing)),
        User::Program(piece) => sos_period::program::may_enter(store, piece),
    };
    match may {
        Ok(MayEnter::Yes) => Agreement::Agreed(Agreed {
            enters: *enters,
            registers,
        }),
        Ok(MayEnter::No) => Agreement::Refused,
        Err(stop) => Agreement::Stopped(stop),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
