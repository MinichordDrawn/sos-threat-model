//! An observer's look, as a piece: the first and the second. `protocol.md`, "One period",
//! steps 1 and 4; `spaces.md`, "A piece runs in one domain": a look is one piece, in its
//! observer's domain.
//!
//! A look is made once in a period. It begins by reading the last copy it writes of its own
//! answer for that look, the one for the last hart in the order its answers go out; if the
//! rule of `once` says that copy is of this period, the look was made whole already, and
//! does nothing: no copy, no check, no answer. So a look begun again inside its slice after
//! it ended whole leaves what it wrote, and one begun again after it was cut is made again
//! from its start.
//!
//! The look itself is the rules': `rules::looks` gives the answer from what the piece
//! reads, a `First` or a `Second` for this period. The piece writes. An observer writes
//! what it holds before it writes its answer, so a member's second look first copies side
//! A's slots into its own, and only then is the rule called. The verdict is noted, and
//! then the answer is written four times, once for each hart, in the order H0, H1, H2, H3.

use crate::held::Asked;
use crate::run::Running;
use crate::wanted::Wanted;
use crate::writes::LAST;
use crate::{read, there, writes, Looked, Period, Store};
use sos_parts::fixed::handed;
use sos_parts::map::Name;
use sos_parts::tables::Row;
use sos_rules::once::{self, Once};
use sos_rules::{looks, numbers};
use sos_types::{Instance, Seat, Side, Third};

/// The first look of the observer in `seat`, the piece `running`, in period `now`, unless
/// it was made whole in this period already. Its verdict is noted in `looked` before any
/// answer is written.
pub(crate) fn first<S: Store>(
    store: &mut S,
    running: &Running,
    now: Period,
    seat: Seat,
    looked: &mut Looked,
) -> Result<(), S::Stop> {
    let now = now.tick();
    let last = read::small(
        store,
        Name::First {
            by: seat,
            copy: LAST,
        },
    )?;
    if once::first(now, &there::answer(last)) == Once::Made {
        return Ok(());
    }
    let given = {
        let rounds = read::rounds(store)?;
        let wanted = numbers::held_by_all(&rounds)
            .map_or(Wanted::NONE, |held| Wanted::first_look(seat, held.slot()));
        let parts = read::parts(store, &wanted)?;
        let parts = read::part_views(&parts)?;
        match seat {
            Seat::Coordinator => looks::coordinator_first(now, &rounds, &parts),
            Seat::Member(me) => {
                let asked = Asked::new();
                let held = read::every_fixed(store, &asked)?;
                let fixed = handed(me, held.each_ref().map(|held| held.view()));
                let given = looks::member_first(me, now, &rounds, &parts, &fixed);
                asked.end()?;
                given
            }
        }
    };
    looked.verdict = Some(given.verdict());
    let copy = |hart| Name::First {
        by: seat,
        copy: hart,
    };
    writes::to_each_hart(store, running, copy, &given.encode())
}

/// The second look of the observer in `seat`, the piece `running`, in period `now`, unless
/// it was made whole in this period already. A member first copies side A's slots. Its
/// verdict is noted in `looked` before any answer is written.
pub(crate) fn second<S: Store>(
    store: &mut S,
    running: &Running,
    now: Period,
    seat: Seat,
    looked: &mut Looked,
) -> Result<(), S::Stop> {
    let now = now.tick();
    let last = read::small(
        store,
        Name::Second {
            by: seat,
            copy: LAST,
        },
    )?;
    if once::second(now, &there::answer(last)) == Once::Made {
        return Ok(());
    }
    if let Seat::Member(me) = seat {
        copy_side_a(store, running, me)?;
    }
    let given = {
        let rounds = read::rounds(store)?;
        let wanted = numbers::held_by_all(&rounds)
            .map_or(Wanted::NONE, |held| Wanted::second_look(seat, held.slot()));
        let parts = read::parts(store, &wanted)?;
        let parts = read::part_views(&parts)?;
        match seat {
            Seat::Coordinator => looks::coordinator_second(now, &rounds, &parts),
            Seat::Member(me) => looks::member_second(me, now, &rounds, &parts),
        }
    };
    looked.verdict = Some(given.verdict());
    let copy = |hart| Name::Second {
        by: seat,
        copy: hart,
    };
    writes::to_each_hart(store, running, copy, &given.encode())
}

/// What member `me` holds before its second answer: for each part in table order, side A's
/// slot that the rule `looks::slot_to_copy` names, read once, into its own slot of that
/// number, bytes first, then the label, both as stored. Where the rule names no slot,
/// nothing is copied: the look finds why.
fn copy_side_a<S: Store>(store: &mut S, running: &Running, me: Third) -> Result<(), S::Stop> {
    let Some(slot) = looks::slot_to_copy(&read::rounds(store)?) else {
        return Ok(());
    };
    for row in Row::all() {
        let (a, own) = (Instance::Side(Side::A), Instance::Member(me));
        writes::copy_slot(store, running, (row, slot), a, own)?;
    }
    Ok(())
}
