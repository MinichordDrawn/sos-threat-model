//! The simulator's device: the bytes typed and not yet drained, in order, with no bound.
//! `edge.md`, "Input"; `records/briefs/104`, decided 5: "The simulator's has a device: the
//! bytes typed and not yet drained, in order, with no bound. ... A drain takes from the
//! front; what it did not ask for stays."
//!
//! It is the machine's, beside its memory and its clock, and no stored thing: no look reads
//! it and no repair writes it. The store's way in takes from its front as many bytes as the
//! drain asks for and it holds, writes them into the drain's own bytes and answers how many,
//! so it never answers more than was asked. [`Typed`] is what is typed in each period of a
//! run: given, or drawn by the run's seed, from none to more than sixteen bytes of any
//! value but the end key, which is typed only where it is put, and the key that moves the
//! menu's mark down; the run puts each period's in the device before that period's in
//! slice.

use crate::draw;
use sos_parts::input::{END_KEY, TYPED};
use sos_parts::menu::{CHOOSE, DOWN, UP};
use sos_types::Tick;
use std::collections::VecDeque;

/// The device: the bytes typed and not yet drained, the oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Device {
    typed: VecDeque<u8>,
}

impl Device {
    /// A device with nothing typed.
    pub fn new() -> Device {
        Device::default()
    }

    /// Types `bytes`: each goes in after every byte typed before it.
    pub fn type_in(&mut self, bytes: &[u8]) {
        self.typed.extend(bytes);
    }

    /// The bytes typed and not yet drained, the oldest first.
    pub fn held(&self) -> Vec<u8> {
        self.typed.iter().copied().collect()
    }

    /// Takes from the front as many bytes as `into` has room for and the device holds,
    /// writes them into it from its first byte, and answers how many: never more than
    /// sixteen. The rest stay, in order.
    pub(crate) fn take(&mut self, into: &mut [u8; TYPED]) -> usize {
        let mut taken: usize = 0;
        for to in into.iter_mut() {
            let Some(byte) = self.typed.pop_front() else {
                break;
            };
            *to = byte;
            taken = taken.saturating_add(1);
        }
        taken
    }
}

/// The bytes a draw never gives, from the lowest: the end key, which a run types only where
/// it is put; and the key that moves the menu's mark down, which alone brings the mark from
/// the counter to `exit`, where a drawn choosing key would choose it and end a run before
/// its fault is judged (`records/briefs/138`, part 5 of the hand-back).
const NEVER_DRAWN: [u8; 2] = [END_KEY, DOWN];

// From the lowest, so that each is stepped over in turn.
const _: () = assert!(END_KEY < DOWN);

// One program in the machine's table, so the menu is it and `exit`, and the key down once
// brings the mark from the first choice to `exit` (`Typed::marking_exit`).
const _: () = assert!(sos_parts::program::PROGRAMS == 1);

/// A byte of any value but those never drawn, from a drawn number: one of the other 254,
/// each as often, each place of one never drawn taken by the bytes above it.
fn drawable(drawn: u64) -> u8 {
    let others = u64::try_from(256_usize.saturating_sub(NEVER_DRAWN.len())).unwrap_or(1);
    let byte = u8::try_from(drawn.checked_rem(others).unwrap_or(0)).unwrap_or(0);
    NEVER_DRAWN.into_iter().fold(byte, |byte, never| {
        if byte >= never {
            byte.saturating_add(1)
        } else {
            byte
        }
    })
}

/// The most bytes typed in one period that a draw gives: more than a drain takes.
pub const MOST_DRAWN: usize = TYPED + 8;

/// What is typed in each period of a run, from period 1: given, or drawn by a seed. A
/// period past those given has nothing typed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Typed {
    periods: Vec<Vec<u8>>,
}

impl Typed {
    /// Nothing typed in any period.
    pub fn none() -> Typed {
        Typed::default()
    }

    /// `periods`, in order: the first what is typed in period 1, and so on.
    pub fn given(periods: Vec<Vec<u8>>) -> Typed {
        Typed { periods }
    }

    /// What is typed in each of the first `periods` periods, drawn by `seed`: for each, a
    /// count from none to [`MOST_DRAWN`], and that many bytes of any value but the end key,
    /// which a run types only where it is put, by [`Typed::with_end`], and the key that
    /// moves the menu's mark down. The same seed gives the same bytes.
    pub fn drawn(seed: u64, periods: usize) -> Typed {
        let mut n: u64 = 0;
        let mut next = || {
            let drawn = draw::number(seed, n);
            n = n.wrapping_add(1);
            drawn
        };
        let most = u64::try_from(MOST_DRAWN).unwrap_or(u64::MAX);
        let periods = (0..periods)
            .map(|_| {
                let count = next().checked_rem(most.saturating_add(1)).unwrap_or(0);
                (0..count).map(|_| drawable(next())).collect()
            })
            .collect();
        Typed { periods }
    }

