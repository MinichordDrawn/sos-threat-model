//! Which slots of a part each piece copies out: the ones its rule looks at, and no other.
//! `harts.md`, "No reference into the pages": a piece copies out only what its rule looks
//! at, so that within a phase no entry reads what another entry of that phase writes;
//! `protocol.md`, "One period", steps 1 to 4 and 7, which say what each looks at.
//!
//! A rule is handed a part with both slots of all five instances, as `rules` has it. A slot
//! a piece does not copy out is handed as a slot not read, which is a slot not there: it
//! names no round and is the same as no slot. The rule never looks at it, which the tests
//! below hold, rule by rule, against every slot read.
//!
//! What a rule looks at follows from the round, so a piece reads the round numbers first,
//! and asks here with the round its rule takes. Where the numbers do not let the rule
//! take a round, the rule looks at no slot, and nothing is copied out.

use sos_types::{Instance, Seat, Side, SlotId, Third, INSTANCES, SLOTS};

/// How much of one slot a piece copies out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Take {
    /// Nothing: the rule does not look at it.
    Nothing,
    /// Its label alone: the rule looks only at whether it names a round.
    Label,
    /// Its label and its bytes.
    Whole,
}

/// How much of each slot of a part a piece copies out, for each instance in the order of
/// [`Instance::ALL`] and each slot in the order of [`SlotId::ALL`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Wanted([[Take; SLOTS]; INSTANCES]);

impl Wanted {
    /// No slot.
    pub(crate) const NONE: Wanted = Wanted([[Take::Nothing; SLOTS]; INSTANCES]);

    /// Every slot, whole: what the tests hand a rule beside what its piece copies out.
    #[cfg(test)]
    pub(crate) const EVERY: Wanted = Wanted([[Take::Whole; SLOTS]; INSTANCES]);

    /// How much of `slot` of `instance` is copied out.
    pub(crate) const fn take(&self, instance: Instance, slot: SlotId) -> Take {
        *slot.pick(instance.pick(&self.0))
    }

    /// The same, with `slot` of each of `instances` taken as `take`.
    fn with(mut self, instances: &[Instance], slot: SlotId, take: Take) -> Wanted {
        for instance in instances {
            *slot.pick_mut(instance.pick_mut(&mut self.0)) = take;
        }
        self
    }

    /// The first look of the observer in `seat`, with `r` the slot of the round all four
    /// harts hold. The coordinator: slot `r` of every instance. A member: slot `r` of its
    /// own, side A's, side B's and the member it checks.
    pub(crate) fn first_look(seat: Seat, r: SlotId) -> Wanted {
        match seat {
            Seat::Coordinator => Wanted::NONE.with(&Instance::ALL, r, Take::Whole),
            Seat::Member(me) => {
                let looked = [own(me), SIDE_A, SIDE_B, own(me.checks())];
                Wanted::NONE.with(&looked, r, Take::Whole)
            }
        }
    }

    /// The second look of the observer in `seat`, with `r` the slot of the round all four
    /// harts hold, and its other slot, where the next round is made. The coordinator: the
    /// other slot of side A and side B. A member, after its copy of side A's: the other
    /// slot of its own, which stands for side A's, and of side B, and its own slot `r`.
    pub(crate) fn second_look(seat: Seat, r: SlotId) -> Wanted {
        let next = r.other();
        match seat {
            Seat::Coordinator => Wanted::NONE.with(&[SIDE_A, SIDE_B], next, Take::Whole),
            Seat::Member(me) => Wanted::NONE
                .with(&[own(me), SIDE_B], next, Take::Whole)
                .with(&[own(me)], r, Take::Whole),
        }
    }

    /// The kernel's check before a step of `side`, and its copy's, with `r` the slot of the
    /// round the hart holds: the label of `side`'s slot `r`, and nothing else.
    pub(crate) fn labels(side: Side, r: SlotId) -> Wanted {
        Wanted::NONE.with(&[Instance::Side(side)], r, Take::Label)
    }

    /// Repair's step 2, with `r` the slot of the round three or more harts hold: slot `r`
    /// of every instance.
    pub(crate) fn repair(r: SlotId) -> Wanted {
        Wanted::NONE.with(&Instance::ALL, r, Take::Whole)
    }
}

/// Side A's instance.
const SIDE_A: Instance = Instance::Side(Side::A);

/// Side B's instance.
const SIDE_B: Instance = Instance::Side(Side::B);

/// Member `me`'s instance.
const fn own(me: Third) -> Instance {
    Instance::Member(me)
}
