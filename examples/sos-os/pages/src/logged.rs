//! Memory laid out as the pages over `write`'s double of the machine, for this crate's tests
//! alone: every load, store and request for order the routines of `write` ask, kept in
//! order for each stretch, and another writer's stores landed between any two of them.
//! `harts.md`, "Order is asked of the machine, of the writer and of the reader" and "A copy
//! out of more than one word is made twice, and the two must agree".
//!
//! [`Logged`] is reached through [`Pages`] as the machine's memory is, so a test runs
//! [`put`](crate::pages::put), the store over the pages and `period`'s pieces over it
//! unchanged, and sees what the machine is asked: where order is asked of each write, and
//! what a piece makes of a store that lands between the two copies of a thing it reads.
//! On the host order cannot fail, so this holds where it is asked, not that the machine
//! keeps it.

extern crate alloc;

use crate::apart::Apart;
use crate::fake::Kept;
use crate::pages::{Key, Lying, Pages, Stretches};
use crate::place::{Each, Place, Stretch};
use alloc::vec::Vec;
use sos_write::double::{Asked, Double, Landing, When};
use sos_write::Shared;

/// Memory laid out as the pages, each stretch the tests' double of the machine.
pub(crate) struct Logged {
    /// Each stretch's double.
    doubles: Each<Double>,
}

impl Logged {
    /// The same bytes as `kept`, with nothing asked yet and nothing to land.
    pub(crate) fn of(kept: &Kept) -> Logged {
        Logged {
            doubles: Each::from_fn(|stretch| Double::of(&kept.stretch(stretch))),
        }
    }

    /// The double of `stretch`.
    pub(crate) fn double(&self, stretch: Stretch) -> &Double {
        self.doubles.get(stretch)
    }

    /// Forgets what was asked of every stretch so far.
    pub(crate) fn forget(&self) {
        for stretch in Stretch::ALL {
            self.double(stretch).forget();
        }
    }

    /// What the writes asked of `stretch`, in order: its stores, and every request for order
    /// but those just after a load, which a copy out made twice asks between its copies.
    pub(crate) fn writes(&self, stretch: Stretch) -> Vec<Asked> {
        let asked = self.double(stretch).asked();
        let before = core::iter::once(None).chain(asked.iter().copied().map(Some));
        asked
            .iter()
            .copied()
            .zip(before)
            .filter(|(asked, before)| match asked {
                Asked::Load(..) => false,
                Asked::Store(..) => true,
                Asked::Order => !matches!(before, Some(Asked::Load(..))),
            })
            .map(|(asked, _)| asked)
            .collect()
    }

    /// Has another writer store `bytes` at `place`'s first bytes between the two copies the
    /// next copy out made twice of `place` makes.
    pub(crate) fn between_copies(&self, place: Place, bytes: &[u8]) {
        let (at, end) = place.span();
        let stretch = place.stretch();
        assert!(stretch.is_some(), "{place:?}");
        if let Some(stretch) = stretch {
            self.double(stretch).to_land(Landing {
                when: When::BetweenCopiesOf {
                    at,
                    length: end.saturating_sub(at),
                },
                at,
                bytes: bytes.to_vec(),
            });
        }
    }

    /// The pages, as `write` reaches them: each stretch's double, by the stretch.
    fn stretches(&self) -> Option<Stretches<'_>> {
        Stretches::of(|stretch| Some(Shared::recorded(self.double(stretch))))
    }
}

impl Pages for Logged {
    fn read(&self, place: Place) -> Option<Lying<'_>> {
        self.stretches()?.lying(place)
    }

    fn place(&mut self, place: Place, _: Key) -> Option<Lying<'_>> {
        self.stretches()?.lying(place)
    }

    fn pair(&mut self, apart: Apart, _: Key) -> Option<(Lying<'_>, Lying<'_>)> {
        let pages = self.stretches()?;
        Some((pages.lying(apart.from())?, pages.lying(apart.to())?))
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
