//! The tests' double of the machine: memory whose bytes another writer can change between
//! any two of a routine's loads and stores, and that keeps, in order, every load, store and
//! request for order it is asked for. Built for the tests on the host alone: this crate's,
//! and, with the feature `host`, which only a `[dev-dependencies]` entry turns on, other
//! crates' tests, which reach it through [`Shared::recorded`] exactly as they reach the
//! machine's memory through `Shared`. No build for the machine has it.
//!
//! On the host order cannot fail, so what it holds is the logic of the routines and of
//! their callers, and where they ask for order: not that the machine keeps it.
//!
//! [`Shared::recorded`]: crate::Shared::recorded

extern crate alloc;

use crate::machine::Machine;
use crate::WORD;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::RefCell;

/// One thing a routine asked of the machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    /// A load of so many bytes, a word or one, at an offset.
    Load(usize, usize),
    /// A store of so many bytes, a word or one, at an offset.
    Store(usize, usize),
    /// A request for order.
    Order,
}

/// When a store of another writer lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// Just after the routines' so many asks: before any, for none.
    After(usize),
    /// Just after the first request for order that follows a load inside the place at
    /// `at`, `length` bytes: in a copy out made twice of that place, between the two
    /// copies, which is the only routine that asks for order just after a load.
    BetweenCopiesOf {
        /// The place's first byte.
        at: usize,
        /// How many bytes it has.
        length: usize,
    },
}

/// A store another writer makes: when it lands, where, and what it stores there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Landing {
    /// When it lands.
    pub when: When,
    /// Where it lands.
    pub at: usize,
    /// What it stores there.
    pub bytes: Vec<u8>,
}

/// Memory, what was asked of it, and the stores of another writer still to land.
pub struct Double {
    bytes: RefCell<Vec<u8>>,
    asked: RefCell<Vec<Asked>>,
    landings: RefCell<Vec<Landing>>,
}

impl Double {
    /// Memory of `bytes`, with nothing asked and nothing to land.
    pub fn of(bytes: &[u8]) -> Double {
        Double {
            bytes: RefCell::new(bytes.to_vec()),
            asked: RefCell::new(Vec::new()),
            landings: RefCell::new(Vec::new()),
        }
    }

    /// Memory of `length` bytes, every one `byte`.
    pub fn filled(length: usize, byte: u8) -> Double {
        Double::of(&vec![byte; length])
    }

    /// The same, with `landings` to land, each when it says.
    pub fn landing(self, landings: Vec<Landing>) -> Double {
        *self.landings.borrow_mut() = landings;
        self
    }

    /// Adds `landing` to the stores still to land.
    pub fn to_land(&self, landing: Landing) {
        self.landings.borrow_mut().push(landing);
    }

    /// How many bytes the memory has.
    pub fn length(&self) -> usize {
        self.bytes.borrow().len()
    }

    /// The memory as it is now.
    pub fn bytes(&self) -> Vec<u8> {
        self.bytes.borrow().clone()
    }

    /// Everything asked, in order.
    pub fn asked(&self) -> Vec<Asked> {
        self.asked.borrow().clone()
    }

    /// Forgets everything asked so far, so that what is asked next is seen alone.
    pub fn forget(&self) {
        self.asked.borrow_mut().clear();
    }

    /// The address of the byte `at` from the first, as a number: where it lies, to compare
    /// with another place's, and never to reach it by.
    pub(crate) fn address(&self, at: usize) -> usize {
        self.bytes.borrow().as_ptr().addr().wrapping_add(at)
    }

    /// Copies the bytes at `at` into `into`. `Shared` never asks past the memory; a test
    /// that does is stopped here.
    fn read_into(&self, at: usize, into: &mut [u8]) {
        let bytes = self.bytes.borrow();
        let held = at
            .checked_add(into.len())
            .and_then(|end| bytes.get(at..end));
        assert!(held.is_some(), "a load past the double's memory at {at}");
        if let Some(held) = held {
            into.copy_from_slice(held);
        }
    }

    /// Stores `from` at `at`. `Shared` never asks past the memory; a test that does is
    /// stopped here.
    fn write_from(&self, at: usize, from: &[u8]) {
        let mut bytes = self.bytes.borrow_mut();
        let held = at
            .checked_add(from.len())
            .and_then(|end| bytes.get_mut(at..end));
        assert!(held.is_some(), "a store past the double's memory at {at}");
        if let Some(held) = held {
            held.copy_from_slice(from);
        }
    }

    /// Lands every store still to land for which `due` says so, and keeps the others.
    fn land(&self, due: impl Fn(&When) -> bool) {
        let landing: Vec<Landing> = {
            let mut landings = self.landings.borrow_mut();
            let (now, later) = landings.drain(..).partition(|landing| due(&landing.when));
            *landings = later;
            now
        };
        for one in landing {
            self.write_from(one.at, &one.bytes);
        }
    }

    /// Notes `ask`, then lands every store of the other writer due after it: those due
    /// after this many asks, and, for a request for order that follows a load, those due
    /// between two copies of a place that load was inside.
    fn note(&self, ask: Asked) {
        let last = self.asked.borrow().last().copied();
        self.asked.borrow_mut().push(ask);
        let count = self.asked.borrow().len();
        let loaded = match (last, ask) {
            (Some(Asked::Load(at, _)), Asked::Order) => Some(at),
            _ => None,
        };
        self.land(|when| match *when {
            When::After(after) => after == count,
            When::BetweenCopiesOf { at, length } => loaded
                .and_then(|loaded| loaded.checked_sub(at))
                .is_some_and(|into| into < length),
        });
    }

    /// Lands every store of the other writer due before anything is asked.
    pub fn begin(&self) {
        self.land(|when| *when == When::After(0));
    }
}

impl Machine for Double {
    fn load(&self, at: usize) -> u64 {
        let mut word = [0; WORD];
        self.read_into(at, &mut word);
        self.note(Asked::Load(at, WORD));
        u64::from_ne_bytes(word)
    }

    fn load_byte(&self, at: usize) -> u8 {
        let mut byte = [0];
        self.read_into(at, &mut byte);
        self.note(Asked::Load(at, 1));
        let [byte] = byte;
        byte
    }

    fn store(&self, at: usize, value: u64) {
        self.write_from(at, &value.to_ne_bytes());
        self.note(Asked::Store(at, WORD));
    }

    fn store_byte(&self, at: usize, value: u8) {
        self.write_from(at, &[value]);
        self.note(Asked::Store(at, 1));
    }

    fn order(&self) {
        self.note(Asked::Order);
    }
}
