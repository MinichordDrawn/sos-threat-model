//! What the send reads and makes with a permit spent: side A's and side B's slots for the
//! round the permit spent gives, the status's gate worked out of them, and the value's two
//! copyings-out. `edge.md`, "The send", step 3; `records/briefs/120`, item 2.
//!
//! [`read`] takes the `Spent` by value, so it is handed one only after the permit is spent,
//! and the round it reads the sides by is the one that gives: a permit has no round to read
//! before it is spent (`rules`' `gate`). The gate takes the `Spent` from here and works the
//! sides out itself, for that round. A [`Twice`] is made here alone, of the slots this
//! reading copied out, and its fields are private to this module: so the value's rows come
//! only from a permit spent, and from no reading the send made of its own
//! (`records/briefs/116-handback.md`, trials b2 and b3).
//!
//! The two sides are read once, into one [`Pair`], each side by its own name, and that one
//! value is handed both to the gate and to the maker of the two copyings-out: so no call
//! names a side, and none can name one side twice (`records/briefs/124-handback.md`, B17).
//! Its fields are private to this module, and only the reading makes one. The end is asked
//! of each side's copying-out apart (`Twice::end`), which a test holds of two sides that
//! differ only in the end (B16). Each side's rows of a `Twice`, and `value`'s functions
//! that decode a side's bytes and make its rows, are the crate's alone: nothing outside
//! `period` can take one side's rows uncompared (`records/briefs/125`, item 3). The value's
//! rows the send
//! hands out to be sent come only of a `Twice`, so only of a permit spent. The rows
//! themselves are not the crate's alone: `parts`' `screen::shown::value` gives them of any
//! decoded value to any crate, and the simulator's judge makes them by its own lines.

use crate::carry::LARGEST;
use crate::read::SlotCopy;
use crate::value::{kernel_value, rows_of_value};
use crate::{read, Fault, Store};
use sos_parts::kernel_part::{KernelPart, KernelShown};
use sos_parts::menu::{Choice, Shown};
use sos_parts::program::PROGRAMS;
use sos_parts::screen::row::Row;
use sos_parts::screen::value::VALUE_ROWS;
use sos_parts::tables::{PARTS, PART_TABLE};
use sos_rules::gate::Spent;
use sos_rules::status::{Gate, Sides};
use sos_rules::view::SlotView;
use sos_types::{Side, SlotId};

use super::TheEnd;

/// With the permit `spent`, side A's and side B's slots for its round, every part, label and
/// bytes, each copied out twice, read from `store` into one pair; the status's gate, with the
/// permit and the sides worked out of that pair for that round; and where the sides agree,
/// each side's own copying-out of its slots in the same pair, for the value's rows. The one
/// maker of a [`Twice`].
pub(super) fn read<S: Store>(store: &S, spent: Spent) -> Result<(Gate, Option<Twice>), S::Stop> {
    let read = Pair::read(store, spent.round().slot())?;
    let pair = read.views()?;
    let gate = pair.gate(spent);
    let value = match gate {
        Gate::Permit(permitted) if permitted.sides() == Sides::Agree => Twice::of(&pair),
        Gate::Permit(_) | Gate::Reason(_) => None,
    };
    Ok((gate, value))
}

/// Side A's and side B's slots for one round, every part in table order: first as read,
/// then as the rules see them. One value, so that whatever is made of the two sides is made
/// of the same two, each its own: the gate and the two copyings-out take the pair whole, and
/// no call names a side. Its fields are private to this module.
pub(super) struct Pair<T> {
    /// Side A's.
    a: T,
    /// Side B's.
    b: T,
}

impl Pair<[SlotCopy; PARTS]> {
    /// Side A's slots `slot` and side B's, each read from `store` by its own side.
    fn read<S: Store>(store: &S, slot: SlotId) -> Result<Self, S::Stop> {
        Ok(Pair {
            a: read::side_slots(store, Side::A, slot)?,
            b: read::side_slots(store, Side::B, slot)?,
        })
    }

    /// The same two sides as the rules see them, each side's of its own slots.
    fn views(&self) -> Result<Pair<[SlotView<'_>; PARTS]>, Fault> {
        Ok(Pair {
            a: read::slot_views(&self.a)?,
            b: read::slot_views(&self.b)?,
        })
    }
}

impl Pair<[SlotView<'_>; PARTS]> {
    /// The status's gate with the permit `spent`, the sides worked out of this pair for its
    /// round: side A's slots as side A's, side B's as side B's.
    pub(super) fn gate(&self, spent: Spent) -> Gate {
        Gate::permitted(spent, &PART_TABLE, &self.a, &self.b)
    }
}

/// A pair made by hand, for the send's tests alone: two sides no store holds.
#[cfg(test)]
impl<T> Pair<T> {
    /// Of side A's `a` and side B's `b`.
    pub(super) fn given(a: T, b: T) -> Pair<T> {
        Pair { a, b }
    }
}

