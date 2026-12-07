//! The kernel's part: the one part of the kernel's scope, its byte form, its rule and its
//! step. `edge.md`, "Taking it": "The kernel's part, which today is a counter, grows: the
//! counter and its complement as now, how many bytes were ever typed, the last thirty-two
//! bytes typed, and whether the end was chosen, and since stage 6 what is shown, the menu
//! with its mark or a program"; `simulator.md`, "The system for the run";
//! `records/briefs/105`, decided 1 to 4. And what is shown: `programs.md`, "The menu";
//! `records/briefs/138`, decided 1 to 3.
//!
//! [`KernelPart`] is one typed stored thing of a fixed length, [`KERNEL_PART_LEN`]: the
//! counter and its complement, each a word; how many bytes were ever typed, a word; the last
//! [`LAST`] bytes typed, oldest first, zeros before any is typed; whether the end was
//! chosen, a word that is 0 or 1; and what the lower screen shows, a word: the menu with the
//! choice its mark is on, or a program, of the machine's table ([`PROGRAMS`]). Its fields
//! are private and only [`KernelPart::START`], [`KernelPart::next`] and [`Part::decode`]
//! make one, so every value is one a run can reach: where fewer than [`LAST`] bytes were
//! ever typed, the last bytes begin with zeros, one for each byte not yet typed.
//!
//! Its bytes are a value only where the counter's complement holds and every field is one
//! the type can hold, so reading back is total, and neither the pattern, nor all zeros, nor
//! all `0xFF` is a value. What is shown is a value only with its mark on a choice the menu
//! has, or a program the table has (`menu`).
//!
//! [`KernelPart::next`] is what a round's value is: one total function of the value before
//! and a period's input, called by the step and by the simulator's own working out of
//! `S(r)`. It takes the input's keys by what is shown, by the menu's one function,
//! `Shown::take`: the end is set where they choose `exit`. [`Part::allowed`] is looser on
//! purpose: it does not know what was typed, and the two sides are what catch a wrong byte.
//!
//! The menu's choices are the programs of the machine's table, which the one image is laid
//! from. The simulator's system alone runs the same part and the same step, so its menu
//! lists them too, and a program chosen there has no entry to run: claim 2 holds what the
//! kernel's scope records with a program to what it records alone, typed alike, and that
//! asks one part for both (`records/briefs/138`, part 5 of the hand-back).

use crate::counter::Counter;
use crate::input::{Input, TYPED};
use crate::menu::{may_follow, Shown, SHOWN_LEN};
use crate::program::PROGRAMS;
use crate::tables::PARTS;
use crate::take::{take, ToTake};
use sos_types::{Part, PartId};

/// How many of the bytes typed last the part keeps: thirty-two.
pub const LAST: usize = 32;

/// The length of a word of the part's byte form.
const WORD: usize = 8;

/// The length of the part's byte form: the counter, its complement and the count typed, a
/// word each; the last bytes; the end, a word; and what is shown, a word.
pub const KERNEL_PART_LEN: usize = WORD + WORD + WORD + LAST + WORD + SHOWN_LEN;

/// What the kernel's part says is shown: the menu or a program of the machine's table.
pub type KernelShown = Shown<PROGRAMS>;

/// The kernel's part: the counter, how many bytes were ever typed, the last [`LAST`] of them,
/// whether the end was chosen, and what is shown. Every value of it is one a run can reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KernelPart {
    counter: Counter,
    typed: u64,
    last: [u8; LAST],
    end: bool,
    shown: KernelShown,
}

impl KernelPart {
    /// Its value at boot: counter 0, nothing typed, no end, and the menu shown, its mark on
    /// the first choice.
    pub const START: KernelPart = KernelPart::untyped(Counter::new(0));

    /// The value after `counter` rounds in which nothing was typed: what every round holds in
    /// a run with no input, round `r` the counter `r`.
    pub const fn untyped(counter: Counter) -> KernelPart {
        KernelPart {
            counter,
            typed: 0,
            last: [0; LAST],
            end: false,
            shown: Shown::START,
        }
    }

    /// What the lower screen shows: the menu, with the choice its mark is on, or a program.
    pub const fn shown(&self) -> KernelShown {
        self.shown
    }

    /// The counter: how many rounds the part has been made in.
    pub const fn counter(&self) -> Counter {
        self.counter
    }

    /// How many bytes were ever typed.
    pub const fn typed(&self) -> u64 {
        self.typed
    }

    /// The last [`LAST`] bytes typed, oldest first, zeros before any was typed.
    pub const fn last(&self) -> &[u8; LAST] {
        &self.last
    }

    /// Whether the end was chosen: `exit`, by a choosing key or the end key, with the menu
    /// shown.
    pub const fn end(&self) -> bool {
        self.end
    }

    /// The value of the round after this one, from this value and a period's input: one
    /// added to the counter, the count grown by the input's, the input's bytes shifted in
    /// after the last, and the input's keys taken by what is shown, by the menu's one
    /// function: what is shown as they leave it, and the end set where they choose `exit`,
    /// or kept. `None` at the largest counter or count, which have no next: refused, never
    /// wrapped.
    pub fn next(&self, input: &Input) -> Option<KernelPart> {
        let counter = self.counter.next()?;
        let grown = input.count().get();
        let typed = self.typed.checked_add(u64::try_from(grown).ok()?)?;
        let mut last = [0; LAST];
        for (to, from) in last
            .iter_mut()
            .zip(self.last.iter().skip(grown).chain(input.typed()))
        {
            *to = *from;
        }
        let taken = self.shown.take(input.typed());
        Some(KernelPart {
            counter,
            typed,
            last,
            end: self.end || taken.end,
            shown: taken.shown,
        })
    }

