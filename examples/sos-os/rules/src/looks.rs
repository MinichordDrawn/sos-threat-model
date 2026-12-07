//! The first look and the second look, for a member and for the coordinator.
//! `protocol.md`, "One period", parts 1 and 4; `design.md`, "The checks", and `Finding`
//! in "The types".
//!
//! Each look is a total, pure function from what it reads to its answer: a [`First`] or a
//! [`Second`], made in the period it is handed, whose verdict is clear for the round or
//! the first thing it found. It makes its checks in the order the protocol gives and ends
//! at the first thing it finds: the four round numbers, then each part in table order,
//! then, at a member's first look, the fixed things. A look writes nothing. Its caller
//! writes the answer four times, and at a member's second look makes the copy of side A's
//! result before the call. Each look gives its own answer type, so a first look's verdict
//! cannot be written as a second answer.
//!
//! Within a part the order is the page's: the label, then the comparisons, and at a
//! member's first look side A's, then side B's, then the checked member's. The page gives
//! two orders nowhere, and this module fixes them. The coordinator's first look takes side
//! B and then the members in member order. A member's first look takes the fixed things in
//! the order its caller hands them: first each thing against its reference, then each
//! reference against the checked member's.
//!
//! Every check is a comparison of fixed size, but the scope's rule, which only a member's
//! second look reads. Every loop is over an array whose length is in its type.
//!
//! A look over a table of no parts would check the four round numbers and nothing else,
//! and be clear whatever the slots held. So each look refuses, when compiled, to be built
//! for a table of no parts. Each test below that must fail to compile has a twin beside it
//! that must build, the same but for one line, so that it cannot pass by failing for
//! another reason.
//!
//! `coordinator_first` over no parts does not build:
//!
//! ```compile_fail,E0080
//! # use sos_rules::looks::{
//! #     coordinator_first, coordinator_second, member_first, member_second,
//! # };
//! # use sos_rules::view::{PartRow, PartView, SlotView};
//! # use sos_types::{Label, Part, PartId, Round, Third, Tick, HARTS, INSTANCES, SLOTS};
//! # struct One;
//! # impl Part<1> for One {
//! #     const ID: PartId = PartId::of::<0>();
//! #     const START: [u8; 1] = [1];
//! #     fn decode(bytes: &[u8; 1]) -> Option<One> {
//! #         (*bytes == [1]).then_some(One)
//! #     }
//! #     fn encode(&self) -> [u8; 1] {
//! #         [1]
//! #     }
//! #     fn allowed(_: &One, _: &One) -> bool {
//! #         true
//! #     }
//! # }
//! # let label = Label::For { round: Round::ZERO, made: Tick::BOOT }.encode();
//! # let slot = SlotView::new(&label, &[1]);
//! # let slots = [[slot; SLOTS]; INSTANCES];
//! # let part = PartView::new(PartRow::of::<One, 1>(), slots).unwrap();
//! # let (now, rounds, me) = (Tick::new(1), [Round::ZERO; HARTS], Third::Zero);
//! let parts: [PartView<'_>; 0] = [];
//! coordinator_first(now, &rounds, &parts);
//! ```
//!
//! and its twin, over one part, builds and runs:
//!
//! ```
//! # use sos_rules::looks::{
//! #     coordinator_first, coordinator_second, member_first, member_second,
//! # };
//! # use sos_rules::view::{PartRow, PartView, SlotView};
//! # use sos_types::{Label, Part, PartId, Round, Third, Tick, HARTS, INSTANCES, SLOTS};
//! # struct One;
//! # impl Part<1> for One {
//! #     const ID: PartId = PartId::of::<0>();
//! #     const START: [u8; 1] = [1];
//! #     fn decode(bytes: &[u8; 1]) -> Option<One> {
//! #         (*bytes == [1]).then_some(One)
//! #     }
//! #     fn encode(&self) -> [u8; 1] {
//! #         [1]
//! #     }
//! #     fn allowed(_: &One, _: &One) -> bool {
//! #         true
//! #     }
//! # }
//! # let label = Label::For { round: Round::ZERO, made: Tick::BOOT }.encode();
//! # let slot = SlotView::new(&label, &[1]);
//! # let slots = [[slot; SLOTS]; INSTANCES];
//! # let part = PartView::new(PartRow::of::<One, 1>(), slots).unwrap();
//! # let (now, rounds, me) = (Tick::new(1), [Round::ZERO; HARTS], Third::Zero);
//! let parts: [PartView<'_>; 1] = [part];
//! coordinator_first(now, &rounds, &parts);
//! ```
//!
//! `member_first` over no parts does not build:
//!
//! ```compile_fail,E0080
//! # use sos_rules::looks::{
//! #     coordinator_first, coordinator_second, member_first, member_second,
//! # };
//! # use sos_rules::view::{PartRow, PartView, SlotView};
//! # use sos_types::{Label, Part, PartId, Round, Third, Tick, HARTS, INSTANCES, SLOTS};
//! # struct One;
//! # impl Part<1> for One {
//! #     const ID: PartId = PartId::of::<0>();
//! #     const START: [u8; 1] = [1];
//! #     fn decode(bytes: &[u8; 1]) -> Option<One> {
//! #         (*bytes == [1]).then_some(One)
//! #     }
//! #     fn encode(&self) -> [u8; 1] {
//! #         [1]
//! #     }
//! #     fn allowed(_: &One, _: &One) -> bool {
//! #         true
//! #     }
//! # }
//! # let label = Label::For { round: Round::ZERO, made: Tick::BOOT }.encode();
//! # let slot = SlotView::new(&label, &[1]);
//! # let slots = [[slot; SLOTS]; INSTANCES];
//! # let part = PartView::new(PartRow::of::<One, 1>(), slots).unwrap();
//! # let (now, rounds, me) = (Tick::new(1), [Round::ZERO; HARTS], Third::Zero);
//! let parts: [PartView<'_>; 0] = [];
//! member_first(me, now, &rounds, &parts, &[]);
//! ```
//!
//! and its twin, over one part, builds and runs:
//!
//! ```
//! # use sos_rules::looks::{
//! #     coordinator_first, coordinator_second, member_first, member_second,
//! # };
//! # use sos_rules::view::{PartRow, PartView, SlotView};
//! # use sos_types::{Label, Part, PartId, Round, Third, Tick, HARTS, INSTANCES, SLOTS};
//! # struct One;
//! # impl Part<1> for One {
//! #     const ID: PartId = PartId::of::<0>();
//! #     const START: [u8; 1] = [1];
//! #     fn decode(bytes: &[u8; 1]) -> Option<One> {
//! #         (*bytes == [1]).then_some(One)
//! #     }
//! #     fn encode(&self) -> [u8; 1] {
//! #         [1]
//! #     }
//! #     fn allowed(_: &One, _: &One) -> bool {
//! #         true
//! #     }
//! # }
//! # let label = Label::For { round: Round::ZERO, made: Tick::BOOT }.encode();
//! # let slot = SlotView::new(&label, &[1]);
//! # let slots = [[slot; SLOTS]; INSTANCES];
//! # let part = PartView::new(PartRow::of::<One, 1>(), slots).unwrap();
//! # let (now, rounds, me) = (Tick::new(1), [Round::ZERO; HARTS], Third::Zero);
//! let parts: [PartView<'_>; 1] = [part];
//! member_first(me, now, &rounds, &parts, &[]);
//! ```
//!
//! `coordinator_second` over no parts does not build:
//!
//! ```compile_fail,E0080
//! # use sos_rules::looks::{
//! #     coordinator_first, coordinator_second, member_first, member_second,
//! # };
//! # use sos_rules::view::{PartRow, PartView, SlotView};
//! # use sos_types::{Label, Part, PartId, Round, Third, Tick, HARTS, INSTANCES, SLOTS};
//! # struct One;
//! # impl Part<1> for One {
//! #     const ID: PartId = PartId::of::<0>();
//! #     const START: [u8; 1] = [1];
//! #     fn decode(bytes: &[u8; 1]) -> Option<One> {
//! #         (*bytes == [1]).then_some(One)
//! #     }
//! #     fn encode(&self) -> [u8; 1] {
//! #         [1]
//! #     }
//! #     fn allowed(_: &One, _: &One) -> bool {
//! #         true
//! #     }
//! # }
//! # let label = Label::For { round: Round::ZERO, made: Tick::BOOT }.encode();
//! # let slot = SlotView::new(&label, &[1]);
//! # let slots = [[slot; SLOTS]; INSTANCES];
//! # let part = PartView::new(PartRow::of::<One, 1>(), slots).unwrap();
//! # let (now, rounds, me) = (Tick::new(1), [Round::ZERO; HARTS], Third::Zero);
//! let parts: [PartView<'_>; 0] = [];
//! coordinator_second(now, &rounds, &parts);
//! ```
//!
//! and its twin, over one part, builds and runs:
//!
//! ```
//! # use sos_rules::looks::{
//! #     coordinator_first, coordinator_second, member_first, member_second,
//! # };
//! # use sos_rules::view::{PartRow, PartView, SlotView};
//! # use sos_types::{Label, Part, PartId, Round, Third, Tick, HARTS, INSTANCES, SLOTS};
//! # struct One;
//! # impl Part<1> for One {
//! #     const ID: PartId = PartId::of::<0>();
//! #     const START: [u8; 1] = [1];
//! #     fn decode(bytes: &[u8; 1]) -> Option<One> {
//! #         (*bytes == [1]).then_some(One)
//! #     }
//! #     fn encode(&self) -> [u8; 1] {
//! #         [1]
//! #     }
//! #     fn allowed(_: &One, _: &One) -> bool {
//! #         true
//! #     }
//! # }
//! # let label = Label::For { round: Round::ZERO, made: Tick::BOOT }.encode();
//! # let slot = SlotView::new(&label, &[1]);
//! # let slots = [[slot; SLOTS]; INSTANCES];
//! # let part = PartView::new(PartRow::of::<One, 1>(), slots).unwrap();
//! # let (now, rounds, me) = (Tick::new(1), [Round::ZERO; HARTS], Third::Zero);
//! let parts: [PartView<'_>; 1] = [part];
//! coordinator_second(now, &rounds, &parts);
//! ```
//!
//! `member_second` over no parts does not build:
//!
//! ```compile_fail,E0080
//! # use sos_rules::looks::{
//! #     coordinator_first, coordinator_second, member_first, member_second,
//! # };
//! # use sos_rules::view::{PartRow, PartView, SlotView};
//! # use sos_types::{Label, Part, PartId, Round, Third, Tick, HARTS, INSTANCES, SLOTS};
//! # struct One;
//! # impl Part<1> for One {
//! #     const ID: PartId = PartId::of::<0>();
//! #     const START: [u8; 1] = [1];
//! #     fn decode(bytes: &[u8; 1]) -> Option<One> {
//! #         (*bytes == [1]).then_some(One)
//! #     }
//! #     fn encode(&self) -> [u8; 1] {
//! #         [1]
//! #     }
//! #     fn allowed(_: &One, _: &One) -> bool {
//! #         true
//! #     }
//! # }
//! # let label = Label::For { round: Round::ZERO, made: Tick::BOOT }.encode();
//! # let slot = SlotView::new(&label, &[1]);
//! # let slots = [[slot; SLOTS]; INSTANCES];
//! # let part = PartView::new(PartRow::of::<One, 1>(), slots).unwrap();
//! # let (now, rounds, me) = (Tick::new(1), [Round::ZERO; HARTS], Third::Zero);
//! let parts: [PartView<'_>; 0] = [];
//! member_second(me, now, &rounds, &parts);
//! ```
//!
//! and its twin, over one part, builds and runs:
//!
//! ```
//! # use sos_rules::looks::{
//! #     coordinator_first, coordinator_second, member_first, member_second,
//! # };
//! # use sos_rules::view::{PartRow, PartView, SlotView};
//! # use sos_types::{Label, Part, PartId, Round, Third, Tick, HARTS, INSTANCES, SLOTS};
//! # struct One;
//! # impl Part<1> for One {
//! #     const ID: PartId = PartId::of::<0>();
//! #     const START: [u8; 1] = [1];
//! #     fn decode(bytes: &[u8; 1]) -> Option<One> {
//! #         (*bytes == [1]).then_some(One)
//! #     }
//! #     fn encode(&self) -> [u8; 1] {
//! #         [1]
//! #     }
//! #     fn allowed(_: &One, _: &One) -> bool {
//! #         true
//! #     }
//! # }
//! # let label = Label::For { round: Round::ZERO, made: Tick::BOOT }.encode();
//! # let slot = SlotView::new(&label, &[1]);
//! # let slots = [[slot; SLOTS]; INSTANCES];
//! # let part = PartView::new(PartRow::of::<One, 1>(), slots).unwrap();
//! # let (now, rounds, me) = (Tick::new(1), [Round::ZERO; HARTS], Third::Zero);
//! let parts: [PartView<'_>; 1] = [part];
//! member_second(me, now, &rounds, &parts);
//! ```