    /// This, with the end key typed once more in `period`, after what is typed there; a
    /// period past those given, and those before it, are given with nothing typed.
    pub fn with_end(mut self, period: Tick) -> Typed {
        let Some(at) = usize::try_from(period.get())
            .ok()
            .and_then(|at| at.checked_sub(1))
        else {
            return self;
        };
        if self.periods.len() <= at {
            self.periods.resize(at.saturating_add(1), Vec::new());
        }
        if let Some(typed) = self.periods.get_mut(at) {
            typed.push(END_KEY);
        }
        self
    }

    /// This, with the end key typed alone in every period from `first` through `last`, in
    /// place of what was to be typed there (`records/briefs/138`, decided 6: a run's end is
    /// typed until a send asks it, once where the menu is shown and once more in the next
    /// period where a program was). Nothing else typed there, the bytes held before it are
    /// drained in as few periods as they can be, and two end keys drained in one period, of
    /// which a program's screen takes the first and leaves the second alone, are as few.
    pub fn with_end_alone(mut self, first: Tick, last: Tick) -> Typed {
        for period in (first.get()..=last.get()).map(Tick::new) {
            let Some(at) = usize::try_from(period.get())
                .ok()
                .and_then(|at| at.checked_sub(1))
            else {
                continue;
            };
            if self.periods.len() <= at {
                self.periods.resize(at.saturating_add(1), Vec::new());
            }
            if let Some(typed) = self.periods.get_mut(at) {
                *typed = vec![END_KEY];
            }
        }
        self
    }

    /// This, with a choosing key typed first in period 1, before what is typed there: from
    /// the menu at boot, its mark on the first choice, it chooses the first program
    /// (`records/briefs/138`, decided 8).
    pub fn choosing_first(mut self) -> Typed {
        let [space, ..] = CHOOSE;
        match self.periods.first_mut() {
            Some(first) => first.insert(0, space),
            None => self.periods.push(vec![space]),
        }
        self
    }

    /// This, typed so that the menu's mark is on `exit` from period 1 through `through`
    /// (`records/briefs/144`, "What to build", 3): the key that moves the mark down typed
    /// first in period 1, which moves it from the first choice to `exit`, the menu's two;
    /// and in every period through `through`, the key that moves it up and every choosing
    /// key left out, so nothing typed there moves the mark from `exit` or chooses it. After
    /// `through` the bytes are as they were, so a choosing key there may choose `exit`.
    pub fn marking_exit(mut self, through: Tick) -> Typed {
        let kept = usize::try_from(through.get()).unwrap_or(usize::MAX);
        for typed in self.periods.iter_mut().take(kept) {
            typed.retain(|byte| *byte != UP && !CHOOSE.contains(byte));
        }
        match self.periods.first_mut() {
            Some(first) => first.insert(0, DOWN),
            None => self.periods.push(vec![DOWN]),
        }
        self
    }

