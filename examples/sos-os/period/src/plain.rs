//! A plain store for the crate's tests: memory as one array cut by the map, the writes made
//! in order, a count after which it refuses every write, a name it can be made to misread,
//! a name whose two copies it can be made to give as differing, and a name whose bytes
//! another writer changes once it has been copied out. It counts what is asked
//! of it to read, and notes the length of each. Its way in answers what it is told, a count
//! and sixteen bytes it writes whatever the count, and counts how often it was asked. It is
//! test code and no part of the crate:
//! `period` itself holds no limit, no way to refuse, no way to misread and no way to make a
//! thing not there.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use crate::{run_entry, schedule, Copying, End, Fault, Period, Piece, Ran, Seen, Store, Writing};
use core::cell::Cell;
use sos_parts::input::TYPED;
use sos_parts::layout::Packed;
use sos_parts::map::{Name, Writer, MAP_LEN};
use sos_types::{Phase, Tick};

/// How many writes the store lists. No entry of this scope makes more.
const LOG: usize = 32;

/// Why the plain store stopped an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stop {
    /// A fault of `period`'s.
    Fault(Fault),
    /// A place outside the memory, or bytes not of a place's length.
    Place(Name),
    /// The store refused the write.
    Refused,
}

impl From<Fault> for Stop {
    fn from(fault: Fault) -> Stop {
        Stop::Fault(fault)
    }
}

/// How the plain store misreads a name it is made to misread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Misread {
    /// One byte too few.
    Short,
    /// One byte too many: the place's bytes and the first byte after it.
    Long,
}

/// How a read was asked of the plain store: a word read once, a copy out made twice, or a
/// comparison where two things lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Asked {
    /// A word read once, of this name.
    Word(Name),
    /// A copy out made twice, of this name, at this length.
    Twice(Name, usize),
    /// A comparison of these two names.
    Equal(Name, Name),
}

/// Memory, the writes made in order, and the count of writes after which it refuses. Two
/// are equal where all but their counts of reads are: reading changes no memory.
#[derive(Clone, Debug)]
pub(crate) struct Plain {
    memory: [u8; MAP_LEN],
    log: [Option<(Writer, Name)>; LOG],
    made: usize,
    refuse_after: Option<usize>,
    tried: usize,
    misread: Option<(Name, Misread)>,
    not_there: Option<Name>,
    then: Option<Then>,
    copied: Cell<bool>,
    asked: Cell<usize>,
    last: Cell<Option<Asked>>,
    answer: (usize, [u8; TYPED]),
    ins: usize,
    watch: Option<fn(Name) -> bool>,
    watched: Cell<usize>,
}

/// What the plain store's way in answers unless told otherwise: none, and bytes no drain may
/// keep in all sixteen places.
const NO_ANSWER: (usize, [u8; TYPED]) = (0, [0xEE; TYPED]);

/// Bytes another writer stores at a name once the store has copied it out the first time:
/// the name, and the bytes, as many of the room's as the name's place is long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Then {
    name: Name,
    room: [u8; 128],
    length: usize,
}

impl PartialEq for Plain {
    fn eq(&self, other: &Plain) -> bool {
        (
            &self.memory,
            &self.log,
            self.made,
            self.refuse_after,
            self.tried,
            self.misread,
            self.not_there,
            self.then,
        ) == (
            &other.memory,
            &other.log,
            other.made,
            other.refuse_after,
            other.tried,
            other.misread,
            other.not_there,
            other.then,
        )
    }
}

impl Eq for Plain {}

impl Plain {
    /// Memory with every byte zero.
    pub(crate) fn zero() -> Plain {
        Plain {
            memory: [0; MAP_LEN],
            log: [None; LOG],
            made: 0,
            refuse_after: None,
            tried: 0,
            misread: None,
            not_there: None,
            then: None,
            copied: Cell::new(false),
            asked: Cell::new(0),
            last: Cell::new(None),
            answer: NO_ANSWER,
            ins: 0,
            watch: None,
            watched: Cell::new(0),
        }
    }

    /// The same store, counting from none every read asked of a name `watch` is true of.
    pub(crate) fn watching(&self, watch: fn(Name) -> bool) -> Plain {
        Plain {
            watch: Some(watch),
            watched: Cell::new(0),
            ..self.clone()
        }
    }

    /// How many reads were asked of a name it watches since it was made to watch.
    pub(crate) fn watched(&self) -> usize {
        self.watched.get()
    }

    /// The same store, whose way in answers `count` and writes `bytes` into all sixteen
    /// places it is handed, whatever the count, from now on.
    pub(crate) fn answering(&self, count: usize, bytes: [u8; TYPED]) -> Plain {
        Plain {
            answer: (count, bytes),
            ..self.clone()
        }
    }