use crate::numbers;
use crate::view::{FixedView, PartView, SlotView};
use sos_types::{
    Finding, First, Instance, Round, Second, Side, SlotId, Third, Tick, Verdict, HARTS,
};

/// Side A's instance. The coordinator holds every other instance to it.
const SIDE_A: Instance = Instance::Side(Side::A);

/// Side B's instance.
const SIDE_B: Instance = Instance::Side(Side::B);

/// A piece of code or a page table as a member's first look is handed it, marked as the
/// looker's own or not. The marks are made in one place, from the scope's own list of
/// fixed things: `handed` in the `fixed` module of `parts`.
///
/// The mark is on each thing, so the look never searches a second list for which things
/// are its own: that removes a list that could name a thing the first does not hold.
#[derive(Clone, Copy, Debug)]
pub enum Fixed<'a> {
    /// The looker's own code or its own page table. The thing is not compared with the
    /// looker's reference, since the look runs on it. The looker's reference of it is
    /// compared with the checked member's, like the rest.
    Own(FixedView<'a>),
    /// Any other piece of code or page table: of another observer, of a step on either
    /// side, or of a hart's kernel.
    Other(FixedView<'a>),
}

/// The first look of member `me`, in period `now`, and its answer.
///
/// The caller hands it this period; the four round numbers, one for each hart in hart
/// order; every part of the part table, in table order, each with both slots of all five
/// instances; and every piece of code and every page table with each member's reference
/// of it, `me`'s own code and own page table marked [`Fixed::Own`] and the rest
/// [`Fixed::Other`], in an order the caller fixes.
///
/// If the round numbers are not all equal it finds `RoundsDiffer`. Otherwise, with that
/// round `r`, for each part: its own slot for `r` must be labelled for the round
/// (`WrongLabel`), and side A's, side B's and that of the member it checks must each
/// equal it, label and bytes (`PartDiffers`, naming the one that does not). Then each
/// thing marked `Other` must equal `me`'s reference (`FixedDiffers`). Then each of `me`'s
/// references, its own among them, must equal that of the member it checks
/// (`ReferenceDiffers`). Both passes over the fixed things go in the order the caller
/// hands them. The other slot is never read, and the period a label names is held only by
/// holding the labels equal.
pub fn member_first<const P: usize, const F: usize>(
    me: Third,
    now: Tick,
    rounds: &[Round; HARTS],
    parts: &[PartView<'_>; P],
    fixed: &[Fixed<'_>; F],
) -> First {
    const { assert!(P > 0, "a look over a table of no parts") };
    let held = numbers::held_by_all(rounds).ok_or(Finding::RoundsDiffer);
    let look = held.and_then(|r| {
        parts
            .iter()
            .try_for_each(|part| member_first_part(me, r, part))?;
        fixed.iter().try_for_each(|thing| as_built(me, thing))?;
        fixed
            .iter()
            .try_for_each(|thing| same_reference(me, thing))?;
        Ok(r)
    });
    First::new(now, verdict(look))
}

/// A member's first look at one part: its own slot for `r` is labelled for the round,
/// and side A's, side B's and that of the member it checks each equal it, label and bytes.
fn member_first_part(me: Third, r: Round, part: &PartView<'_>) -> Result<(), Finding> {
    let id = part.row().part();
    let mine = Instance::Member(me);
    let own = part.slot(mine, r.slot());
    require(own.names_round(r), Finding::WrongLabel(id, mine))?;
    [SIDE_A, SIDE_B, Instance::Member(me.checks())]
        .into_iter()
        .try_for_each(|held| {
            let slot = part.slot(held, r.slot());
            require(slot.same(&own), Finding::PartDiffers(id, held))
        })
}

/// A fixed thing that is not the looker's own equals the looker's reference of it.
fn as_built(me: Third, thing: &Fixed<'_>) -> Result<(), Finding> {
    match thing {
        Fixed::Own(_) => Ok(()),
        Fixed::Other(view) => require(view.equals_reference(me), Finding::FixedDiffers(view.id())),
    }
}

/// The looker's reference of a fixed thing, its own among them, equals that of the
/// member it checks.
fn same_reference(me: Third, thing: &Fixed<'_>) -> Result<(), Finding> {
    let (Fixed::Own(view) | Fixed::Other(view)) = thing;
    require(
        view.references_equal(me, me.checks()),
        Finding::ReferenceDiffers(view.id()),
    )
}

/// The first look of the coordinator, in period `now`, and its answer.
///
/// The caller hands it this period, the four round numbers, one for each hart in hart
/// order, and every part of the part table, in table order, each with both slots of all
/// five instances. It is handed no code, page table or reference: the coordinator holds
/// none and compares none.
///
/// If the round numbers are not all equal it finds `RoundsDiffer`. Otherwise, with that
/// round `r`, for each part: side A's slot for `r` must be labelled for the round
/// (`WrongLabel`), and side B's and then each member's, in member order, must equal it,
/// label and bytes (`PartDiffers`, naming the one that does not). The other slot is never
/// read.
pub fn coordinator_first<const P: usize>(
    now: Tick,
    rounds: &[Round; HARTS],
    parts: &[PartView<'_>; P],
) -> First {
    const { assert!(P > 0, "a look over a table of no parts") };
    let held = numbers::held_by_all(rounds).ok_or(Finding::RoundsDiffer);
    let look = held.and_then(|r| {
        parts
            .iter()
            .try_for_each(|part| coordinator_first_part(r, part))?;
        Ok(r)
    });
    First::new(now, verdict(look))
}

/// The coordinator's first look at one part: side A's slot for `r` is labelled for the
/// round, and side B's and each member's equal it, label and bytes.
fn coordinator_first_part(r: Round, part: &PartView<'_>) -> Result<(), Finding> {
    let id = part.row().part();
    let a = part.slot(SIDE_A, r.slot());
    require(a.names_round(r), Finding::WrongLabel(id, SIDE_A))?;
    Instance::ALL
        .into_iter()
        .filter(|held| *held != SIDE_A)
        .try_for_each(|held| {
            let slot = part.slot(held, r.slot());
            require(slot.same(&a), Finding::PartDiffers(id, held))
        })
}

/// The slot of side A that a member copies into its own, bytes then label, for each part
/// before its second look: the other slot of the round all four harts hold, where round
/// `r + 1` is made. `None` when the four numbers are not all equal, or the round they hold
/// has no next, and then the member copies nothing: its look finds the numbers, or side
/// A's result missing, either way.
pub fn slot_to_copy(rounds: &[Round; HARTS]) -> Option<SlotId> {
    numbers::held_by_all(rounds)?.next().map(Round::slot)
}

/// The second look of member `me`, in period `now`, and its answer.
///
/// The caller hands it this period, the four round numbers read again, one for each hart
/// in hart order, and every part of the part table, in table order, each with both slots
/// of all five instances. Before the call, for every part, the caller has made its copy:
/// one read of side A's slot that [`slot_to_copy`] names, written into `me`'s own slot of
/// that number, bytes first and then the label, or no copy where it names none. The look
/// is told nothing of that copy but what it then reads there, and it reads side A's
/// instance nowhere.
///
/// If the round numbers are not all equal it finds `RoundsDiffer`. Otherwise, with that
/// round `r` and `n` the other slot, for each part: its own slot `n`, which stands for
/// side A's, must be labelled for round `r + 1` and this period (`ResultMissing` for side
/// A); side B's slot `n` must be so labelled (`ResultMissing` for side B) and equal it,
/// label and bytes (`ResultsDiffer`); its bytes must be a value (`NotAValue`); its own
/// slot for `r` must be labelled for the round (`WrongLabel`) and be a value
/// (`PartDiffers`, naming its own instance); and the new value must be allowed to follow
/// that one (`NotAllowed`). If `r` has no next round, no slot is labelled for one, and
/// side A's result is missing.
pub fn member_second<const P: usize>(
    me: Third,
    now: Tick,
    rounds: &[Round; HARTS],
    parts: &[PartView<'_>; P],
) -> Second {
    const { assert!(P > 0, "a look over a table of no parts") };
    let held = numbers::held_by_all(rounds).ok_or(Finding::RoundsDiffer);
    let look = held.and_then(|r| {
        let next = r.next();
        parts
            .iter()
            .try_for_each(|part| member_second_part(me, now, r, next, part))?;
        Ok(r)
    });
    Second::new(now, verdict(look))
}

/// A member's second look at one part, with `next` the round after `r`. Its own other
/// slot holds the copy of side A's that its caller made, and stands for side A's.
fn member_second_part(
    me: Third,
    now: Tick,
    r: Round,
    next: Option<Round>,
    part: &PartView<'_>,
) -> Result<(), Finding> {
    let step = part.row().step();
    let copy = part.slot(Instance::Member(me), r.slot().other());
    require(
        made_now(copy, next, now),
        Finding::ResultMissing(step, Side::A),
    )?;
    let b = part.slot(SIDE_B, r.slot().other());
    require(
        made_now(b, next, now),
        Finding::ResultMissing(step, Side::B),
    )?;
    require(b.same(&copy), Finding::ResultsDiffer(step))?;
    let row = part.row();
    require(row.is_value(copy.bytes()), Finding::NotAValue(step))?;
    let mine = Instance::Member(me);
    let before = part.slot(mine, r.slot());
    require(before.names_round(r), Finding::WrongLabel(row.part(), mine))?;
    require(
        row.is_value(before.bytes()),
        Finding::PartDiffers(row.part(), mine),
    )?;
    require(
        row.allowed(before.bytes(), copy.bytes()),
        Finding::NotAllowed(step),
    )
}

/// The second look of the coordinator, in period `now`, and its answer.
///
/// The caller hands it this period, the four round numbers read again, one for each hart
/// in hart order, and every part of the part table, in table order, each with both slots
/// of all five instances.
///
/// If the round numbers are not all equal it finds `RoundsDiffer`. Otherwise, with that
/// round `r` and `n` the other slot, for each part: side A's slot `n` must be labelled for
/// round `r + 1` and this period (`ResultMissing` for side A), and side B's must be so
/// labelled (`ResultMissing` for side B) and equal it, label and bytes (`ResultsDiffer`).
/// It knows no rules, so it never decodes. If `r` has no next round, no slot is labelled
/// for one, and side A's result is missing.
pub fn coordinator_second<const P: usize>(
    now: Tick,
    rounds: &[Round; HARTS],
    parts: &[PartView<'_>; P],
) -> Second {
    const { assert!(P > 0, "a look over a table of no parts") };
    let held = numbers::held_by_all(rounds).ok_or(Finding::RoundsDiffer);
    let look = held.and_then(|r| {
        let next = r.next();
        parts
            .iter()
            .try_for_each(|part| coordinator_second_part(now, r, next, part))?;
        Ok(r)
    });
    Second::new(now, verdict(look))
}

/// The coordinator's second look at one part, with `next` the round after `r`: side A's
/// other slot is labelled for `next` and this period, and side B's equals it.
fn coordinator_second_part(
    now: Tick,
    r: Round,
    next: Option<Round>,
    part: &PartView<'_>,
) -> Result<(), Finding> {
    let step = part.row().step();
    let a = part.slot(SIDE_A, r.slot().other());
    require(
        made_now(a, next, now),
        Finding::ResultMissing(step, Side::A),
    )?;
    let b = part.slot(SIDE_B, r.slot().other());
    require(
        made_now(b, next, now),
        Finding::ResultMissing(step, Side::B),
    )?;
    require(b.same(&a), Finding::ResultsDiffer(step))
}

/// Whether `slot` is labelled for round `next` and period `now`. With no next round, no
/// slot is.
fn made_now(slot: SlotView<'_>, next: Option<Round>, now: Tick) -> bool {
    next.is_some_and(|next| slot.names_round_and_period(next, now))
}

/// Nothing found if `holds`, and otherwise `finding`.
fn require(holds: bool, finding: Finding) -> Result<(), Finding> {
    if holds {
        Ok(())
    } else {
        Err(finding)
    }
}

/// What a look comes to: clear for the round it took, or the first thing it found.
fn verdict(look: Result<Round, Finding>) -> Verdict {
    match look {
        Ok(round) => Verdict::Clear { round },
        Err(finding) => Verdict::Found(finding),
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
    use crate::view::{Bytes, PartRow};
    use sos_types::{
        Finding, First, FixedId, Instance, Label, Part, PartId, Seat, Second, Side, SlotId, StepId,
        INSTANCES, LABEL_LEN, MEMBERS, OBSERVERS, SLOTS,
    };

    /// The size of the first test part.
    const SMALL: usize = 2;

    /// The size of the second test part, which is larger.
    const LARGE: usize = 4;

    /// A part for these tests: a number and its check byte, the number's complement.
    /// Bytes whose check byte is wrong are not a value, the pattern among them. The rule:
    /// each value is one more than the value before.
    #[derive(Debug, PartialEq)]
    struct Small(u8);

    impl Part<SMALL> for Small {
        const ID: PartId = PartId::of::<0>();
        const START: [u8; SMALL] = [0, 0xFF];

        fn decode(bytes: &[u8; SMALL]) -> Option<Small> {
            let [number, check] = *bytes;
            (check == !number).then_some(Small(number))
        }

        fn encode(&self) -> [u8; SMALL] {
            [self.0, !self.0]
        }

        fn allowed(before: &Small, after: &Small) -> bool {
            before.0.checked_add(1) == Some(after.0)
        }
    }

    /// A second part, of another size: the number and its check byte, twice. The same
    /// rule.
    #[derive(Debug, PartialEq)]
    struct Large(u8);

    impl Part<LARGE> for Large {
        const ID: PartId = PartId::of::<1>();
        const START: [u8; LARGE] = [0, 0xFF, 0, 0xFF];

        fn decode(bytes: &[u8; LARGE]) -> Option<Large> {
            let [number, check, again, check_again] = *bytes;
            (check == !number && again == number && check_again == check).then_some(Large(number))
        }

        fn encode(&self) -> [u8; LARGE] {
            [self.0, !self.0, self.0, !self.0]
        }

        fn allowed(before: &Large, after: &Large) -> bool {
            before.0.checked_add(1) == Some(after.0)
        }
    }

    /// How many parts the test table holds.
    const PARTS: usize = 2;

    /// The test part table: two parts, of two sizes.
    static TABLE: [PartRow; PARTS] = [PartRow::of::<Small, SMALL>(), PartRow::of::<Large, LARGE>()];

    /// The room each slot's bytes are kept in: the larger part's size.
    const WIDE: usize = if SMALL > LARGE { SMALL } else { LARGE };

    /// How many fixed things each owner has: its code and its page table.
    const CODE_AND_PAGE_TABLE: usize = 2;

    /// How many fixed things the tests hand a member: each observer's code and page table,
    /// and one step's code and page table.
    const FIXED: usize = CODE_AND_PAGE_TABLE * (OBSERVERS + 1);

    /// How many numbers the clean states go round. Small enough that a number, the next
    /// one and the others the tests make from it all fit in a byte.
    const NUMBERS: u64 = 100;

    /// The length of each fixed thing's bytes in the tests.
    const FIXED_LEN: usize = 3;

    /// The bytes of value `number` of part `part`, in room of the widest part's size.
    fn value(part: usize, number: u8) -> [u8; WIDE] {
        let mut bytes = [0; WIDE];
        match part {
            0 => bytes[..SMALL].copy_from_slice(&Small(number).encode()),
            _ => bytes.copy_from_slice(&Large(number).encode()),
        }
        bytes
    }

    /// The label for `round`, made in period `made`, as stored.
    fn label(round: u64, made: u64) -> [u8; LABEL_LEN] {
        Label::For {
            round: Round::new(round),
            made: Tick::new(made),
        }
        .encode()
    }

    /// Whether fixed thing `k` is member `me`'s own: the code and page table of the
    /// observer in seat `s` are the things `CODE_AND_PAGE_TABLE * s` onwards.
    fn own(me: Third, k: usize) -> bool {
        k / CODE_AND_PAGE_TABLE == Seat::Member(me).index()
    }

    /// The number the clean state at round `r` holds for it.
    fn number_at(r: u64) -> u8 {
        u8::try_from(r % NUMBERS).unwrap()
    }

    /// One thing broken in one slot.
    #[derive(Clone, Copy, Debug)]
    enum Break {
        /// Its label's bytes set to these.
        Label([u8; LABEL_LEN]),
        /// One bit of its byte at this place turned over.
        Byte(usize),
    }

    impl Break {
        /// Whether this leaves the label naming another round than it did, or none.
        fn unnames_the_round(&self, state: &State) -> bool {
            match self {
                Break::Label(bytes) => !SlotView::new(bytes, &[]).names_round(state.round()),
                Break::Byte(_) => false,
            }
        }
    }

    /// Everything the looks read, kept as the tests' memory.
    #[derive(Clone, Copy, Debug)]
    struct State {
        now: Tick,
        rounds: [Round; HARTS],
        labels: [[[[u8; LABEL_LEN]; SLOTS]; INSTANCES]; PARTS],
        bytes: [[[[u8; WIDE]; SLOTS]; INSTANCES]; PARTS],
        things: [[u8; FIXED_LEN]; FIXED],
        references: [[[u8; FIXED_LEN]; MEMBERS]; FIXED],
    }

    impl State {
        /// A clean state at round `r` in period `now`, with `now` above 0: every slot for
        /// `r` alike, labelled for `r` and made the period before, and every other slot
        /// alike, holding the next value labelled for `r + 1` and `now`, or `Empty` and
        /// zero if `r` has no next. Every fixed thing equals every reference of it.
        fn clean(r: u64, now: u64) -> State {
            let round = Round::new(r);
            let number = number_at(r);
            let mut labels = [[[[0; LABEL_LEN]; SLOTS]; INSTANCES]; PARTS];
            let mut bytes = [[[[0; WIDE]; SLOTS]; INSTANCES]; PARTS];
            for part in 0..PARTS {
                for instance in 0..INSTANCES {
                    labels[part][instance][round.slot().index()] = label(r, now - 1);
                    bytes[part][instance][round.slot().index()] = value(part, number);
                    if round.next().is_some() {
                        labels[part][instance][round.slot().other().index()] = label(r + 1, now);
                        bytes[part][instance][round.slot().other().index()] =
                            value(part, number + 1);
                    }
                }
            }
            let things: [[u8; FIXED_LEN]; FIXED] =
                core::array::from_fn(|k| [u8::try_from(k).unwrap() + 1; FIXED_LEN]);
            State {
                now: Tick::new(now),
                rounds: [round; HARTS],
                labels,
                bytes,
                things,
                references: things.map(|thing| [thing; MEMBERS]),
            }
        }

        /// The views of the parts, in table order.
        fn parts(&self) -> [PartView<'_>; PARTS] {
            core::array::from_fn(|p| {
                let row = TABLE[p];
                let slots = core::array::from_fn(|i| {
                    core::array::from_fn(|s| {
                        SlotView::new(&self.labels[p][i][s], &self.bytes[p][i][s][..row.size()])
                    })
                });
                PartView::new(row, slots).unwrap()
            })
        }

        /// The fixed things' bytes, each answering whether two of its copies are equal.
        fn held(&self) -> [Bytes<'_>; FIXED] {
            core::array::from_fn(|k| {
                let [zero, one, two] = &self.references[k];
                Bytes::new(&self.things[k], [zero, one, two])
            })
        }

        /// The fixed things as member `me` is handed them, each answered by `held`.
        fn fixed<'a>(held: &'a [Bytes<'a>; FIXED], me: Third) -> [Fixed<'a>; FIXED] {
            core::array::from_fn(|k| {
                let view = FixedView::new(FixedId::new(k).unwrap(), &held[k]);
                if own(me, k) {
                    Fixed::Own(view)
                } else {
                    Fixed::Other(view)
                }
            })
        }

        /// The round the state is clean for, as the first hart holds it.
        fn round(&self) -> Round {
            self.rounds[0]
        }

        /// The other slot: where round `r + 1` is made.
        fn other_slot(&self) -> SlotId {
            self.round().slot().other()
        }

        /// Sets the label of `instance`'s `slot` of part `part` to `bytes`.
        fn set_label(
            &mut self,
            part: usize,
            instance: Instance,
            slot: SlotId,
            bytes: [u8; LABEL_LEN],
        ) {
            self.labels[part][instance.index()][slot.index()] = bytes;
        }

        /// Labels that do not name the round: `Empty`, and two other rounds, each made in
        /// the period the clean label names.
        fn not_for_the_round(&self) -> [[u8; LABEL_LEN]; 3] {
            let r = self.round().get();
            let made = self.now.get() - 1;
            [
                Label::Empty.encode(),
                label(r + 2, made),
                label(r + 1, made),
            ]
        }

        /// Every way the tests break one slot for the round of part `part`: its label
        /// `Empty`, for two other rounds, and for the round in another period, then a
        /// change of its first byte and of its last.
        fn breaks(&self, part: usize) -> [Break; 6] {
            let [empty, two_on, one_on] = self.not_for_the_round();
            let other_period = label(self.round().get(), self.now.get());
            [
                Break::Label(empty),
                Break::Label(two_on),
                Break::Label(one_on),
                Break::Label(other_period),
                Break::Byte(0),
                Break::Byte(row(part).size() - 1),
            ]
        }

        /// This state with `instance`'s `slot` of part `part` broken by `broken`.
        fn with(&self, part: usize, instance: Instance, slot: SlotId, broken: Break) -> State {
            let mut state = *self;
            match broken {
                Break::Label(bytes) => state.set_label(part, instance, slot, bytes),
                Break::Byte(at) => state.bytes[part][instance.index()][slot.index()][at] ^= 0x10,
            }
            state
        }

        /// Labels of a result that do not name round `r + 1` and this period: `Empty`,
        /// that round in the periods either side, and two other rounds in this period.
        fn results_not_labelled(&self) -> [[u8; LABEL_LEN]; 5] {
            let (r, now) = (self.round().get(), self.now.get());
            [
                Label::Empty.encode(),
                label(r + 1, now - 1),
                label(r + 1, now + 1),
                label(r, now),
                label(r + 2, now),
            ]
        }

        /// This state with `side`'s other slot of part `part` labelled `label`, and holding
        /// zero bytes if that label is `Empty`, as a slot never written does.
        fn with_result_label(&self, part: usize, side: Side, label: [u8; LABEL_LEN]) -> State {
            let mut state = *self;
            let (instance, slot) = (Instance::Side(side), self.other_slot());
            state.set_label(part, instance, slot, label);
            if label == Label::Empty.encode() {
                state.bytes[part][instance.index()][slot.index()] = [0; WIDE];
            }
            state
        }

        /// This state with one bit of byte `at` of `side`'s other slot of part `part`
        /// turned over.
        fn with_result_byte(&self, part: usize, side: Side, at: usize) -> State {
            let mut state = *self;
            let (instance, slot) = (Instance::Side(side), self.other_slot());
            state.bytes[part][instance.index()][slot.index()][at] ^= 0x10;
            state
        }

        /// This state with both sides' other slot of part `part` holding `bytes`, alike,
        /// under the labels they had.
        fn with_results(&self, part: usize, bytes: [u8; WIDE]) -> State {
            let mut state = *self;
            for side in Side::ALL {
                let instance = Instance::Side(side).index();
                state.bytes[part][instance][self.other_slot().index()] = bytes;
            }
            state
        }

        /// The first look of the observer in `seat`.
        fn first(&self, seat: Seat) -> Verdict {
            self.first_answer(seat).verdict()
        }

        /// The first answer of the observer in `seat`.
        fn first_answer(&self, seat: Seat) -> First {
            let (now, rounds, parts) = (self.now, &self.rounds, &self.parts());
            match seat {
                Seat::Coordinator => coordinator_first(now, rounds, parts),
                Seat::Member(me) => {
                    let held = self.held();
                    member_first(me, now, rounds, parts, &State::fixed(&held, me))
                }
            }
        }

        /// The second look of the observer in `seat`. For a member, first does what its
        /// caller does: copies side A's other slot into the member's own, for each part.
        fn second(&self, seat: Seat) -> Verdict {
            self.second_answer(seat).verdict()
        }

        /// The second answer of the observer in `seat`, a member's after its copy.
        fn second_answer(&self, seat: Seat) -> Second {
            match seat {
                Seat::Coordinator => coordinator_second(self.now, &self.rounds, &self.parts()),
                Seat::Member(me) => {
                    let copied = self.copied(me);
                    member_second(me, copied.now, &copied.rounds, &copied.parts())
                }
            }
        }

        /// This state after member `me`'s caller has made its copy: side A's other slot,
        /// bytes then label, into `me`'s own other slot, for every part.
        fn copied(&self, me: Third) -> State {
            let mut copied = *self;
            let Some(n) = slot_to_copy(&self.rounds) else {
                return copied;
            };
            let (n, a, mine) = (n.index(), SIDE_A.index(), Instance::Member(me).index());
            for part in 0..PARTS {
                copied.bytes[part][mine][n] = self.bytes[part][a][n];
                copied.labels[part][mine][n] = self.labels[part][a][n];
            }
            copied
        }

        /// Member `me`'s second look at this state as it stands, with no copy made.
        fn member_second_as_is(&self, me: Third) -> Verdict {
            member_second(me, self.now, &self.rounds, &self.parts()).verdict()
        }
    }

    /// The rounds the clean tests are made at: round 0, an even round and an odd one.
    const ROUNDS: [u64; 3] = [0, 6, 7];

    /// The clean states of the tests: one at each of `ROUNDS`.
    fn cleans() -> [State; 3] {
        ROUNDS.map(|r| State::clean(r, r + 1))
    }

    /// Clear for the round of `state`.
    fn clear(state: &State) -> Verdict {
        Verdict::Clear {
            round: state.round(),
        }
    }

    #[test]
    fn every_look_gives_its_own_answer_made_in_this_period() {
        for clean in cleans() {
            let mut differ = clean;
            differ.rounds[0] = Round::new(clean.round().get() + 1);
            for state in [clean, differ] {
                for seat in Seat::ALL {
                    let first = state.first_answer(seat);
                    assert_eq!(first.tick(), state.now, "first {seat:?}");
                    let second = state.second_answer(seat);
                    assert_eq!(second.tick(), state.now, "second {seat:?}");
                }
            }
        }
    }

    #[test]
    fn the_slot_a_member_copies_is_the_other_slot_of_the_round_all_four_hold() {
        for r in [0, 1, 6, 7, u64::MAX - 1] {
            let round = Round::new(r);
            let other = Some(round.slot().other());
            assert_eq!(slot_to_copy(&[round; HARTS]), other, "{r}");
            assert_eq!(other, round.next().map(Round::slot), "{r}");
        }
    }

    #[test]
    fn a_member_copies_no_slot_when_the_round_numbers_differ_or_the_round_has_no_next() {
        assert_eq!(slot_to_copy(&[Round::new(u64::MAX); HARTS]), None);
        for r in [0, 1, 6, 7, u64::MAX] {
            for hart in 0..HARTS {
                for other in [1, 2, u64::MAX] {
                    let mut rounds = [Round::new(r); HARTS];
                    rounds[hart] = Round::new(r ^ other);
                    assert_eq!(slot_to_copy(&rounds), None, "{r} {hart} {other}");
                }
            }
        }
    }

    #[test]
    fn a_clean_state_is_clear_for_each_look_and_each_observer_at_each_round() {
        for state in cleans() {
            for seat in Seat::ALL {
                assert_eq!(state.first(seat), clear(&state), "first {seat:?}");
                assert_eq!(state.second(seat), clear(&state), "second {seat:?}");
            }
        }
    }

    /// The finding `finding`.
    fn found(finding: Finding) -> Verdict {
        Verdict::Found(finding)
    }

    #[test]
    fn each_hart_s_round_number_alone_differing_is_found_by_every_look() {
        for clean in cleans() {
            for hart in 0..HARTS {
                for other in [1, 2, 0x8000_0000_0000_0000, u64::MAX] {
                    let mut state = clean;
                    state.rounds[hart] = Round::new(clean.round().get() ^ other);
                    for seat in Seat::ALL {
                        let differ = found(Finding::RoundsDiffer);
                        assert_eq!(state.first(seat), differ, "first {seat:?} {hart}");
                        assert_eq!(state.second(seat), differ, "second {seat:?} {hart}");
                    }
                }
            }
        }
    }

    /// Part `p`'s row of the test table.
    fn row(p: usize) -> PartRow {
        TABLE[p]
    }

    /// Part `p`'s id.
    fn part_id(p: usize) -> PartId {
        row(p).part()
    }

    #[test]
    fn side_a_s_slot_for_the_round_not_labelled_for_it_is_found_by_the_coordinator_s_first_look() {
        for clean in cleans() {
            let slot = clean.round().slot();
            for part in 0..PARTS {
                for wrong in clean.not_for_the_round() {
                    let mut state = clean;
                    state.set_label(part, SIDE_A, slot, wrong);
                    let finding = found(Finding::WrongLabel(part_id(part), SIDE_A));
                    assert_eq!(state.first(Seat::Coordinator), finding, "{part} {wrong:?}");
                }
            }
        }
    }

    #[test]
    fn side_b_or_a_member_s_copy_unlike_side_a_is_found_by_the_coordinator_s_first_look() {
        for clean in cleans() {
            let slot = clean.round().slot();
            for part in 0..PARTS {
                for instance in Instance::ALL {
                    for broken in clean.breaks(part) {
                        let state = clean.with(part, instance, slot, broken);
                        let id = part_id(part);
                        let finding = if instance != SIDE_A {
                            Finding::PartDiffers(id, instance)
                        } else if broken.unnames_the_round(&clean) {
                            Finding::WrongLabel(id, SIDE_A)
                        } else {
                            Finding::PartDiffers(id, SIDE_B)
                        };
                        let first = state.first(Seat::Coordinator);
                        assert_eq!(first, found(finding), "{part} {instance:?} {broken:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_member_s_own_slot_for_the_round_not_labelled_for_it_is_found_by_its_first_look() {
        for clean in cleans() {
            let slot = clean.round().slot();
            for me in Third::ALL {
                let mine = Instance::Member(me);
                for part in 0..PARTS {
                    for wrong in clean.not_for_the_round() {
                        let mut state = clean;
                        state.set_label(part, mine, slot, wrong);
                        let finding = found(Finding::WrongLabel(part_id(part), mine));
                        assert_eq!(state.first(Seat::Member(me)), finding, "{me:?} {part}");
                    }
                }
            }
        }
    }

    /// What member `me`'s first look gives when `broken` is put into `instance`'s slot for
    /// the round of part `part`, and nothing else is wrong.
    fn member_first_expects(
        clean: &State,
        me: Third,
        part: usize,
        instance: Instance,
        broken: Break,
    ) -> Verdict {
        let id = part_id(part);
        let mine = Instance::Member(me);
        if instance == mine {
            if broken.unnames_the_round(clean) {
                found(Finding::WrongLabel(id, mine))
            } else {
                found(Finding::PartDiffers(id, SIDE_A))
            }
        } else if [SIDE_A, SIDE_B, Instance::Member(me.checks())].contains(&instance) {
            found(Finding::PartDiffers(id, instance))
        } else {
            clear(clean)
        }
    }

    #[test]
    fn a_side_or_the_checked_member_s_copy_unlike_a_member_s_own_is_found_by_its_first_look() {
        for clean in cleans() {
            let slot = clean.round().slot();
            for me in Third::ALL {
                for part in 0..PARTS {
                    for instance in Instance::ALL {
                        for broken in clean.breaks(part) {
                            let state = clean.with(part, instance, slot, broken);
                            let expected = member_first_expects(&clean, me, part, instance, broken);
                            let first = state.first(Seat::Member(me));
                            assert_eq!(first, expected, "{me:?} {part} {instance:?} {broken:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_fixed_thing_unlike_the_looker_s_reference_is_found_by_a_member_s_first_look() {
        for clean in cleans() {
            for k in 0..FIXED {
                let id = FixedId::new(k).unwrap();
                let mut thing_changed = clean;
                thing_changed.things[k][1] ^= 0x10;
                for me in Third::ALL {
                    let expected = if own(me, k) {
                        clear(&clean)
                    } else {
                        found(Finding::FixedDiffers(id))
                    };
                    assert_eq!(
                        thing_changed.first(Seat::Member(me)),
                        expected,
                        "{me:?} {k}"
                    );
                    if !own(me, k) {
                        let mut reference_changed = clean;
                        reference_changed.references[k][me.index()][0] ^= 0x10;
                        let first = reference_changed.first(Seat::Member(me));
                        assert_eq!(first, found(Finding::FixedDiffers(id)), "{me:?} {k}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_member_s_reference_unlike_that_of_the_member_it_checks_is_found_by_its_first_look() {
        for clean in cleans() {
            for k in 0..FIXED {
                let id = FixedId::new(k).unwrap();
                for holder in Third::ALL {
                    let mut state = clean;
                    state.references[k][holder.index()][2] ^= 0x10;
                    for me in Third::ALL {
                        let expected = if me == holder && !own(me, k) {
                            found(Finding::FixedDiffers(id))
                        } else if me == holder || me.checks() == holder {
                            found(Finding::ReferenceDiffers(id))
                        } else {
                            clear(&clean)
                        };
                        let first = state.first(Seat::Member(me));
                        assert_eq!(first, expected, "{me:?} {holder:?} {k}");
                    }
                }
            }
        }
    }

    /// Part `p`'s step's id.
    fn step_id(p: usize) -> StepId {
        TABLE[p].step()
    }

    #[test]
    fn side_a_s_result_not_labelled_for_the_next_round_and_this_period_is_found_by_the_coordinator_s_second_look(
    ) {
        for clean in cleans() {
            for part in 0..PARTS {
                for wrong in clean.results_not_labelled() {
                    let state = clean.with_result_label(part, Side::A, wrong);
                    let missing = found(Finding::ResultMissing(step_id(part), Side::A));
                    assert_eq!(state.second(Seat::Coordinator), missing, "{part} {wrong:?}");
                }
            }
        }
    }

    #[test]
    fn a_round_with_no_next_round_is_found_by_the_coordinator_s_second_look_as_side_a_s_result_missing(
    ) {
        let last = State::clean(u64::MAX, 9);
        let missing = found(Finding::ResultMissing(step_id(0), Side::A));
        assert_eq!(last.second(Seat::Coordinator), missing);
    }

    #[test]
    fn side_b_s_result_not_labelled_for_the_next_round_and_this_period_is_found_by_the_coordinator_s_second_look(
    ) {
        for clean in cleans() {
            for part in 0..PARTS {
                for wrong in clean.results_not_labelled() {
                    let state = clean.with_result_label(part, Side::B, wrong);
                    let missing = found(Finding::ResultMissing(step_id(part), Side::B));
                    assert_eq!(state.second(Seat::Coordinator), missing, "{part} {wrong:?}");
                }
            }
        }
    }

    #[test]
    fn results_that_differ_by_one_byte_are_found_by_the_coordinator_s_second_look() {
        for clean in cleans() {
            for part in 0..PARTS {
                for side in Side::ALL {
                    for at in [0, row(part).size() - 1] {
                        let state = clean.with_result_byte(part, side, at);
                        let differ = found(Finding::ResultsDiffer(step_id(part)));
                        let second = state.second(Seat::Coordinator);
                        assert_eq!(second, differ, "{part} {side:?} {at}");
                    }
                }
            }
        }
    }

    #[test]
    fn side_a_s_result_copied_and_not_labelled_for_the_next_round_and_this_period_is_found_by_a_member_s_second_look(
    ) {
        for clean in cleans() {
            for part in 0..PARTS {
                for wrong in clean.results_not_labelled() {
                    let state = clean.with_result_label(part, Side::A, wrong);
                    let missing = found(Finding::ResultMissing(step_id(part), Side::A));
                    for me in Third::ALL {
                        let second = state.second(Seat::Member(me));
                        assert_eq!(second, missing, "{me:?} {part} {wrong:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_round_with_no_next_round_is_found_by_a_member_s_second_look_as_side_a_s_result_missing() {
        let last = State::clean(u64::MAX, 9);
        let missing = found(Finding::ResultMissing(step_id(0), Side::A));
        for me in Third::ALL {
            assert_eq!(last.second(Seat::Member(me)), missing, "{me:?}");
        }
    }

    #[test]
    fn side_b_s_result_not_labelled_for_the_next_round_and_this_period_is_found_by_a_member_s_second_look(
    ) {
        for clean in cleans() {
            for part in 0..PARTS {
                for wrong in clean.results_not_labelled() {
                    let state = clean.with_result_label(part, Side::B, wrong);
                    let missing = found(Finding::ResultMissing(step_id(part), Side::B));
                    for me in Third::ALL {
                        let second = state.second(Seat::Member(me));
                        assert_eq!(second, missing, "{me:?} {part} {wrong:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn results_that_differ_by_one_byte_are_found_by_a_member_s_second_look() {
        for clean in cleans() {
            for part in 0..PARTS {
                for side in Side::ALL {
                    for at in [0, row(part).size() - 1] {
                        let state = clean.with_result_byte(part, side, at);
                        let differ = found(Finding::ResultsDiffer(step_id(part)));
                        for me in Third::ALL {
                            let second = state.second(Seat::Member(me));
                            assert_eq!(second, differ, "{me:?} {part} {side:?} {at}");
                        }
                    }
                }
            }
        }
    }

    /// Bytes of part `part` that are not a value: the pattern, and the clean result with
    /// its check byte made equal to its number.
    fn not_values(clean: &State, part: usize) -> [[u8; WIDE]; 2] {
        let a = SIDE_A.index();
        let mut unchecked = clean.bytes[part][a][clean.other_slot().index()];
        unchecked[1] = unchecked[0];
        [[0xA5; WIDE], unchecked]
    }

    #[test]
    fn results_alike_that_are_not_a_value_are_found_by_a_member_s_second_look_and_not_the_coordinator_s(
    ) {
        for clean in cleans() {
            for part in 0..PARTS {
                for bytes in not_values(&clean, part) {
                    assert!(!row(part).is_value(&bytes[..row(part).size()]));
                    let state = clean.with_results(part, bytes);
                    let not_a_value = found(Finding::NotAValue(step_id(part)));
                    for me in Third::ALL {
                        let second = state.second(Seat::Member(me));
                        assert_eq!(second, not_a_value, "{me:?} {part} {bytes:?}");
                    }
                    assert_eq!(state.second(Seat::Coordinator), clear(&clean));
                }
            }
        }
    }

    #[test]
    fn a_member_s_own_slot_for_the_round_not_labelled_for_it_is_found_by_its_second_look() {
        for clean in cleans() {
            let slot = clean.round().slot();
            for me in Third::ALL {
                let mine = Instance::Member(me);
                for part in 0..PARTS {
                    for wrong in clean.not_for_the_round() {
                        let mut state = clean;
                        state.set_label(part, mine, slot, wrong);
                        let finding = found(Finding::WrongLabel(part_id(part), mine));
                        assert_eq!(state.second(Seat::Member(me)), finding, "{me:?} {part}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_member_s_own_value_before_that_is_not_a_value_is_found_by_its_second_look() {
        for clean in cleans() {
            let slot = clean.round().slot();
            for me in Third::ALL {
                let mine = Instance::Member(me);
                for part in 0..PARTS {
                    let size = row(part).size();
                    let mut pattern = clean;
                    pattern.bytes[part][mine.index()][slot.index()] = [0xA5; WIDE];
                    let changed =
                        [0, size - 1].map(|at| clean.with(part, mine, slot, Break::Byte(at)));
                    for state in [pattern, changed[0], changed[1]] {
                        let before = &state.bytes[part][mine.index()][slot.index()][..size];
                        assert!(!row(part).is_value(before));
                        let finding = found(Finding::PartDiffers(part_id(part), mine));
                        assert_eq!(state.second(Seat::Member(me)), finding, "{me:?} {part}");
                    }
                }
            }
        }
    }

    /// The number the clean state at round `r` holds for it.
    fn number(clean: &State) -> u8 {
        number_at(clean.round().get())
    }

    #[test]
    fn results_alike_that_the_rule_refuses_are_found_by_a_member_s_second_look_and_not_the_coordinator_s(
    ) {
        for clean in cleans() {
            let before = number(&clean);
            for part in 0..PARTS {
                for refused in [before, before + 2, before.wrapping_sub(1)] {
                    let state = clean.with_results(part, value(part, refused));
                    let not_allowed = found(Finding::NotAllowed(step_id(part)));
                    for me in Third::ALL {
                        let second = state.second(Seat::Member(me));
                        assert_eq!(second, not_allowed, "{me:?} {part} {refused}");
                    }
                    assert_eq!(state.second(Seat::Coordinator), clear(&clean));
                }
            }
        }
    }

    #[test]
    fn a_member_s_own_value_before_that_the_new_value_may_not_follow_is_found_by_its_second_look() {
        for clean in cleans() {
            let slot = clean.round().slot();
            for me in Third::ALL {
                let mine = Instance::Member(me);
                for part in 0..PARTS {
                    let mut state = clean;
                    state.bytes[part][mine.index()][slot.index()] = value(part, number(&clean) + 7);
                    let not_allowed = found(Finding::NotAllowed(step_id(part)));
                    assert_eq!(state.second(Seat::Member(me)), not_allowed, "{me:?} {part}");
                }
            }
        }
    }

    #[test]
    fn a_slot_for_the_round_reaches_the_second_looks_only_as_a_member_s_own_value_before() {
        for clean in cleans() {
            let slot = clean.round().slot();
            for part in 0..PARTS {
                for instance in Instance::ALL {
                    for broken in clean.breaks(part) {
                        let state = clean.with(part, instance, slot, broken);
                        let second = state.second(Seat::Coordinator);
                        assert_eq!(second, clear(&clean), "{part} {instance:?} {broken:?}");
                        for me in Third::ALL {
                            let mine = Instance::Member(me);
                            let expected = match broken {
                                _ if instance != mine => clear(&clean),
                                Break::Label(_) if broken.unnames_the_round(&clean) => {
                                    found(Finding::WrongLabel(part_id(part), mine))
                                }
                                Break::Label(_) => clear(&clean),
                                Break::Byte(_) => found(Finding::PartDiffers(part_id(part), mine)),
                            };
                            let second = state.second(Seat::Member(me));
                            assert_eq!(second, expected, "{me:?} {part} {instance:?} {broken:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_member_s_first_look_is_clear_when_only_its_own_code_or_page_table_differs_from_its_reference(
    ) {
        for clean in cleans() {
            for me in Third::ALL {
                for k in (0..FIXED).filter(|k| own(me, *k)) {
                    let mut state = clean;
                    state.things[k] = [0xEE; FIXED_LEN];
                    assert_eq!(state.first(Seat::Member(me)), clear(&clean), "{me:?} {k}");
                }
            }
        }
    }

    #[test]
    fn a_member_s_first_look_is_clear_when_only_a_member_it_does_not_check_holds_a_different_copy()
    {
        for clean in cleans() {
            let slot = clean.round().slot();
            for me in Third::ALL {
                let unchecked = Third::ALL
                    .into_iter()
                    .filter(|other| *other != me && *other != me.checks());
                for other in unchecked {
                    for part in 0..PARTS {
                        for broken in clean.breaks(part) {
                            let state = clean.with(part, Instance::Member(other), slot, broken);
                            let first = state.first(Seat::Member(me));
                            assert_eq!(first, clear(&clean), "{me:?} {other:?} {part} {broken:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_coordinator_s_looks_are_clear_whatever_the_fixed_things_hold() {
        for clean in cleans() {
            let mut state = clean;
            for k in 0..FIXED {
                state.things[k] = [0xEE; FIXED_LEN];
                for member in Third::ALL {
                    state.references[k][member.index()] =
                        [u8::try_from(member.index()).unwrap(); FIXED_LEN];
                }
            }
            assert_eq!(state.first(Seat::Coordinator), clear(&clean));
            assert_eq!(state.second(Seat::Coordinator), clear(&clean));
        }
    }

    #[test]
    fn no_first_look_reads_the_other_slot() {
        for clean in cleans() {
            let (r, now) = (clean.round().get(), clean.now.get());
            let other = clean.other_slot().index();
            let fills: [([u8; LABEL_LEN], [u8; WIDE]); 5] = [
                ([0xFF; LABEL_LEN], [0xFF; WIDE]),
                ([0xA5; LABEL_LEN], [0xA5; WIDE]),
                (Label::Empty.encode(), [0x13, 0x57, 0x9B, 0xDF]),
                (label(r, now - 1), value(1, 200)),
                (label(r + 1, now), [0; WIDE]),
            ];
            for shift in 0..fills.len() {
                let mut state = clean;
                for part in 0..PARTS {
                    for instance in 0..INSTANCES {
                        let (label, bytes) = fills[(instance + part + shift) % fills.len()];
                        state.labels[part][instance][other] = label;
                        state.bytes[part][instance][other] = bytes;
                    }
                }
                for seat in Seat::ALL {
                    assert_eq!(state.first(seat), clear(&clean), "{seat:?} {shift}");
                }
            }
        }
    }

    #[test]
    fn a_first_look_is_clear_when_all_five_labels_name_the_round_and_one_same_wrong_period() {
        for clean in cleans() {
            let (r, now) = (clean.round().get(), clean.now.get());
            let slot = clean.round().slot().index();
            for made in [0, now, now + 5, u64::MAX] {
                for parts in [0..1, 1..2, 0..PARTS] {
                    let mut state = clean;
                    for part in parts {
                        for instance in 0..INSTANCES {
                            state.labels[part][instance][slot] = label(r, made);
                        }
                    }
                    for seat in Seat::ALL {
                        assert_eq!(state.first(seat), clear(&clean), "{seat:?} {made}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_round_numbers_come_before_everything() {
        for clean in cleans() {
            let mut state = clean.with(0, SIDE_A, clean.round().slot(), Break::Byte(0));
            state = state.with_result_byte(1, Side::B, 0);
            state.things[0][0] ^= 0x10;
            state.rounds[HARTS - 1] = Round::new(clean.round().get() + 1);
            for seat in Seat::ALL {
                assert_eq!(state.first(seat), found(Finding::RoundsDiffer), "{seat:?}");
                assert_eq!(state.second(seat), found(Finding::RoundsDiffer), "{seat:?}");
            }
        }
    }

    #[test]
    fn an_earlier_part_comes_before_a_later_one() {
        for clean in cleans() {
            let slot = clean.round().slot();
            let first =
                clean
                    .with(1, SIDE_A, slot, Break::Byte(0))
                    .with(0, SIDE_B, slot, Break::Byte(0));
            let earlier = found(Finding::PartDiffers(part_id(0), SIDE_B));
            for seat in Seat::ALL {
                assert_eq!(first.first(seat), earlier, "{seat:?}");
            }
            let second = clean.with_result_byte(1, Side::A, 0).with_result_label(
                0,
                Side::B,
                Label::Empty.encode(),
            );
            let earlier = found(Finding::ResultMissing(step_id(0), Side::B));
            for seat in Seat::ALL {
                assert_eq!(second.second(seat), earlier, "{seat:?}");
            }
        }
    }

    #[test]
    fn the_parts_come_before_the_fixed_things() {
        for clean in cleans() {
            let slot = clean.round().slot();
            let mut state = clean.with(PARTS - 1, SIDE_B, slot, Break::Byte(0));
            for k in 0..FIXED {
                state.things[k][0] ^= 0x10;
                state.references[k][0][0] ^= 0x20;
            }
            let part = found(Finding::PartDiffers(part_id(PARTS - 1), SIDE_B));
            for me in Third::ALL {
                assert_eq!(state.first(Seat::Member(me)), part, "{me:?}");
            }
        }
    }

    #[test]
    fn each_thing_comes_before_any_reference() {
        for clean in cleans() {
            for me in Third::ALL {
                let last_other = (0..FIXED).rev().find(|k| !own(me, *k)).unwrap();
                let mut state = clean;
                state.things[last_other][0] ^= 0x10;
                state.references[0][me.checks().index()][0] ^= 0x10;
                let thing = found(Finding::FixedDiffers(FixedId::new(last_other).unwrap()));
                assert_eq!(state.first(Seat::Member(me)), thing, "{me:?}");
            }
        }
    }

    #[test]
    fn at_a_first_look_the_label_comes_before_the_comparison() {
        for clean in cleans() {
            let slot = clean.round().slot();
            let [empty, two_on, one_on] = clean.not_for_the_round();
            for part in 0..PARTS {
                for wrong in [empty, two_on, one_on] {
                    let coordinator = clean.with(part, SIDE_A, slot, Break::Label(wrong)).with(
                        part,
                        SIDE_B,
                        slot,
                        Break::Byte(0),
                    );
                    let label = found(Finding::WrongLabel(part_id(part), SIDE_A));
                    assert_eq!(coordinator.first(Seat::Coordinator), label);
                    for me in Third::ALL {
                        let mine = Instance::Member(me);
                        let member = clean.with(part, mine, slot, Break::Label(wrong)).with(
                            part,
                            SIDE_A,
                            slot,
                            Break::Byte(0),
                        );
                        let label = found(Finding::WrongLabel(part_id(part), mine));
                        assert_eq!(member.first(Seat::Member(me)), label, "{me:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn at_a_second_look_the_labels_come_before_the_comparison_and_the_comparison_before_the_values()
    {
        for clean in cleans() {
            let slot = clean.round().slot();
            let [_, other_period, ..] = clean.results_not_labelled();
            for part in 0..PARTS {
                let step = step_id(part);
                // Side A's label, before side B's and before the comparison.
                let state = clean
                    .with_result_label(part, Side::A, other_period)
                    .with_result_label(part, Side::B, Label::Empty.encode());
                for seat in Seat::ALL {
                    let missing = found(Finding::ResultMissing(step, Side::A));
                    assert_eq!(state.second(seat), missing, "{seat:?}");
                }
                // Side B's label, before the comparison.
                let state = clean
                    .with_result_label(part, Side::B, other_period)
                    .with_result_byte(part, Side::B, 0);
                for seat in Seat::ALL {
                    let missing = found(Finding::ResultMissing(step, Side::B));
                    assert_eq!(state.second(seat), missing, "{seat:?}");
                }
                // The comparison, before the new value and the value before are read.
                let state = clean.with_result_byte(part, Side::A, 0).with(
                    part,
                    SIDE_A,
                    slot,
                    Break::Byte(0),
                );
                let mut state = state;
                for me in Third::ALL {
                    state =
                        state.with(part, Instance::Member(me), slot, Break::Label(other_period));
                }
                for seat in Seat::ALL {
                    let differ = found(Finding::ResultsDiffer(step));
                    assert_eq!(state.second(seat), differ, "{seat:?}");
                }
                for me in Third::ALL {
                    let mine = Instance::Member(me);
                    // The new value, before the value before's label.
                    let state = clean.with_results(part, [0xA5; WIDE]).with(
                        part,
                        mine,
                        slot,
                        Break::Label(Label::Empty.encode()),
                    );
                    let second = state.second(Seat::Member(me));
                    assert_eq!(second, found(Finding::NotAValue(step)), "{me:?}");
                    // The value before's label, before its bytes.
                    let state = clean
                        .with(part, mine, slot, Break::Label(Label::Empty.encode()))
                        .with(part, mine, slot, Break::Byte(0));
                    let second = state.second(Seat::Member(me));
                    assert_eq!(
                        second,
                        found(Finding::WrongLabel(part_id(part), mine)),
                        "{me:?}"
                    );
                    // The value before's bytes, before the rule.
                    let state = clean
                        .with_results(part, value(part, number(&clean) + 3))
                        .with(part, mine, slot, Break::Byte(0));
                    let second = state.second(Seat::Member(me));
                    assert_eq!(
                        second,
                        found(Finding::PartDiffers(part_id(part), mine)),
                        "{me:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn who_sees_one_changed_byte_in_each_instance_s_slot_for_the_round_is_as_the_fault_table_says()
    {
        for clean in cleans() {
            let slot = clean.round().slot();
            for part in 0..PARTS {
                for instance in Instance::ALL {
                    let state = clean.with(part, instance, slot, Break::Byte(0));
                    let seen = Seat::ALL.map(|seat| matches!(state.first(seat), Verdict::Found(_)));
                    let expected = Seat::ALL.map(|seat| match (instance, seat) {
                        (Instance::Side(_), _) | (Instance::Member(_), Seat::Coordinator) => true,
                        (Instance::Member(x), Seat::Member(me)) => me == x || me.checks() == x,
                    });
                    assert_eq!(seen, expected, "{part} {instance:?}");
                }
            }
        }
    }

    #[test]
    fn a_member_s_second_look_reads_its_own_copy_and_never_side_a_s() {
        let empty = Label::Empty.encode();
        for clean in cleans() {
            let n = clean.other_slot();
            for me in Third::ALL {
                let mine = Instance::Member(me);
                let copied = clean.copied(me);
                for part in 0..PARTS {
                    let step = step_id(part);
                    // Its own copy changed after the copy was made is found.
                    let byte = copied.with(part, mine, n, Break::Byte(0));
                    let differ = found(Finding::ResultsDiffer(step));
                    assert_eq!(byte.member_second_as_is(me), differ, "{me:?} {part}");
                    let label = copied.with(part, mine, n, Break::Label(empty));
                    let missing = found(Finding::ResultMissing(step, Side::A));
                    assert_eq!(label.member_second_as_is(me), missing, "{me:?} {part}");
                    // Side A's changed after the copy was made leaves it clear.
                    for broken in [Break::Byte(0), Break::Label(empty)] {
                        let state = copied.with(part, SIDE_A, n, broken);
                        let second = state.member_second_as_is(me);
                        assert_eq!(second, clear(&clean), "{me:?} {part} {broken:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn results_alike_and_not_labelled_for_the_next_round_and_this_period_are_found_by_every_second_look(
    ) {
        for clean in cleans() {
            assert!(clean.round().next().is_some());
            for part in 0..PARTS {
                for wrong in clean.results_not_labelled() {
                    let state = clean
                        .with_result_label(part, Side::A, wrong)
                        .with_result_label(part, Side::B, wrong);
                    let missing = found(Finding::ResultMissing(step_id(part), Side::A));
                    for seat in Seat::ALL {
                        assert_eq!(state.second(seat), missing, "{seat:?} {part} {wrong:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn instances_alike_and_not_labelled_for_the_round_are_found_by_every_first_look_as_a_wrong_label(
    ) {
        for clean in cleans() {
            let slot = clean.round().slot();
            for part in 0..PARTS {
                for wrong in clean.not_for_the_round() {
                    let mut state = clean;
                    for instance in Instance::ALL {
                        state.set_label(part, instance, slot, wrong);
                    }
                    let id = part_id(part);
                    let first = state.first(Seat::Coordinator);
                    assert_eq!(
                        first,
                        found(Finding::WrongLabel(id, SIDE_A)),
                        "{part} {wrong:?}"
                    );
                    for me in Third::ALL {
                        let mine = Instance::Member(me);
                        let first = state.first(Seat::Member(me));
                        assert_eq!(first, found(Finding::WrongLabel(id, mine)), "{me:?} {part}");
                    }
                }
            }
        }
    }

    #[test]
    fn at_a_member_s_first_look_side_a_comes_before_side_b_and_side_b_before_the_checked_member() {
        for clean in cleans() {
            let slot = clean.round().slot();
            for me in Third::ALL {
                let checked = Instance::Member(me.checks());
                let pairs = [(SIDE_A, SIDE_B), (SIDE_A, checked), (SIDE_B, checked)];
                for part in 0..PARTS {
                    for (earlier, later) in pairs {
                        let state = clean.with(part, later, slot, Break::Byte(0)).with(
                            part,
                            earlier,
                            slot,
                            Break::Byte(0),
                        );
                        let first = state.first(Seat::Member(me));
                        let finding = found(Finding::PartDiffers(part_id(part), earlier));
                        assert_eq!(first, finding, "{me:?} {part} {earlier:?} {later:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn at_the_coordinator_s_first_look_side_b_comes_first_then_the_members_in_member_order() {
        for clean in cleans() {
            let slot = clean.round().slot();
            for part in 0..PARTS {
                for later in Third::ALL {
                    let earlier = [SIDE_B].into_iter().chain(
                        Third::ALL
                            .into_iter()
                            .filter(|m| m.index() < later.index())
                            .map(Instance::Member),
                    );
                    for earlier in earlier {
                        let later = Instance::Member(later);
                        let state = clean.with(part, later, slot, Break::Byte(0)).with(
                            part,
                            earlier,
                            slot,
                            Break::Byte(0),
                        );
                        let first = state.first(Seat::Coordinator);
                        let finding = found(Finding::PartDiffers(part_id(part), earlier));
                        assert_eq!(first, finding, "{part} {earlier:?} {later:?}");
                    }
                }
            }
        }
    }

    /// Member `me`'s first look at `state`, with the fixed things handed in id order and
    /// then in the reverse order.
    fn first_both_ways(state: &State, me: Third) -> [Verdict; 2] {
        let held = state.held();
        let in_id_order = State::fixed(&held, me);
        let mut reversed = in_id_order;
        reversed.reverse();
        let parts = state.parts();
        [in_id_order, reversed]
            .map(|fixed| member_first(me, state.now, &state.rounds, &parts, &fixed).verdict())
    }

    #[test]
    fn a_member_s_first_look_takes_the_fixed_things_in_the_order_its_caller_hands_them() {
        let id = |k| FixedId::new(k).unwrap();
        for clean in cleans() {
            for me in Third::ALL {
                // Two things that are not its own, each unlike its reference.
                let lowest = (0..FIXED).find(|k| !own(me, *k)).unwrap();
                let highest = (0..FIXED).rev().find(|k| !own(me, *k)).unwrap();
                let mut things = clean;
                things.things[lowest][0] ^= 0x10;
                things.things[highest][0] ^= 0x10;
                let expected = [lowest, highest].map(|k| found(Finding::FixedDiffers(id(k))));
                assert_eq!(first_both_ways(&things, me), expected, "{me:?}");
                // The checked member's references of the first and the last thing.
                let (first, last) = (0, FIXED - 1);
                let mut references = clean;
                references.references[first][me.checks().index()][0] ^= 0x10;
                references.references[last][me.checks().index()][0] ^= 0x10;
                let expected = [first, last].map(|k| found(Finding::ReferenceDiffers(id(k))));
                assert_eq!(first_both_ways(&references, me), expected, "{me:?}");
            }
        }
    }
}