/// Side A's and side B's own copyings-out of their slots for the round, each kept as the
/// kernel's part's value its own bytes decode to, or none where they are no value, decoded
/// once as they are copied out, each side's apart: each of the value's rows is worked out
/// once from each, and the two compared, by `Sent::send` alone, and the end is asked of each
/// apart. Made only by this module's reading with a permit spent, of the pair its gate was
/// worked out of. It keeps values and not bytes so that a send's `Sent`, which rides in
/// `Did`, stays small enough for `Did` to be a plain value with the part grown by what is
/// shown (`records/briefs/138`, part 5 of the hand-back); the rows and the end are the same
/// functions of the same bytes as before, decoded earlier.
///
/// Nothing outside `period` takes one side's rows from it uncompared, nor calls the crate's
/// `value_rows` (`records/briefs/124-handback.md`, part 4): both are the crate's alone, so
/// the value's rows the send hands out come only of a permit spent. Any crate may still make
/// the value's rows of a decoded value by `parts`' `screen::shown::value`. (Public until
/// `records/briefs/125`, they were `from_a` and `from_b`.)
///
/// ```compile_fail,E0624
/// fn one_side(twice: &sos_period::Twice) {
///     let _ = twice.rows_of_a();
/// }
/// ```
///
/// ```compile_fail,E0624
/// fn other_side(twice: &sos_period::Twice) {
///     let _ = twice.rows_of_b();
/// }
/// ```
///
/// ```compile_fail,E0432
/// use sos_period::value_rows;
/// ```
///
/// The type itself is the crate's to hand out, in a send's rows, so a holder can say
/// whether there is one:
///
/// ```
/// fn has_value(sent: &sos_period::Sent) -> bool {
///     sent.rows().is_some_and(|rows| rows.value().is_some())
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Twice {
    a: Option<KernelPart>,
    b: Option<KernelPart>,
}

impl Twice {
    /// Both sides' slots for the round copied out of `pair`, each side's of its own, each
    /// decoded apart; or `None` for a part longer than the largest, which the part table
    /// never gives.
    pub(super) fn of(pair: &Pair<[SlotView<'_>; PARTS]>) -> Option<Twice> {
        Some(Twice {
            a: decoded(&copied(&pair.a)?),
            b: decoded(&copied(&pair.b)?),
        })
    }

    /// The value's rows worked out from side A's value, or `None` where its bytes are no
    /// value.
    pub(super) fn rows_of_a(&self) -> Option<[Row; VALUE_ROWS]> {
        rows_of_value(self.a.as_ref())
    }

    /// The value's rows worked out from side B's value, or `None` where its bytes are no
    /// value.
    pub(super) fn rows_of_b(&self) -> Option<[Row; VALUE_ROWS]> {
        rows_of_value(self.b.as_ref())
    }

    /// What is shown, where both sides' bytes are values and say the same: what the send
    /// reads the lower screen by (`records/briefs/141`, decided 5).
    pub(super) fn shown(&self) -> Option<KernelShown> {
        let (a, b) = (self.a.as_ref()?.shown(), self.b.as_ref()?.shown());
        (a == b).then_some(a)
    }

    /// Each side's mark, where its own value says the menu is shown: the menu's rows are
    /// drawn from each apart.
    pub(super) fn menus(&self) -> (Option<Choice<PROGRAMS>>, Option<Choice<PROGRAMS>>) {
        let mark = |side: Option<&KernelPart>| match side?.shown() {
            Shown::Menu(mark) => Some(mark),
            Shown::Program(_) => None,
        };
        (mark(self.a.as_ref()), mark(self.b.as_ref()))
    }

    /// The end asked where each side's bytes, decoded apart, are a value of the kernel's
    /// part with the end set; not asked otherwise. Two rows that agree are cells, and say
    /// the end only as a row the scan may not have sent that period: each side is read for
    /// it again, apart.
    pub(super) fn end(&self) -> TheEnd {
        TheEnd {
            asked: end_set(self.a.as_ref()) && end_set(self.b.as_ref()),
        }
    }
}

/// Two copyings-out made by hand, for the send's tests alone: the bytes a byte changed
/// after the reading would leave, which no reading of a store gives.
#[cfg(test)]
impl Twice {
    /// Of these bytes, each side's decoded apart as a reading's are.
    pub(super) fn of_bytes(a: [[u8; LARGEST]; PARTS], b: [[u8; LARGEST]; PARTS]) -> Twice {
        Twice {
            a: decoded(&a),
            b: decoded(&b),
        }
    }
}

/// Whether one side's value is one whose end is set.
fn end_set(side: Option<&KernelPart>) -> bool {
    side.is_some_and(KernelPart::end)
}

/// The bytes of `slots`, each part's in storage for the largest part.
fn copied(slots: &[SlotView<'_>; PARTS]) -> Option<[[u8; LARGEST]; PARTS]> {
    let mut all = [[0; LARGEST]; PARTS];
    for (to, slot) in all.iter_mut().zip(slots) {
        to.get_mut(..slot.bytes().len())?
            .copy_from_slice(slot.bytes());
    }
    Some(all)
}

/// The kernel's part's value of one side's bytes, each part's cut to its size; or `None`
/// where they are no value.
fn decoded(side: &[[u8; LARGEST]; PARTS]) -> Option<KernelPart> {
    let mut slots: [&[u8]; PARTS] = [&[]; PARTS];
    for ((slot, bytes), row) in slots.iter_mut().zip(side).zip(&PART_TABLE) {
        *slot = bytes.get(..row.size())?;
    }
    kernel_value(&slots)
}
