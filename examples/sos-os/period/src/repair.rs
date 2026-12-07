//! A hart's repair slice, as two pieces. `protocol.md`, "One period", step 7, "Round
//! numbers that differ", and the column "Put right, in the repair phase" of the table under
//! "Everything that is stored"; `spaces.md`, "A piece runs in one domain".
//!
//! The kernel's piece is steps 1 to 3 and the question whether its observer may be
//! entered, which it asks by `enter`, the one place `period` asks that rule, as the kernel
//! does again before it enters the member. If the observer is a member and may be entered,
//! the entry goes on to the
//! member's own piece, step 4: it reads the round numbers again, and puts right its copies
//! and its references. The coordinator holds nothing and is not entered. Every decision is
//! a rule's, and each step writes only where something differs, so a period with nothing
//! wrong writes nothing. Neither piece takes a period.
//!
//! Which slots and which fixed things a piece puts right is one question, asked of the map
//! alike in steps 2, 3 and 4: may the running piece's writer write the place in the repair
//! phase, `Name::written_by`. It is the question the one write asks of every write.

use crate::enter::may_enter;
use crate::held::Asked;
use crate::run::Running;
use crate::store::{copy, write};
use crate::wanted::Wanted;
use crate::{read, writes, Repaired, Store};
use sos_parts::fixed::{Fixed, Owner};
use sos_parts::map::Name;
use sos_parts::tables::Row;
use sos_rules::numbers::{self, NumberRepair};
use sos_rules::repair as rule;
use sos_rules::repair::{FixedRepair, MayEnter, ReferenceRepair, SlotRepair};
use sos_types::{Hart, Instance, Phase, Round, Seat, Third};

/// The kernel's piece of `hart`'s repair slice, the piece `running`: steps 1 to 3, then
/// whether its observer may be entered, noted in `repaired`. The entry goes on if the
/// observer is a member and may be entered.
pub(crate) fn kernel<S: Store>(
    store: &mut S,
    running: &Running,
    hart: Hart,
    repaired: &mut Repaired,
) -> Result<bool, S::Stop> {
    round_number(store, running, hart)?;
    slots(store, running)?;
    fixed_things(store, running)?;
    let seat = hart.seat();
    let may = matches!(may_enter(store, Owner::Observer(seat))?, MayEnter::Yes);
    repaired.may_enter = Some(may);
    Ok(match seat {
        Seat::Member(_) => may,
        Seat::Coordinator => false,
    })
}

/// Step 4, the piece `running` of member `me`: step 2 for its copies, then each of its
/// references, in id order, set from the other two when the rule says so.
pub(crate) fn member<S: Store>(store: &mut S, running: &Running, me: Third) -> Result<(), S::Stop> {
    slots(store, running)?;
    for thing in Fixed::all() {
        let decision = {
            let asked = Asked::new();
            let decision = rule::reference_repair(me, &read::fixed(store, thing, &asked)?.view());
            asked.end()?;
            decision
        };
        if let ReferenceRepair::Copy { from } = decision {
            let own = Name::Reference {
                member: me,
                of: thing,
            };
            copy_reference(store, running, from, thing, own)?;
        }
    }
    Ok(())
}

/// Step 3: every observer's and step's code and page table that the running piece's writer
/// may write in repair, in id order, copied from the references when the repair rule says
/// so.
fn fixed_things<S: Store>(store: &mut S, running: &Running) -> Result<(), S::Stop> {
    let by = running.piece().writer();
    for thing in Fixed::all() {
        if !Name::Fixed(thing).written_by(Phase::Repair, by) {
            continue;
        }
        let decision = {
            let asked = Asked::new();
            let decision = rule::fixed_repair(&read::fixed(store, thing, &asked)?.view());
            asked.end()?;
            decision
        };
        if let FixedRepair::Copy { from } = decision {
            copy_reference(store, running, from, thing, Name::Fixed(thing))?;
        }
    }
    Ok(())
}

/// Copies member `from`'s reference of `thing` to `to`, as the piece `running` is: one
/// copy of the whole thing, where it lies, by the store. Nothing holds its bytes between,
/// so a real thing on the machine, a run of pages, is copied with nothing on a stack.
fn copy_reference<S: Store>(
    store: &mut S,
    running: &Running,
    from: Third,
    thing: Fixed,
    to: Name,
) -> Result<(), S::Stop> {
    let source = Name::Reference {
        member: from,
        of: thing,
    };
    copy(store, running, source, to)
}

/// Step 2, for every instance the running piece's writer may write: with `r` the number
/// three or more harts now hold, its slot for `r` is copied from the others when the repair
/// rule says so, bytes first, then the label. With no such number, no slot is copied.
fn slots<S: Store>(store: &mut S, running: &Running) -> Result<(), S::Stop> {
    let Some(round) = numbers::held_by_most(&read::rounds(store)?) else {
        return Ok(());
    };
    let by = running.piece().writer();
    for row in Row::all() {
        for instance in Instance::ALL {
            let name = Name::Bytes {
                row,
                instance,
                slot: round.slot(),
            };
            if name.written_by(Phase::Repair, by) {
                slot(store, running, row, instance, round)?;
            }
        }
    }
    Ok(())
}

/// Step 2 for one instance: its slot for `round` of `row`'s part is written from the
/// instance the rule names, if the rule says to, bytes first, then the label. What is
/// written is the copy of that slot the rule was handed, and no second reading of it: the
/// rule decided on those bytes, and another writer's store after them is not copied in. A
/// source not there, which the rule never names, writes nothing.
fn slot<S: Store>(
    store: &mut S,
    running: &Running,
    row: Row,
    instance: Instance,
    round: Round,
) -> Result<(), S::Stop> {
    let part = read::part(store, row, &Wanted::repair(round.slot()))?;
    let decision = rule::slot_repair(&part.view()?, round, instance);
    let SlotRepair::Copy { slot, from } = decision else {
        return Ok(());
    };
    let Some((label, bytes)) = part.slot(from, slot).and_then(read::SlotCopy::there) else {
        return Ok(());
    };
    writes::slot(store, running, (row, instance, slot), bytes, label)
}

/// Step 1: the hart puts its round number right, by the rule of "Round numbers that
/// differ". The rule says to keep the number or which round to take, and the hart writes
/// only a round it is told to take.
fn round_number<S: Store>(store: &mut S, running: &Running, hart: Hart) -> Result<(), S::Stop> {
    match numbers::settle(hart, &read::rounds(store)?) {
        NumberRepair::Keep => Ok(()),
        NumberRepair::Take(round) => write(store, running, Name::Round(hart), &round.encode()),
    }
}
