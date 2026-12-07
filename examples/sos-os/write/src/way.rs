//! Which machine a [`Shared`] reaches its pages by. `harts.md`, "No reference into the
//! pages".
//!
//! In every build for the machine, and in any build without the tests or the feature
//! `host`, a `Shared`'s way is the machine's own loads and stores, [`Atomic`], and nothing
//! else: the type is that one, so no other way can be made or handed to it. In the tests on
//! the host it is also the tests' double of the machine, `double::Double`, which keeps
//! every load, store and request for order and lets another writer's stores land between
//! any two: so a test of `pages` or of `period`'s pieces over the pages runs the routines of
//! this crate over memory that records what they ask, as they run over the machine's.
//!
//! [`Shared`]: crate::Shared

use crate::machine::Atomic;

/// A `Shared`'s way to its pages: the machine's own, and in a build for the machine the
/// only one.
#[cfg(not(any(test, feature = "host")))]
pub(crate) type Way<'m> = Atomic;

#[cfg(any(test, feature = "host"))]
pub(crate) use host::Way;

/// The way of the machine's own loads and stores, `atomic`.
#[cfg(not(any(test, feature = "host")))]
pub(crate) const fn machine<'m>(atomic: Atomic) -> Way<'m> {
    atomic
}

/// The way of the machine's own loads and stores, `atomic`.
#[cfg(any(test, feature = "host"))]
pub(crate) const fn machine<'m>(atomic: Atomic) -> Way<'m> {
    Way::Machine(atomic)
}

#[cfg(any(test, feature = "host"))]
mod host {
    use crate::double::Double;
    use crate::machine::{Atomic, Machine};

    /// A `Shared`'s way to its pages, in the tests on the host: the machine's own loads and
    /// stores, over memory the host owns as atomic words, or the tests' double.
    #[derive(Clone, Copy)]
    pub(crate) enum Way<'m> {
        /// The machine's loads and stores.
        Machine(Atomic),
        /// The tests' double, which keeps what it is asked.
        Double(&'m Double),
    }

    impl Way<'_> {
        /// The address of the byte `at` from the first, as a number, to compare with
        /// another place's.
        pub(crate) fn address(&self, at: usize) -> usize {
            match self {
                Way::Machine(atomic) => atomic.address(at),
                Way::Double(double) => double.address(at),
            }
        }
    }

    impl Machine for Way<'_> {
        #[inline(always)]
        fn load(&self, at: usize) -> u64 {
            match self {
                Way::Machine(atomic) => atomic.load(at),
                Way::Double(double) => double.load(at),
            }
        }

        #[inline(always)]
        fn load_byte(&self, at: usize) -> u8 {
            match self {
                Way::Machine(atomic) => atomic.load_byte(at),
                Way::Double(double) => double.load_byte(at),
            }
        }

        #[inline(always)]
        fn store(&self, at: usize, value: u64) {
            match self {
                Way::Machine(atomic) => atomic.store(at, value),
                Way::Double(double) => double.store(at, value),
            }
        }

        #[inline(always)]
        fn store_byte(&self, at: usize, value: u8) {
            match self {
                Way::Machine(atomic) => atomic.store_byte(at, value),
                Way::Double(double) => double.store_byte(at, value),
            }
        }

        #[inline(always)]
        fn order(&self) {
            match self {
                Way::Machine(atomic) => atomic.order(),
                Way::Double(double) => double.order(),
            }
        }
    }
}
