//! How a user piece ends. `spaces.md`, "How a piece ends": a piece that is done makes the one
//! call it can make to the kernel; anything else, an instruction that is not one among
//! them, is a fault of the machine and ends the piece. "The call, and what the copy
//! trusts": for a step, the call is its saying it is done.
//!
//! [`Ending`] is the two ways a program can end a piece itself. [`Ending::of`] gives it from
//! how `period` says a piece ended: run to its end, which may be a rule's no, is done;
//! stopped, by the store or by a fault of `period`'s, is a fault, so a step that was
//! stopped has not said it is done, and its copy is not begun. The third way, the slice's
//! edge, is the timer's and no program's.

use sos_period::End;

/// How a program ends the piece it was entered for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// Done: the one call.
    Done,
    /// A fault of the machine: one instruction that is not one.
    Fault,
}

impl Ending {
    /// How a piece that ended as `end` is ended.
    pub fn of<Stop>(end: End<Stop>) -> Ending {
        match end {
            End::GoesOn | End::Ends => Ending::Done,
            End::Stopped(_) => Ending::Fault,
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use sos_pages::store::Stop;
    use sos_parts::map::Name;
    use sos_period::Fault;
    use sos_types::{Hart, PartId};

    #[test]
    fn a_piece_run_to_its_end_is_done_whether_or_not_its_entry_goes_on() {
        assert_eq!(Ending::of(End::<Stop>::GoesOn), Ending::Done);
        assert_eq!(Ending::of(End::<Stop>::Ends), Ending::Done);
    }

    #[test]
    fn a_piece_stopped_by_the_store_or_by_period_is_a_fault() {
        let stops = [
            Stop::Outside(Name::Round(Hart::H1)),
            Stop::Refused(Name::Round(Hart::H2)),
            Stop::Period(Fault::Count),
            Stop::Period(Fault::NoView(PartId::of::<0>())),
        ];
        for stop in stops {
            assert_eq!(Ending::of(End::Stopped(stop)), Ending::Fault, "{stop:?}");
        }
    }
}