    /// What is typed in period `period`: nothing in period 0 and past those given.
    pub fn in_period(&self, period: Tick) -> &[u8] {
        usize::try_from(period.get())
            .ok()
            .and_then(|at| at.checked_sub(1))
            .and_then(|at| self.periods.get(at))
            .map_or(&[], Vec::as_slice)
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

    #[test]
    fn a_drain_takes_from_the_front_no_more_than_sixteen_and_the_rest_stay_in_order() {
        let mut device = Device::new();
        let typed: Vec<u8> = (1..=40).collect();
        device.type_in(&typed[..25]);
        device.type_in(&typed[25..]);
        let mut into = [0; TYPED];
        assert_eq!(device.take(&mut into), 16);
        assert_eq!(into.to_vec(), typed[..16]);
        assert_eq!(device.held(), typed[16..]);
        let mut into = [0; TYPED];
        assert_eq!(device.take(&mut into), 16);
        assert_eq!(into.to_vec(), typed[16..32]);
        let mut into = [0xEE; TYPED];
        assert_eq!(device.take(&mut into), 8);
        assert_eq!(into[..8], typed[32..]);
        assert_eq!(
            into[8..],
            [0xEE; 8],
            "what was not taken into is left as it was"
        );
        assert!(device.held().is_empty());
        let mut into = [0; TYPED];
        assert_eq!(device.take(&mut into), 0);
    }

    #[test]
    fn what_is_typed_is_given_or_drawn_by_a_seed_from_none_to_more_than_a_drain_takes() {
        let given = Typed::given(vec![vec![1, 2], vec![], vec![3]]);
        assert_eq!(given.in_period(Tick::new(1)), [1, 2]);
        assert!(given.in_period(Tick::new(2)).is_empty());
        assert_eq!(given.in_period(Tick::new(3)), [3]);
        assert!(given.in_period(Tick::new(4)).is_empty());
        assert!(given.in_period(Tick::BOOT).is_empty());
        assert!(Typed::none().in_period(Tick::new(1)).is_empty());
        let drawn = Typed::drawn(104, 2000);
        assert_eq!(drawn, Typed::drawn(104, 2000));
        assert_ne!(drawn, Typed::drawn(105, 2000));
        let counts: Vec<usize> = (1..=2000)
            .map(|period| drawn.in_period(Tick::new(period)).len())
            .collect();
        assert!(counts.iter().all(|count| *count <= MOST_DRAWN));
        for count in 0..=MOST_DRAWN {
            assert!(counts.contains(&count), "{count} never drawn");
        }
        let every: Vec<u8> = (1..=2000)
            .flat_map(|period| drawn.in_period(Tick::new(period)).to_vec())
            .collect();
        for byte in [0x00, 0x03, 0x05, 0x7F, 0x80, 0xFF] {
            assert!(every.contains(&byte), "{byte:#x} never drawn");
        }
    }

    /// `records/briefs/114`, decided 4: a draw never gives the end key, so a run's end is
    /// typed only where it is put, once, after what is drawn for that period.
    #[test]
    fn the_end_key_is_never_drawn_and_is_typed_once_where_it_is_put() {
        let drawn = Typed::drawn(114, 2000);
        let every: Vec<u8> = (1..=2000)
            .flat_map(|period| drawn.in_period(Tick::new(period)).to_vec())
            .collect();
        assert!(!every.contains(&END_KEY));
        let ended = Typed::drawn(114, 11).with_end(Tick::new(5));
        for period in (1..=12).map(Tick::new) {
            let mut want = Typed::drawn(114, 11).in_period(period).to_vec();
            if period == Tick::new(5) {
                want.push(END_KEY);
            }
            assert_eq!(ended.in_period(period), want, "{period:?}");
        }
        let past = Typed::drawn(114, 3).with_end(Tick::new(6));
        assert_eq!(past.in_period(Tick::new(6)), [END_KEY]);
        assert!(past.in_period(Tick::new(5)).is_empty());
        assert!(past.in_period(Tick::new(7)).is_empty());
    }

    /// `records/briefs/138`: a draw never moves the menu's mark down, so drawn bytes never
    /// bring it to `exit`, which a choosing key would then choose; it gives every other byte
    /// but the end key, the choosing keys among them.
    #[test]
    fn a_draw_never_gives_the_key_that_moves_the_mark_down_and_gives_every_other_but_the_end() {
        use sos_parts::menu::{CHOOSE, DOWN, UP};
        let drawn = Typed::drawn(138, 4000);
        let every: Vec<u8> = (1..=4000)
            .flat_map(|period| drawn.in_period(Tick::new(period)).to_vec())
            .collect();
        assert!(!every.contains(&DOWN));
        assert!(!every.contains(&END_KEY));
        for byte in (0..=u8::MAX).filter(|byte| ![DOWN, END_KEY].contains(byte)) {
            assert!(every.contains(&byte), "{byte:#x} never drawn");
        }
        assert!(every.contains(&UP));
        assert!(CHOOSE.iter().all(|key| every.contains(key)));
    }

    /// `records/briefs/138`, decided 6: the end key typed alone at a run's end in every
    /// period from the first it is put in through the last, in place of what is drawn there,
    /// so that the bytes held before it are drained in as few periods as they can be; and a
    /// choosing key typed first in period 1, before what is drawn there.
    #[test]
    fn the_end_key_is_typed_alone_in_every_period_from_the_first_through_the_last_and_a_choosing_key_first(
    ) {
        let ended = Typed::drawn(138, 11).with_end_alone(Tick::new(5), Tick::new(8));
        for period in (1..=12).map(Tick::new) {
            let want = if (5..=8).contains(&period.get()) {
                vec![END_KEY]
            } else {
                Typed::drawn(138, 11).in_period(period).to_vec()
            };
            assert_eq!(ended.in_period(period), want, "{period:?}");
        }
        assert!((1..=4).any(|period| !ended.in_period(Tick::new(period)).is_empty()));
        assert!((5..=8).all(|period| !Typed::drawn(138, 11)
            .in_period(Tick::new(period))
            .is_empty()));
        let past = Typed::drawn(138, 3).with_end_alone(Tick::new(5), Tick::new(6));
        assert!(past.in_period(Tick::new(4)).is_empty());
        assert_eq!(past.in_period(Tick::new(5)), [END_KEY]);
        assert_eq!(past.in_period(Tick::new(6)), [END_KEY]);
        assert!(past.in_period(Tick::new(7)).is_empty());
        let chosen = Typed::drawn(138, 3).choosing_first();
        let mut want = vec![b' '];
        want.extend_from_slice(Typed::drawn(138, 3).in_period(Tick::new(1)));
        assert_eq!(chosen.in_period(Tick::new(1)), want);
        for period in (2..=4).map(Tick::new) {
            let drawn = Typed::drawn(138, 3);
            assert_eq!(chosen.in_period(period), drawn.in_period(period));
        }
        assert_eq!(
            Typed::none().choosing_first().in_period(Tick::new(1)),
            [b' ']
        );
    }
}
