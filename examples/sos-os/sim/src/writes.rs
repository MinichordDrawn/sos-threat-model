//! The simulator's store, which every piece of an entry runs over. `protocol.md`,
//! "Everything that is stored"; `design.md`, "How it is built and tested".
//!
//! Every write reaches it from `period`'s one write, which has held the writer to the
//! place's one writer in the piece's phase and the bytes to the place's length, and every
//! copy from `period`'s one copy, held the same way. The simulator's layout is the packed
//! run of `parts`' map, in which every name is its few bytes, so a copy is the source's
//! bytes taken and written as a write of them is, and counted, listed and told as one. The
//! store adds what the simulator keeps for testing and nothing the kernel will have.
//!
//! It counts the entry's writes against its limit, so an entry ended early has made the
//! first so many of its writes and no more, and it gives the limit back when the entry is
//! done, as a [`Counted`], which nothing else makes: so the limit an outcome or a note keeps
//! is the one the entry ran under (`records/briefs/120`, item 1); it lists every write with the bytes before and
//! after; and it lands a hand asked for with the entry right after the write that makes the
//! hand's count, so nothing of the entry can come between. And it runs a look or a doing as
//! told, by being the store: a look's answers are put in place of each answer the look
//! writes, or dropped, and a step's write of its stage is given the told bytes. `period`
//! knows nothing of it.
//!
//! Its way in is the machine's device: the drain's one ask takes from the device's front
//! what it asks for and the device holds, and is no write, so it is not counted against
//! the limit. A drain ended early after its ask has taken what it took.

use crate::device::Device;
use crate::hand::{Hand, Handed};
use crate::landing::Landing;
use crate::memory::Memory;
use crate::outcome::{Limit, Write};
use crate::{Fault, Piece};
use sos_parts::input::TYPED;
use sos_parts::layout::Packed;
use sos_parts::map::{Name, Writer};
use sos_parts::screen::row::Row;
use sos_period::{Copying, Leaving, Seen, Store, WayOut, Writing};
use sos_types::{First, Seat, Second, Tick, Verdict, ANSWER_LEN, HARTS};

/// Why an entry stopped before its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stop {
    /// Its limit of writes was reached with a write still to make.
    Limit,
    /// A fault: it makes no further write.
    Fault(Fault),
}

impl From<Fault> for Stop {
    fn from(fault: Fault) -> Stop {
        Stop::Fault(fault)
    }
}

/// A fault `period` finds is the simulator's fault of the same name.
impl From<sos_period::Fault> for Stop {
    fn from(fault: sos_period::Fault) -> Stop {
        Stop::Fault(crate::fault::from_period(fault))
    }
}

/// The limit an entry was run with, as the store that held the entry's writes and rows to
/// it gives it back. Only [`Writes::finish`] makes one, of the very limit the store counted
/// against, so the outcome of an entry and the note of a send keep the limit the entry ran
/// under and no other: a second limit cannot be said in its place
/// (`records/briefs/116-handback.md`, break A3). Its field is private to the store:
///
/// ```compile_fail,E0451
/// let said = sos_sim::Counted { limit: sos_sim::Limit::Whole };
/// ```
///
/// and its twin, the limit given back by an entry run under it, builds and runs:
///
/// ```
/// use sos_sim::{Entry, Limit, Machine};
/// let mut machine = Machine::boot().unwrap();
/// machine.tick().unwrap();
/// let given = machine.run(Entry::Send, Limit::Writes(2)).limit;
/// assert_eq!(given.get(), Limit::Writes(2));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counted {
    limit: Limit,
}

impl Counted {
    /// The limit the entry was run with.
    pub const fn get(self) -> Limit {
        self.limit
    }

    /// A limit kept as if an entry had been run with it: for the judge's tests alone, which
    /// put a send's limit by hand to see the judge hold the send to it.
    #[cfg(test)]
    pub(crate) const fn by_hand(limit: Limit) -> Counted {
        Counted { limit }
    }
}

/// What a send handed to the simulator's keeping: every row, in order, and every leaving,
/// each as how many rows came before it; and the limit the store counted them against.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Kept {
    /// The limit the entry was run with, which every row and leaving counted against.
    pub(crate) limit: Counted,
    /// Every row, in order.
    pub(crate) sent: Vec<Row>,
    /// Every leaving, as how many rows came before it.
    pub(crate) leaving: Vec<usize>,
}