    /// Whether `last` is last bytes a value with `typed` bytes ever typed can hold: where
    /// fewer than [`LAST`] were typed, a zero for each byte not yet typed comes first.
    fn holds(typed: u64, last: &[u8; LAST]) -> bool {
        let not_yet = usize::try_from(typed).map_or(0, |typed| LAST.saturating_sub(typed));
        last.iter().take(not_yet).all(|byte| *byte == 0)
    }
}

impl Part<KERNEL_PART_LEN> for KernelPart {
    const ID: PartId = PartId::of::<0>();
    const START: [u8; KERNEL_PART_LEN] = form(&KernelPart::START);

    fn decode(bytes: &[u8; KERNEL_PART_LEN]) -> Option<KernelPart> {
        let (value, rest) = bytes.split_first_chunk::<WORD>()?;
        let (check, rest) = rest.split_first_chunk::<WORD>()?;
        let (typed, rest) = rest.split_first_chunk::<WORD>()?;
        let (last, rest) = rest.split_first_chunk::<LAST>()?;
        let (end, shown) = rest.split_first_chunk::<WORD>()?;
        let shown: &[u8; SHOWN_LEN] = shown.try_into().ok()?;
        let value = u64::from_le_bytes(*value);
        if u64::from_le_bytes(*check) != !value {
            return None;
        }
        let typed = u64::from_le_bytes(*typed);
        let end = match u64::from_le_bytes(*end) {
            0 => false,
            1 => true,
            _ => return None,
        };
        let shown = Shown::decode(shown)?;
        KernelPart::holds(typed, last).then_some(KernelPart {
            counter: Counter::new(value),
            typed,
            last: *last,
            end,
            shown,
        })
    }

    fn encode(&self) -> [u8; KERNEL_PART_LEN] {
        form(self)
    }

    /// A value may follow another if and only if its counter is greater; its count typed is
    /// not less, and greater by sixteen at most; its last bytes are the ones before shifted by
    /// that many; and what is shown and the end may follow, by the menu's rule: from the
    /// menu any mark, any program or the end, from a program that program or the menu with
    /// its mark on it and the end as it was, and an end never unset. It does not know what
    /// was typed: looser than the step on purpose, so a wrong value the rule allows is met,
    /// and the two sides must catch it.
    fn allowed(before: &KernelPart, after: &KernelPart) -> bool {
        let Some(grown) = after
            .typed
            .checked_sub(before.typed)
            .and_then(|grown| usize::try_from(grown).ok())
        else {
            return false;
        };
        after.counter.get() > before.counter.get()
            && grown <= TYPED
            && after
                .last
                .iter()
                .zip(before.last.iter().skip(grown))
                .all(|(after, before)| after == before)
            && may_follow((before.shown, before.end), (after.shown, after.end))
    }
}

/// The step of the kernel's part: takes this period's input and makes the next value.
///
/// `slots` holds the bytes of its side's slot for the round of each part, in table order, and
/// the part's is at the place of its id. `to_take` is its stage's period and the three input
/// copies, as it read them. `stage` is its stage, which the kernel has filled with the
/// pattern. The step takes the input by [`take`] and writes [`KernelPart::next`] of its
/// value before, whole, into the stage; or it writes nothing: when its slot's bytes are not
/// a value, when no two copies of its stage's period agree, when the value has no next, and
/// when either is not the part's length. So a step handed anything but a value and an input
/// leaves the pattern, and that is what is found. It reads no clock: the period is the
/// kernel's word.
///
/// It never reads or writes outside what it is handed. That is held by the language, not by
/// a test: it is safe code holding its borrows, and `unsafe` is forbidden in this crate.
pub fn step(slots: &[&[u8]; PARTS], to_take: &ToTake, stage: &mut [u8]) {
    let Some(next) = slots
        .get(KernelPart::ID.index())
        .and_then(|slot| <&[u8; KERNEL_PART_LEN]>::try_from(*slot).ok())
        .and_then(KernelPart::decode)
        .and_then(|before| {
            let input = take(to_take.period, &to_take.copies)?;
            before.next(&input)
        })
    else {
        return;
    };
    if let Ok(stage) = <&mut [u8; KERNEL_PART_LEN]>::try_from(stage) {
        *stage = next.encode();
    }
}

/// The byte form of `part`: the counter, little-endian, its complement, the count typed, the
/// last bytes, the end as a word, 0 or 1, and what is shown, by its own form. A const
/// function, so the boot bytes are worked out from it when compiled.
const fn form(part: &KernelPart) -> [u8; KERNEL_PART_LEN] {
    let mut form = [0; KERNEL_PART_LEN];
    let (value, rest) = form.split_at_mut(WORD);
    value.copy_from_slice(&part.counter.get().to_le_bytes());
    let (check, rest) = rest.split_at_mut(WORD);
    check.copy_from_slice(&(!part.counter.get()).to_le_bytes());
    let (typed, rest) = rest.split_at_mut(WORD);
    typed.copy_from_slice(&part.typed.to_le_bytes());
    let (last, rest) = rest.split_at_mut(LAST);
    last.copy_from_slice(&part.last);
    let (end, shown) = rest.split_at_mut(WORD);
    let end_word: u64 = if part.end { 1 } else { 0 };
    end.copy_from_slice(&end_word.to_le_bytes());
    shown.copy_from_slice(&part.shown.encode());
    form
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