    /// How many times the way in was asked.
    pub(crate) const fn ins(&self) -> usize {
        self.ins
    }

    /// The same memory, with no writes listed, giving one byte too few whenever `name` is
    /// read.
    pub(crate) fn misreading(&self, name: Name) -> Plain {
        Plain {
            misread: Some((name, Misread::Short)),
            ..self.refusing_after(None)
        }
    }

    /// The same memory, with no writes listed, giving one byte too many whenever `name` is
    /// read: its place's bytes and the first byte after it.
    pub(crate) fn overreading(&self, name: Name) -> Plain {
        Plain {
            misread: Some((name, Misread::Long)),
            ..self.refusing_after(None)
        }
    }

    /// The same memory, with no writes listed, whose two copies of `name` always differ.
    pub(crate) fn not_there(&self, name: Name) -> Plain {
        Plain {
            not_there: Some(name),
            ..self.refusing_after(None)
        }
    }

    /// The same memory, with no writes listed, whose bytes at `name` another writer changes
    /// to `bytes` once the store has copied `name` out the first time: every read after
    /// gives `bytes`.
    pub(crate) fn changing_after_first_copy(&self, name: Name, bytes: &[u8]) -> Plain {
        let mut room = [0; 128];
        room[..bytes.len()].copy_from_slice(bytes);
        Plain {
            then: Some(Then {
                name,
                room,
                length: bytes.len(),
            }),
            ..self.refusing_after(None)
        }
    }

    /// The same memory, with no writes listed, refusing every write after `count` more.
    pub(crate) fn refusing_after(&self, count: Option<usize>) -> Plain {
        Plain {
            memory: self.memory,
            log: [None; LOG],
            made: 0,
            refuse_after: count,
            tried: 0,
            misread: None,
            not_there: None,
            then: None,
            copied: Cell::new(false),
            asked: Cell::new(0),
            last: Cell::new(None),
            answer: NO_ANSWER,
            ins: 0,
            watch: None,
            watched: Cell::new(0),
        }
    }

    /// How many reads were asked of the store since it was made.
    pub(crate) fn asked(&self) -> usize {
        self.asked.get()
    }

    /// The last read asked of the store, if any.
    pub(crate) fn last_asked(&self) -> Option<Asked> {
        self.last.get()
    }

    /// Counts and notes `asked`.
    fn ask(&self, asked: Asked) {
        self.asked.set(self.asked.get() + 1);
        self.last.set(Some(asked));
        let names = match asked {
            Asked::Word(name) | Asked::Twice(name, _) => [Some(name), None],
            Asked::Equal(a, b) => [Some(a), Some(b)],
        };
        if let Some(watch) = self.watch {
            let seen = names.into_iter().flatten().filter(|name| watch(*name));
            self.watched.set(self.watched.get() + seen.count());
        }
    }

    /// Puts `bytes` at `name` with no writer, as boot or a test's hand would.
    pub(crate) fn put(&mut self, name: Name, bytes: &[u8]) {
        let place = name.place();
        self.memory[place.offset()..place.end()].copy_from_slice(bytes);
    }

    /// Every write made, in order: who wrote, and where.
    pub(crate) fn writes(&self) -> impl Iterator<Item = (Writer, Name)> + '_ {
        self.log.iter().take(self.made).map(|write| write.unwrap())
    }

    /// Memory as [`crate::at_boot`] fills it, name by name.
    pub(crate) fn boot() -> Plain {
        let mut store = Plain::zero();
        for name in Name::all() {
            let place = name.place();
            crate::at_boot(name, &mut store.memory[place.offset()..place.end()]).unwrap();
        }
        store
    }

    /// The memory, to compare.
    pub(crate) const fn memory(&self) -> &[u8; MAP_LEN] {
        &self.memory
    }

    /// How many writes were asked of the store, made or refused.
    pub(crate) const fn tried(&self) -> usize {
        self.tried
    }

    /// Writes `bytes` at `name` as `by`, as a write or a copy asks: one more tried, then
    /// refused past the count, then made and listed.
    fn make(&mut self, by: Writer, name: Name, bytes: &[u8]) -> Result<(), Stop> {
        self.tried += 1;
        if Some(self.made) == self.refuse_after {
            return Err(Stop::Refused);
        }
        let place = name.place();
        let target = self
            .memory
            .get_mut(place.offset()..place.end())
            .ok_or(Stop::Place(name))?;
        if target.len() != bytes.len() {
            return Err(Stop::Place(name));
        }
        target.copy_from_slice(bytes);
        self.log[self.made] = Some((by, name));
        self.made += 1;
        Ok(())
    }
}