/// What the store puts in place of what a piece writes, when an entry is run as told.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Telling<'t> {
    /// Nothing: every write is as the piece makes it.
    Nothing,
    /// The answers of the observer in `seat` at a look, `second` or the first, in period
    /// `now`: for each hart, in hart order, the told verdict, or `None` for no answer.
    Answers {
        /// The observer.
        seat: Seat,
        /// Whether the look is the second.
        second: bool,
        /// The period the answers are made in.
        now: Tick,
        /// What it answers each hart.
        answers: [Option<Verdict>; HARTS],
    },
    /// The bytes a step's write of its stage leaves, whatever their length.
    Stage(&'t [u8]),
}

/// The writes of one entry: memory, its limit and what is left of it, every write made
/// so far, a hand asked for with it until it lands, a change to land in one of its user
/// pieces until it lands, and what it is told.
#[derive(Debug)]
pub(crate) struct Writes<'m> {
    memory: &'m mut Memory,
    device: &'m mut Device,
    limit: Limit,
    left: Option<usize>,
    made: Vec<Write>,
    sent: Vec<Row>,
    leaving: Vec<usize>,
    hand: Option<Hand>,
    handed: Handed,
    landing: Option<Landing>,
    landed: Handed,
    telling: Telling<'m>,
}

/// What became of a hand or a landing asked for: not landed yet, or not asked.
fn asked<T>(asked: &Option<T>) -> Handed {
    match asked {
        Some(_) => Handed::NotLanded,
        None => Handed::NotAsked,
    }
}

impl<'m> Writes<'m> {
    /// The writes of one entry over `memory`, with the way in to `device`, which may make
    /// `limit` of them, with `hand` to land at its count, `landing` to land in its piece
    /// once the comparison lets it in, told `telling`.
    pub(crate) fn new(
        memory: &'m mut Memory,
        device: &'m mut Device,
        limit: Limit,
        hand: Option<Hand>,
        landing: Option<Landing>,
        telling: Telling<'m>,
    ) -> Writes<'m> {
        let left = match limit {
            Limit::Whole => None,
            Limit::Writes(count) => Some(count),
        };
        Writes {
            memory,
            device,
            limit,
            left,
            made: Vec::new(),
            sent: Vec::new(),
            leaving: Vec::new(),
            handed: asked(&hand),
            hand,
            landed: asked(&landing),
            landing,
            telling,
        }
    }

    /// Lands the landing if it waits on `piece`, which the comparison has just let in, and
    /// only then. Called between the comparison and the piece, so nothing of the piece
    /// comes before it. It is put with no writer check, is not listed among the writes, is
    /// not counted against the limit, and lands once.
    pub(crate) fn entered(&mut self, piece: Piece) -> Result<(), Stop> {
        let Some(landing) = self.landing.take_if(|landing| landing.piece() == piece) else {
            return Ok(());
        };
        let change = landing.change();
        let name = change.name();
        let after = change.applied(self.memory.read(name)?);
        let before = self.memory.put(name, &after)?;
        self.landed = Handed::Landed {
            name,
            before,
            after,
        };
        Ok(())
    }

    /// Lands a hand due before any write. Called once, before the entry reads anything.
    pub(crate) fn start(&mut self) -> Result<(), Stop> {
        self.land()
    }

    /// Lands the hand if its count of writes has been made, and only then. It is put with
    /// no writer check, is not listed among the writes and is not counted against the
    /// limit. It lands once.
    fn land(&mut self) -> Result<(), Stop> {
        let due = self
            .hand
            .as_ref()
            .is_some_and(|hand| hand.after() == self.made.len());
        let Some(hand) = self.hand.take_if(|_| due) else {
            return Ok(());
        };
        let before = self.memory.put(hand.name(), hand.bytes())?;
        self.handed = Handed::Landed {
            name: hand.name(),
            before,
            after: hand.bytes().to_vec(),
        };
        Ok(())
    }

    /// Memory, as it is: what the simulator reads for its own notes.
    pub(crate) fn memory(&self) -> &Memory {
        self.memory
    }

    /// Every write made, in order.
    #[cfg(test)]
    pub(crate) fn made(self) -> Vec<Write> {
        self.made
    }

    /// Every write made, in order, what became of the hand, what became of the landing, and
    /// what was sent, with the limit it was all counted against: the one maker of a
    /// [`Counted`].
    pub(crate) fn finish(self) -> (Vec<Write>, Handed, Handed, Kept) {
        let kept = Kept {
            limit: Counted { limit: self.limit },
            sent: self.sent,
            leaving: self.leaving,
        };
        (self.made, self.handed, self.landed, kept)
    }

    /// What is told in place of `bytes`, written as `by` at `name`: the told answer, or
    /// `None` where the look is told to give that hart no answer; the told stage; or the
    /// bytes themselves.
    fn told<'b>(&self, by: Writer, name: Name, bytes: &'b [u8]) -> Told<'b>
    where
        'm: 'b,
    {
        match (self.telling, name, by) {
            (
                Telling::Answers {
                    seat,
                    second,
                    now,
                    answers,
                },
                Name::First { by, copy } | Name::Second { by, copy },
                _,
            ) if by == seat && second == matches!(name, Name::Second { .. }) => {
                let told = answers.get(copy.index()).copied().flatten();
                match told {
                    None => Told::Drop,
                    Some(verdict) if second => Told::Answer(Second::new(now, verdict).encode()),
                    Some(verdict) => Told::Answer(First::new(now, verdict).encode()),
                }
            }
            (Telling::Stage(stage), Name::Stage(_), Writer::Step(_)) => Told::Bytes(stage),
            _ => Told::Bytes(bytes),
        }
    }
}

/// What the store writes for one write it is handed.
enum Told<'b> {
    /// These bytes.
    Bytes(&'b [u8]),
    /// A told answer.
    Answer([u8; ANSWER_LEN]),
    /// Nothing: the hart is told no answer.
    Drop,
}

impl Store for Writes<'_> {
    type Stop = Stop;
    type Layout = Packed;

    /// The word at `name`, from the simulator's memory, which nothing changes while a piece
    /// reads it: read once, as on the machine.
    fn word(&self, name: Name) -> Result<[u8; 8], Stop> {
        let bytes = self.memory.read(name)?;
        <[u8; 8]>::try_from(bytes).map_err(|_| Stop::Fault(Fault::WrongLength { name, length: 8 }))
    }

    /// The small thing at `name`, copied out of the simulator's memory. Nothing changes it
    /// while a piece reads it, so two copies always agree: one is made, and it is there.
    fn twice(&self, name: Name, into: &mut [u8]) -> Result<Seen, Stop> {
        let bytes = self.memory.read(name)?;
        if bytes.len() != into.len() {
            return Err(Stop::Fault(Fault::WrongLength {
                name,
                length: into.len(),
            }));
        }
        into.copy_from_slice(bytes);
        Ok(Seen::There)
    }

    /// Whether the two are equal where they lie in the simulator's memory, as bytes.
    fn equal(&self, a: Name, b: Name) -> Result<bool, Stop> {
        Ok(self.memory.read(a)? == self.memory.read(b)?)
    }

    /// Makes the write `period` let through, with what it is told in place of the bytes,
    /// unless the limit is reached or the bytes are not the place's length; lists it with
    /// the bytes before and after; then lands the hand if this write makes its count. A
    /// write told to be dropped is no write: it is not made, listed or counted.
    fn write(&mut self, writing: Writing<'_>) -> Result<(), Stop> {
        self.make(writing.by(), writing.name(), writing.bytes())
    }

    /// Makes the copy `period` let through as the write of the source's bytes, which in the
    /// simulator's packed run are a few: taken, then written as `write` writes them.
    fn copy(&mut self, copying: Copying) -> Result<(), Stop> {
        let bytes = self.memory.read(copying.from())?.to_vec();
        self.make(copying.by(), copying.to(), &bytes)
    }

    /// The machine's device: from its front, as many bytes as were asked for and it holds.
    fn way_in(&mut self, into: &mut [u8; TYPED]) -> Result<usize, Stop> {
        Ok(self.device.take(into))
    }
}

/// The simulator's way out for the send's rows: it keeps each, whole, with its place, in
/// order. A row counts against the entry's limit as a write does, so a send ended early has
/// handed out the first so many of its rows and no more: `edge.md`'s "the send ends early,
/// and H0 goes on", in the simulator alone. The leaving is kept with them, as how many rows
/// were handed out before it, and counts against the limit as a row does: a send ended
/// before it has handed out no leaving, and asks no end (`records/briefs/115`, decided 3).
impl WayOut for Writes<'_> {
    type Refused = Stop;

    fn row(&mut self, row: &Row) -> Result<(), Stop> {
        self.count()?;
        self.sent.push(*row);
        Ok(())
    }

    fn leave(&mut self, _leaving: Leaving) -> Result<(), Stop> {
        self.count()?;
        self.leaving.push(self.sent.len());
        Ok(())
    }
}

impl Writes<'_> {
    /// Counts one thing the send hands out against the limit: refused where none is left.
    fn count(&mut self) -> Result<(), Stop> {
        if self.left == Some(0) {
            return Err(Stop::Limit);
        }
        self.left = self.left.map(|left| left.saturating_sub(1));
        Ok(())
    }
}