impl Plain {
    /// The bytes at `name`, as the store holds them, misread where it is made to, and as
    /// another writer changed them once copied out where it is made to: what the tests
    /// compare, and what the store copies out.
    pub(crate) fn read(&self, name: Name) -> Result<&[u8], Stop> {
        if let Some(then) = &self.then {
            if then.name == name && self.copied.get() {
                return Ok(&then.room[..then.length]);
            }
        }
        let place = name.place();
        let end = match self.misread {
            Some((misread, Misread::Short)) if misread == name => place.end() - 1,
            Some((misread, Misread::Long)) if misread == name => place.end() + 1,
            _ => place.end(),
        };
        self.memory
            .get(place.offset()..end)
            .ok_or(Stop::Place(name))
    }
}

impl Store for Plain {
    type Stop = Stop;
    type Layout = Packed;

    fn word(&self, name: Name) -> Result<[u8; 8], Stop> {
        self.ask(Asked::Word(name));
        self.read(name)?.try_into().map_err(|_| Stop::Place(name))
    }

    fn twice(&self, name: Name, into: &mut [u8]) -> Result<Seen, Stop> {
        self.ask(Asked::Twice(name, into.len()));
        let held = self.read(name)?;
        if held.len() != into.len() {
            return Err(Stop::Place(name));
        }
        into.copy_from_slice(held);
        if self.then.is_some_and(|then| then.name == name) {
            self.copied.set(true);
        }
        Ok(if self.not_there == Some(name) {
            Seen::NotThere
        } else {
            Seen::There
        })
    }

    /// Compares the two as the store holds them, each held to its place's length: a place
    /// held at another length is refused, as a store that compares where things lie
    /// refuses two of two lengths.
    fn equal(&self, a: Name, b: Name) -> Result<bool, Stop> {
        self.ask(Asked::Equal(a, b));
        let held = |name: Name| {
            let bytes = self.read(name)?;
            if bytes.len() == name.place().length() {
                Ok(bytes)
            } else {
                Err(Stop::Place(name))
            }
        };
        Ok(held(a)? == held(b)?)
    }

    fn write(&mut self, writing: Writing<'_>) -> Result<(), Stop> {
        self.make(writing.by(), writing.name(), writing.bytes())
    }

    /// A copy, in this test store, is the source's bytes taken and written as a write is.
    fn copy(&mut self, copying: Copying) -> Result<(), Stop> {
        let mut held = [0; 128];
        let source = self.read(copying.from())?;
        let held = &mut held[..source.len()];
        held.copy_from_slice(source);
        self.make(copying.by(), copying.to(), held)
    }

    /// The way in writes its sixteen bytes, whatever its count, and answers its count.
    fn way_in(&mut self, into: &mut [u8; TYPED]) -> Result<usize, Stop> {
        self.ins += 1;
        let (count, bytes) = self.answer;
        *into = bytes;
        Ok(count)
    }
}

/// Runs `entry` over a copy of `before` whole, then over copies that refuse every write
/// after each count from none to one short of the whole: each must stop at the refusal,
/// having made exactly the whole run's first so many writes, and ask the store for no
/// further write.
pub(crate) fn refused_at_every_count(
    before: &Plain,
    entry: impl Fn(&mut Plain) -> Result<(), Stop>,
) -> usize {
    let mut whole = before.refusing_after(None);
    assert_eq!(entry(&mut whole), Ok(()));
    let all = whole.made;
    for count in 0..all {
        let mut cut = before.refusing_after(Some(count));
        assert_eq!(entry(&mut cut), Err(Stop::Refused), "{count}");
        assert!(cut.writes().eq(whole.writes().take(count)), "{count}");
        assert_eq!(cut.tried(), count + 1, "{count}");
    }
    all
}

/// How `piece` ended, given what running it gave back, as a result: the piece that
/// follows it in its entry if the entry goes on, or what stopped it.
pub(crate) fn ended(piece: Piece, ran: Ran<Stop>) -> Result<Option<Piece>, Stop> {
    match ran.end {
        End::GoesOn => Ok(piece.next()),
        End::Ends => Ok(None),
        End::Stopped(stop) => Err(stop),
    }
}

/// Period `period`, which runs.
pub(crate) fn now(period: u64) -> Period {
    Period::new(Tick::new(period)).unwrap()
}

/// A store booted and run whole, entry by entry, through `periods` clean periods, then
/// through every entry of the next period whose phase is before `phase`. Its list of
/// writes is empty.
pub(crate) fn at(periods: u64, phase: Phase) -> Plain {
    let mut store = Plain::boot();
    for period in 1..=periods + 1 {
        for entry in schedule() {
            if period <= periods || entry.phase() < phase {
                // The store lists the writes of one entry at a time.
                store = store.refusing_after(None);
                run_entry(&mut store, now(period), entry).unwrap();
            }
        }
    }
    store.refusing_after(None)
}