impl Writes<'_> {
    /// Makes a write of `bytes` at `name` by `by`, as `write` says.
    fn make(&mut self, by: Writer, name: Name, bytes: &[u8]) -> Result<(), Stop> {
        let answer;
        let bytes = match self.told(by, name, bytes) {
            Told::Drop => return Ok(()),
            Told::Bytes(bytes) => bytes,
            Told::Answer(told) => {
                answer = told;
                &answer
            }
        };
        if self.left == Some(0) {
            return Err(Stop::Limit);
        }
        let before = self.memory.put(name, bytes)?;
        self.left = self.left.map(|left| left.saturating_sub(1));
        self.made.push(Write {
            by,
            name,
            before,
            after: bytes.to_vec(),
        });
        self.land()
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
    use crate::{Entry, Machine};
    use sos_parts::tables::{Doing, Row};
    use sos_period::{run_piece, End, Piece};
    use sos_types::{First, Hart, Round, Say, Second, Side, Vote};

    /// Memory at boot, with every hart's own copies of eight answers clear for round 0 in
    /// period 1.
    fn answered() -> Memory {
        let mut memory = crate::boot::memory().unwrap();
        let now = Tick::new(1);
        let clear = Verdict::Clear { round: Round::ZERO };
        for copy in Hart::ALL {
            for by in Seat::ALL {
                let first = First::new(now, clear).encode();
                let second = Second::new(now, clear).encode();
                memory.put(Name::First { by, copy }, &first).unwrap();
                memory.put(Name::Second { by, copy }, &second).unwrap();
            }
        }
        memory
    }

    /// Memory at boot, with every vote yes for round 0 in period 1.
    fn voted() -> Memory {
        let mut memory = crate::boot::memory().unwrap();
        let yes = Vote::new(Tick::new(1), Say::Yes { round: Round::ZERO });
        for copy in Hart::ALL {
            for by in Hart::ALL {
                memory.put(Name::Vote { by, copy }, &yes.encode()).unwrap();
            }
        }
        memory
    }

    /// Runs `piece` in period 1 over `writes`, giving back what stopped it, if anything.
    fn run(writes: &mut Writes<'_>, piece: Piece) -> Result<(), Stop> {
        let now = sos_period::Period::new(Tick::new(1)).unwrap();
        match run_piece(writes, now, piece).end {
            End::GoesOn | End::Ends => Ok(()),
            End::Stopped(stop) => Err(stop),
        }
    }

    #[test]
    fn every_write_of_every_entry_is_by_the_place_s_one_writer_on_the_entry_s_hart() {
        let mut machine = Machine::boot().unwrap();
        for period in 0..4 {
            if period == 2 {
                // A period with something to repair in every instance's writer's slice.
                let row = Row::all().next().unwrap();
                machine
                    .put_by_hand(
                        Name::Bytes {
                            row,
                            instance: sos_types::Instance::Member(sos_types::Third::Two),
                            slot: sos_types::SlotId::Zero,
                        },
                        &[0x33; sos_parts::kernel_part::KERNEL_PART_LEN],
                    )
                    .unwrap();
                machine
                    .put_by_hand(Name::Round(Hart::H1), &Round::new(9).encode())
                    .unwrap();
            }
            for outcome in machine.clean_period().unwrap() {
                let entry: Entry = outcome.entry;
                for write in &outcome.writes {
                    assert_eq!(write.by.hart(), Some(entry.hart()), "{entry:?} {write:?}");
                    assert!(
                        write.name.written_by(entry.phase(), write.by),
                        "{entry:?} {write:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_write_records_who_wrote_where_and_the_bytes_before_and_after() {
        let mut memory = voted();
        let name = Name::Round(Hart::H2);
        let mut device = Device::new();
        let mut writes = Writes::new(
            &mut memory,
            &mut device,
            Limit::Whole,
            None,
            None,
            Telling::Nothing,
        );
        run(&mut writes, Piece::Record(Hart::H2)).unwrap();
        assert_eq!(
            writes.made(),
            vec![Write {
                by: Writer::Kernel(Hart::H2),
                name,
                before: vec![0; 8],
                after: Round::new(1).encode().to_vec(),
            }]
        );
    }

    #[test]
    fn a_write_past_the_limit_is_not_made_and_stops_the_entry() {
        for limit in 0..=4 {
            let mut memory = answered();
            let mut device = Device::new();
            let mut writes = Writes::new(
                &mut memory,
                &mut device,
                Limit::Writes(limit),
                None,
                None,
                Telling::Nothing,
            );
            let result = run(&mut writes, Piece::Vote(Hart::H1));
            let want = if limit < 4 { Err(Stop::Limit) } else { Ok(()) };
            assert_eq!(result, want, "limit {limit}");
            assert_eq!(writes.made().len(), limit);
            for (i, copy) in Hart::ALL.into_iter().enumerate() {
                let name = Name::Vote { by: Hart::H1, copy };
                let written = memory.read(name).unwrap() != answered().read(name).unwrap();
                assert_eq!(written, i < limit, "limit {limit}, copy {copy:?}");
            }
        }
    }

    /// The machine after one clean period, with period 2's entries before the send run.
    fn before_send() -> Machine {
        let mut machine = Machine::boot().unwrap();
        machine.clean_period().unwrap();
        machine.tick().unwrap();
        for entry in crate::schedule()
            .into_iter()
            .take_while(|entry| *entry != Entry::Send)
        {
            machine.run(entry, Limit::Whole);
        }
        machine
    }

    #[test]
    fn the_store_keeps_each_row_whole_with_its_place_each_counted_against_the_limit() {
        let whole = before_send().run(Entry::Send, Limit::Whole);
        let places: Vec<usize> = whole.sent.iter().map(|row| row.place().index()).collect();
        // The status's four, the value's two, the menu's four from the lower screen's first
        // row, place 6, and period 2's group of the lower rows, its seventh to ninth
        // (`records/briefs/150`, decided 6).
        assert_eq!(places, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 12, 13, 14]);
        assert_eq!(whole.ended, crate::Ended::Whole);
        for limit in 0..whole.sent.len() {
            let cut = before_send().run(Entry::Send, Limit::Writes(limit));
            assert_eq!(cut.sent, whole.sent[..limit], "{limit}");
            assert_eq!(cut.ended, crate::Ended::AtLimit, "{limit}");
        }
        let last = before_send().run(Entry::Send, Limit::Writes(whole.sent.len()));
        assert_eq!(last.sent, whole.sent);
        assert!(whole.leaving.is_empty());
    }

    /// The machine after the end key typed before period 1 and one clean period, with period
    /// 2's entries before the send run: period 2's send asks the end.
    fn before_the_end() -> Machine {
        let mut machine = Machine::boot().unwrap();
        machine.type_in(&[sos_parts::input::END_KEY]);
        machine.clean_period().unwrap();
        machine.tick().unwrap();
        for entry in crate::schedule()
            .into_iter()
            .take_while(|entry| *entry != Entry::Send)
        {
            machine.run(entry, Limit::Whole);
        }
        machine
    }

    /// `records/briefs/115`, decided 3: the simulator keeps the leaving with what was sent,
    /// as how many rows were handed out before it, after all of them; it counts against the
    /// limit as a row does, so a send ended before it has handed out no leaving and asks
    /// no end.
    #[test]
    fn the_store_keeps_the_leaving_after_the_rows_counted_against_the_limit() {
        let whole = before_the_end().run(Entry::Send, Limit::Whole);
        // Period 2's thirteen rows: the kernel's six, the menu's four and the group.
        assert_eq!(whole.sent.len(), 13);
        assert_eq!(whole.leaving, [13]);
        assert!(whole.asks_the_end());
        let cut = before_the_end().run(Entry::Send, Limit::Writes(13));
        assert_eq!(cut.sent, whole.sent);
        assert!(cut.leaving.is_empty());
        assert_eq!(cut.ended, crate::Ended::AtLimit);
        assert!(!cut.asks_the_end());
        let last = before_the_end().run(Entry::Send, Limit::Writes(14));
        assert_eq!(last.leaving, [13]);
        assert!(last.asks_the_end());
    }

    #[test]
    fn a_write_of_the_wrong_length_is_a_fault_and_changes_nothing() {
        let mut memory = answered();
        let doing = Doing::new(Row::all().next().unwrap(), Side::A);
        let before = memory.clone();
        let told = [1, 2, 3];
        let mut device = Device::new();
        let mut writes = Writes::new(
            &mut memory,
            &mut device,
            Limit::Whole,
            None,
            None,
            Telling::Stage(&told),
        );
        let name = Name::Stage(doing);
        assert_eq!(
            run(&mut writes, Piece::Step(doing)),
            Err(Stop::Fault(Fault::WrongLength { name, length: 3 }))
        );
        assert!(writes.made().is_empty());
        assert_eq!(memory, before);
    }
}
