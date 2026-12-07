//! The emulator's double, for the tests alone: a machine whose memory and whose kernel are
//! the simulator's, laid at the machine's addresses by [`crate::lies`]. `records/briefs/79`,
//! decided 5: plain logic tested on the host with a double of the emulator.
//!
//! Its counter moves only when the program lets the machine go on and asks for what it sent
//! or lets time pass. As it crosses an edge, the double runs that slice's entries on the
//! simulator, hart by hart, as the kernel would; in the out slice it sends the bytes of the
//! rows the simulator's send handed out. Every slice's entries are done a fixed part of the
//! slice after its edge, and until then not every hart waits. Its time is this build's
//! clock's, `sos_clock::THIS_BUILD`. Boot's one line, ended by the code that clears the
//! screen, comes first; boot ends in the period before the first that runs. What is typed
//! into it, with the machine stopped, goes into its simulator's device. Where its send asks
//! the end it sends the leaving, as the firmware sends it, after the rows and ends, as the
//! kernel does (`records/briefs/115`); a double made so neither sends the leaving nor ends
//! there, one sends no leaving and ends, one ends with a status of failure, and one boots
//! with bytes the test gives in place of boot's line. A double
//! made so has one hart stopped from a period on, seen where it stopped, while its
//! simulator runs that hart on: that is how a test makes a stopped hart. A double made so
//! has boot stop after its line, H0 waiting where the test says and the others in the
//! firmware, and sends nothing more.
//!
//! A real thing, and each reference of one, is on the double's machine its eight bytes in
//! the simulator and then a tail of bytes of its own, the same for a thing and its
//! references, as long as the thing's run of pages; and so is each of the program's pieces'
//! code and page tables, and each OS member's reference of one. Its simulator is the
//! machine's system, with Bonk (`records/briefs/141`), and each slice runs the entries of
//! both scopes each hart runs there (`records/briefs/135`). A hand may change one byte of the
//! machine's memory when a period's rows are sent, and a row may be sent with one of its
//! bytes turned, or changed by a function the test gives: that is how a test makes the
//! machine and the simulator beside it differ.

use crate::emulator::{Emulator, Heard};
use crate::failure::Failure;
use crate::keys::ByKeys;
use crate::lies::{lies, lies_program};
use crate::stopped::{Seen, GENERAL};
use sos_clock::{Reading, Slice, THIS_BUILD};
use sos_kernel::hart_layout::WAIT;
use sos_parts::address::KERNEL_AT;
use sos_parts::map::{Name, FIXED_LEN};
use sos_parts::program::{Name as ProgramName, MACHINE};
use sos_parts::screen::row::Row;
use sos_parts::screen::CLEAR;
use sos_period::program::Scoped;
use sos_sim::program::{Call, StepEnds};
use sos_sim::{Entry, Limit, Machine};
use sos_types::{Hart, Tick, HARTS};
use std::path::Path;
use std::time::Duration;

/// How many tenths of its slice after its edge every slice's entries are done.
const DONE_AFTER: u64 = 1;

/// How many tenths of the slice the double's machine runs past what it sent before it is
/// stopped.
const STOP_AFTER_SENT: u64 = 1;

/// Boot's one line on the double, ended by the code that clears the screen, as the kernel's
/// last boot line is.
pub fn boot_bytes() -> Vec<u8> {
    [b"SOS OS boot, on the double".as_slice(), &CLEAR].concat()
}

/// A change to a row's bytes as the double sends them.
pub type Change = fn(&mut Vec<u8>);

/// A byte of the machine's memory changed by hand when the rows of `period` are printed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hand {
    /// The period whose rows it comes with.
    pub period: u64,
    /// The name whose byte it is.
    pub name: Name,
    /// Which byte of the name on the machine.
    pub at: usize,
    /// The bits turned over.
    pub turn: u8,
}

/// A name of either scope, as the double lays it on its machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Named {
    /// A name of the kernel's scope's.
    Kernel(Name),
    /// A name of the program's.
    Program(ProgramName),
}

/// The double.
#[derive(Debug)]
pub struct Double {
    /// The simulator, which is the double's kernel and holds its memory but the tails.
    sim: Machine,
    /// The tail of every real thing and reference past its eight bytes, by name.
    tails: Vec<(Name, Vec<u8>)>,
    /// The tail of each of the program's pieces' code and page tables and each OS member's
    /// reference of one, past its eight bytes, by name.
    program_tails: Vec<(ProgramName, Vec<u8>)>,
    /// The counter.
    counter: u64,
    /// Whether the machine goes on.
    running: bool,
    /// Whether the kernel has stopped the run.
    ended: bool,
    /// Bytes sent and not yet had.
    sent: Vec<u8>,
    /// The first period that runs.
    first: u64,
    /// A byte changed by hand, if any.
    hand: Option<Hand>,
    /// A row sent with a byte turned, if any: its period, which of its rows, which byte of
    /// its bytes, and the bits turned.
    turned_row: Option<(u64, usize, usize, u8)>,
    /// A row sent changed by a function, if any: its period, which of its rows, and the
    /// change to its bytes.
    changed_row: Option<(u64, usize, Change)>,
    /// How many tenths of its slice after its edge a slice's entries are done.
    done_after: u64,
    /// A hart stopped from the start of a period on, as it is seen there, if any.
    stops: Option<(Hart, u64, Seen)>,
    /// Boot's stop, if boot stops: after its line no byte comes and the machine runs no
    /// period, H0 seen as here and every other hart in the firmware.
    boot_stops: Option<Seen>,
    /// Bytes sent as a period begins, at its first edge, before any of its rows, if any:
    /// the period, and the bytes. Period 0 is boot's end: they follow its clear code.
    begins: Option<(u64, &'static [u8])>,
    /// Bytes sent at the run's end, after the leaving, if any.
    ends: Option<Vec<u8>>,
    /// Whether, made so, the machine neither sends the leaving nor ends where its send asks
    /// the end.
    never_ends: bool,
    /// Whether it has come to that: the send asked the end, the machine made so.
    hung: bool,
    /// Whether, made so, the machine sends no leaving where its send asks the end, and ends.
    no_leaving: bool,
    /// Whether, made so, the emulator ends with a status of failure.
    ends_badly: bool,
    /// Whether the machine ended itself, by its send's end.
    ended_itself: bool,
}

impl Double {
    /// A double whose first period that runs is `first`, with `hand` if any.
    pub fn new(first: u64, hand: Option<Hand>) -> Double {
        let tails = Name::all()
            .filter_map(|name| {
                let real = name.real()?;
                let id = real.fixed().id().index();
                let tail = (FIXED_LEN..real.length())
                    .map(|at| u8::try_from((at.wrapping_mul(31) ^ id) & 0xff).unwrap_or(0))
                    .collect();
                Some((name, tail))
            })
            .collect();
        let program_tails = ProgramName::all()
            .filter(|name| name.is_large())
            .map(|name| {
                let fixed = match name {
                    ProgramName::Fixed(fixed) | ProgramName::Reference { of: fixed, .. } => fixed,
                    _ => unreachable!("{name:?} is large"),
                };
                let id = fixed.id().index() ^ 0x80;
                let tail = (FIXED_LEN..name.in_page().length())
                    .map(|at| u8::try_from((at.wrapping_mul(37) ^ id) & 0xff).unwrap_or(0))
                    .collect();
                (name, tail)
            })
            .collect();
        let sim = Machine::boot_system(MACHINE).unwrap();
        Double {
            sim,
            tails,
            program_tails,
            counter: 0,
            running: false,
            ended: false,
            sent: boot_bytes(),
            first,
            hand,
            turned_row: None,
            changed_row: None,
            done_after: DONE_AFTER,
            stops: None,
            boot_stops: None,
            begins: None,
            ends: None,
            never_ends: false,
            hung: false,
            no_leaving: false,
            ends_badly: false,
            ended_itself: false,
        }
    }

    /// The same double, which sends no leaving where its send asks the end, and ends.
    pub fn leaving_nothing(self) -> Double {
        Double {
            no_leaving: true,
            ..self
        }
    }

    /// The same double, whose emulator ends with a status of failure.
    pub fn ending_badly(self) -> Double {
        Double {
            ends_badly: true,
            ..self
        }
    }

    /// The same double, whose boot sends `bytes` in place of its line and its clear code.
    pub fn booting(self, bytes: &[u8]) -> Double {
        Double {
            sent: bytes.to_vec(),
            ..self
        }
    }

    /// The same double, which neither sends the leaving nor ends where its send asks the
    /// end: the program waits for its next byte, or its end, and has neither.
    pub fn never_ending(self) -> Double {
        Double {
            never_ends: true,
            ..self
        }
    }

    /// The same double, sending `bytes` as `period` begins, before any of its rows; with
    /// period 0, just after boot's line and its clear code.
    pub fn sending_as_it_begins(self, period: u64, bytes: &'static [u8]) -> Double {
        let mut double = Double {
            begins: Some((period, bytes)),
            ..self
        };
        if period == 0 {
            double.sent.extend_from_slice(bytes);
        }
        double
    }

    /// The same double, sending `bytes` at the run's end, after the rows and the leaving of
    /// the send that asks the end.
    pub fn sending_at_the_end(self, bytes: &[u8]) -> Double {
        Double {
            ends: Some(bytes.to_vec()),
            ..self
        }
    }

    /// The same double, whose boot stops after its line, H0 seen as `seen` from then on.
    pub fn boot_stopping(self, seen: Seen) -> Double {
        Double {
            boot_stops: Some(seen),
            ..self
        }
    }

    /// The same double, with `hart` stopped from the start of `period` on, seen as `seen`.
    pub fn stopping(self, hart: Hart, period: u64, seen: Seen) -> Double {
        Double {
            stops: Some((hart, period, seen)),
            ..self
        }
    }

    /// The same double, sending row `row` of `period` with byte `at` of its bytes turned by
    /// `turn`.
    pub fn turning_row(self, period: u64, row: usize, at: usize, turn: u8) -> Double {
        Double {
            turned_row: Some((period, row, at, turn)),
            ..self
        }
    }

    /// The same double, sending row `row` of `period` with its bytes changed by `change`.
    pub fn changing_row(self, period: u64, row: usize, change: Change) -> Double {
        Double {
            changed_row: Some((period, row, change)),
            ..self
        }
    }

    /// The same double, with every slice's entries done `tenths` tenths of the slice after
    /// its edge: ten or more, never inside it.
    pub fn done_after(self, tenths: u64) -> Double {
        Double {
            done_after: tenths,
            ..self
        }
    }

    /// The simulator inside, as it is.
    pub fn sim(&self) -> &Machine {
        &self.sim
    }

    /// The machine's bytes of `name`.
    fn bytes(&self, name: Named) -> Vec<u8> {
        match name {
            Named::Kernel(name) => {
                let mut bytes = self.sim.read(name).map(<[u8]>::to_vec).unwrap_or_default();
                if let Some((_, tail)) = self.tails.iter().find(|(one, _)| *one == name) {
                    bytes.extend_from_slice(tail);
                }
                bytes
            }
            Named::Program(name) => {
                let mut bytes = self
                    .sim
                    .read_program(name)
                    .map(<[u8]>::to_vec)
                    .unwrap_or_default();
                if let Some((_, tail)) = self.program_tails.iter().find(|(one, _)| *one == name) {
                    bytes.extend_from_slice(tail);
                }
                bytes
            }
        }
    }

    /// Puts `bytes` as the machine's bytes of `name`: the first eight into the simulator,
    /// the rest into the tail.
    fn put(&mut self, name: Named, bytes: &[u8]) -> Result<(), Failure> {
        let refused = |fault| Failure::Simulator(format!("{fault:?}"));
        match name {
            Named::Kernel(name) => {
                let length = self.sim.read(name).map_or(0, <[u8]>::len);
                let (own, tail) = bytes.split_at(length.min(bytes.len()));
                self.sim.put_by_hand(name, own).map_err(refused)?;
                if let Some((_, held)) = self.tails.iter_mut().find(|(one, _)| *one == name) {
                    held.copy_from_slice(tail);
                }
            }
            Named::Program(name) => {
                let length = self.sim.read_program(name).map_or(0, <[u8]>::len);
                let (own, tail) = bytes.split_at(length.min(bytes.len()));
                self.sim.put_by_hand_program(name, own).map_err(refused)?;
                if let Some((_, held)) = self.program_tails.iter_mut().find(|(one, _)| *one == name)
                {
                    held.copy_from_slice(tail);
                }
            }
        }
        Ok(())
    }

    /// The name, of either scope, whose place on the machine holds `length` bytes from
    /// `at`, and how far in.
    fn named(at: usize, length: usize) -> Result<(Named, usize), Failure> {
        let within = |span: crate::lies::Span| {
            let into = at.checked_sub(span.at)?;
            (into.checked_add(length)? <= span.length).then_some(into)
        };
        Name::all()
            .find_map(|name| within(lies(name).machine).map(|into| (Named::Kernel(name), into)))
            .or_else(|| {
                ProgramName::all().find_map(|name| {
                    within(lies_program(name).machine).map(|into| (Named::Program(name), into))
                })
            })
            .ok_or_else(|| Failure::Stub(format!("no name holds {length} bytes at {at:#x}")))
    }

    /// The edge after the counter: where the slice it is in ends.
    fn next_edge(&self) -> u64 {
        sos_clock::at(Reading::from_counter(self.counter))
            .ends
            .count()
    }

    /// How many counts the slice the counter is in lasts, and how far into it the counter is.
    fn in_slice(&self) -> (u64, u64) {
        let slice = sos_clock::at(Reading::from_counter(self.counter)).slice;
        (
            THIS_BUILD.end(slice) - THIS_BUILD.start(slice),
            sos_clock::past_start(Reading::from_counter(self.counter)),
        )
    }

    /// Moves the counter on to `to`, entering every slice whose edge it crosses.
    fn advance(&mut self, to: u64) {
        while self.counter < to && !self.ended {
            let next = self.next_edge();
            if next > to {
                self.counter = to;
            } else {
                self.counter = next;
                self.enter();
            }
        }
    }

    /// Enters the slice the counter is at the edge of.
    fn enter(&mut self) {
        let when = sos_clock::at(Reading::from_counter(self.counter));
        let period = when.period.get();
        if when.slice.get() == 0 && period > 0 {
            let _ = self.sim.tick();
        }
        if period < self.first {
            return;
        }
        let slice = when.slice;
        if let Some((_, bytes)) = self
            .begins
            .filter(|(begins, _)| *begins == period && slice.get() == 0)
        {
            self.sent.extend_from_slice(bytes);
        }
        for hart in Hart::ALL {
            for scoped in slice.runs(hart).entries() {
                let entry = match scoped {
                    Scoped::Kernel(entry) => entry,
                    Scoped::Program(entry) => {
                        let ends = StepEnds::Calls(Call::InFirstHalf);
                        let _ = self.sim.run_program(entry, ends);
                        continue;
                    }
                };
                let outcome = self.sim.run(entry, Limit::Whole);
                if entry == Entry::Send {
                    self.print(period, &outcome.sent);
                }
                if outcome.asks_the_end() {
                    self.end_itself();
                    return;
                }
            }
        }
    }

    /// Ends the run as the kernel does where its send asks the end: after the send's rows,
    /// the leaving as the firmware sends it, then whatever the double was made to send after
    /// it, and the machine shut down; or, made so, neither the leaving nor the end.
    fn end_itself(&mut self) {
        if self.never_ends {
            self.hung = true;
            return;
        }
        if !self.no_leaving {
            self.sent.extend_from_slice(&crate::heard::leaving());
        }
        if let Some(bytes) = self.ends.take() {
            self.sent.extend_from_slice(&bytes);
        }
        self.ended = true;
        self.ended_itself = true;
    }

    /// Sends the bytes of the rows the simulator's send handed out in `period`, one byte of
    /// one turned or one row changed if the double was made so, and lands the hand if it
    /// comes with them.
    fn print(&mut self, period: u64, rows: &[Row]) {
        for (number, row) in rows.iter().enumerate() {
            let mut row = row.bytes().to_vec();
            if let Some((_, _, at, turn)) = self
                .turned_row
                .filter(|(when, which, _, _)| *when == period && *which == number)
            {
                if let Some(byte) = row.get_mut(at) {
                    *byte ^= turn;
                }
            }
            if let Some((_, _, change)) = self
                .changed_row
                .filter(|(when, which, _)| *when == period && *which == number)
            {
                change(&mut row);
            }
            self.sent.extend_from_slice(&row);
        }
        if let Some(hand) = self.hand.filter(|hand| hand.period == period) {
            let mut bytes = self.bytes(Named::Kernel(hand.name));
            if let Some(byte) = bytes.get_mut(hand.at) {
                *byte ^= hand.turn;
            }
            let _ = self.put(Named::Kernel(hand.name), &bytes);
        }
    }
}

impl Emulator for Double {
    fn start(_: &Path) -> Result<Double, Failure> {
        Ok(Double::new(1, None))
    }

    fn go_on(&mut self) -> Result<(), Failure> {
        self.running = true;
        Ok(())
    }

    fn stop(&mut self) -> Result<(), Failure> {
        self.running = false;
        Ok(())
    }

    fn heard(&mut self, _: Duration) -> Result<Heard, Failure> {
        if !self.sent.is_empty() {
            return Ok(Heard::Bytes(std::mem::take(&mut self.sent)));
        }
        if !self.running || self.boot_stops.is_some() || self.hung {
            return Ok(Heard::Nothing);
        }
        while self.sent.is_empty() && !self.ended && !self.hung {
            let next = self.next_edge();
            self.advance(next);
        }
        let (long, _) = self.in_slice();
        self.advance(self.counter + long * STOP_AFTER_SENT / 10);
        if self.sent.is_empty() {
            return Ok(if self.hung {
                Heard::Nothing
            } else {
                Heard::Ended
            });
        }
        Ok(Heard::Bytes(std::mem::take(&mut self.sent)))
    }

    fn pass(&mut self, counts: u64) -> Result<(), Failure> {
        if self.running {
            self.advance(self.counter + counts);
        }
        Ok(())
    }

    fn counter(&mut self) -> Result<u64, Failure> {
        Ok(self.counter)
    }

    fn harts(&mut self) -> Result<[Seen; HARTS], Failure> {
        if let Some(seen) = self.boot_stops {
            let firmware = Seen {
                pc: 0x8000_0000,
                registers: [0; GENERAL],
            };
            return Ok(Hart::ALL.map(|hart| if hart == Hart::H0 { seen } else { firmware }));
        }
        let (long, into) = self.in_slice();
        let done = into * 10 >= long * self.done_after;
        let at = |distance: usize| u64::try_from(KERNEL_AT + distance).unwrap();
        let seen = Seen {
            pc: if done { at(WAIT) } else { at(0x1000) },
            registers: [0; GENERAL],
        };
        let period = sos_clock::at(Reading::from_counter(self.counter))
            .period
            .get();
        Ok(Hart::ALL.map(|hart| match self.stops {
            Some((stopped, from, seen)) if stopped == hart && period >= from => seen,
            _ => seen,
        }))
    }

    fn read(&mut self, at: usize, into: &mut [u8]) -> Result<(), Failure> {
        let (name, from) = Double::named(at, into.len())?;
        let bytes = self.bytes(name);
        let held = bytes
            .get(from..from + into.len())
            .ok_or_else(|| Failure::Stub("a read past a name".to_string()))?;
        into.copy_from_slice(held);
        Ok(())
    }

    fn write(&mut self, at: usize, bytes: &[u8]) -> Result<(), Failure> {
        let (name, from) = Double::named(at, bytes.len())?;
        let mut held = self.bytes(name);
        held.get_mut(from..from + bytes.len())
            .ok_or_else(|| Failure::Stub("a write past a name".to_string()))?
            .copy_from_slice(bytes);
        self.put(name, &held)
    }

    fn type_in(&mut self, _: ByKeys, bytes: &[u8]) -> Result<(), Failure> {
        if self.running {
            return Err(Failure::Stub("typed while the machine goes on".to_string()));
        }
        self.sim.type_in(bytes);
        Ok(())
    }

    fn ended_well(&mut self) -> Result<bool, Failure> {
        Ok(self.ended_itself && !self.ends_badly)
    }

    fn end(&mut self) -> Result<(), Failure> {
        self.ended = true;
        self.running = false;
        Ok(())
    }

    fn stopped_for(&self) -> Duration {
        Duration::ZERO
    }
}

/// The period that runs at `counter`, as the clock has it: for the tests.
pub fn period_at(counter: u64) -> Tick {
    sos_clock::at(Reading::from_counter(counter)).period
}

/// The counter at the start of `period`'s slice `slice`, and past its last slice where the
/// next period starts: for the tests.
pub fn slice_start(period: u64, slice: u64) -> u64 {
    match Slice::every().find(|one| one.get() == slice) {
        Some(one) => sos_clock::start_of(Tick::new(period)) + THIS_BUILD.start(one),
        None => sos_clock::start_of(Tick::new(period + 1)),
    }
}

/// Every slice of a period: for the tests.
pub fn slices() -> impl Iterator<Item = Slice> {
    Slice::every()
}

mod tests {
    use super::*;

    #[test]
    fn the_double_sends_the_simulator_s_rows_in_each_period_from_its_first_and_holds_its_run() {
        let mut double = Double::new(2, None);
        let mut sim = Machine::boot().unwrap();
        sim.tick().unwrap();
        double.go_on().unwrap();
        assert_eq!(
            double.heard(Duration::ZERO).unwrap(),
            Heard::Bytes(boot_bytes())
        );
        for period in 2..=6 {
            if period == 4 {
                // The end key typed with the machine stopped after period 3: drained in 4,
                // and asked by 5's send. Nothing ends it before.
                double.stop().unwrap();
                crate::keys::Keys::default()
                    .type_after(&mut double, 3, &[sos_parts::input::END_KEY])
                    .unwrap();
                double.go_on().unwrap();
                sim.type_in(&[sos_parts::input::END_KEY]);
            }
            let outcomes = sim.clean_period().unwrap();
            let mut rows: Vec<u8> = outcomes
                .iter()
                .flat_map(|outcome| &outcome.sent)
                .flat_map(Row::bytes)
                .collect();
            // The status's four, the value's two, the menu's four and the period's group of
            // the lower rows, none of periods 2 to 5's among the menu's (`records/briefs/141`,
            // decided 5; `records/briefs/150`, decided 6).
            assert_eq!(rows.len(), 13 * sos_parts::screen::ROW_LEN, "{period}");
            if period == 5 {
                assert!(outcomes.last().unwrap().asks_the_end());
                rows.extend_from_slice(&crate::heard::leaving());
            }
            assert_eq!(double.heard(Duration::ZERO).unwrap(), Heard::Bytes(rows));
            if period == 5 {
                break;
            }
        }
        // The send of period 5 asked the end: after its rows and the leaving, the run ends.
        assert_eq!(double.heard(Duration::ZERO).unwrap(), Heard::Ended);
        assert!(double.ended_well().unwrap());
        // Its last period run whole, the double's memory is the simulator's.
        for name in Name::all() {
            let span = lies(name).machine;
            let mut read = vec![0; span.length];
            double.read(span.at, &mut read).unwrap();
            assert_eq!(
                &read[..sim.read(name).unwrap().len()],
                sim.read(name).unwrap()
            );
        }
    }

    #[test]
    fn a_thing_and_its_references_are_alike_whole_on_the_double_s_machine() {
        let mut double = Double::new(1, None);
        for name in Name::all() {
            if let Name::Reference { of, .. } = name {
                let (span, thing) = (lies(name).machine, lies(Name::Fixed(of)).machine);
                let mut a = vec![0; span.length];
                let mut b = vec![0; thing.length];
                double.read(span.at, &mut a).unwrap();
                double.read(thing.at, &mut b).unwrap();
                assert_eq!(a, b, "{name:?}");
            }
        }
    }

    #[test]
    fn a_hand_changes_its_byte_when_its_period_s_rows_are_sent() {
        let name = Name::Round(Hart::H2);
        let hand = Hand {
            period: 3,
            name,
            at: 0,
            turn: 0x40,
        };
        let mut double = Double::new(1, Some(hand));
        double.go_on().unwrap();
        let mut sends = 0;
        while sends < 4 {
            if let Heard::Bytes(_) = double.heard(Duration::ZERO).unwrap() {
                sends += 1;
            }
        }
        // Boot's line, then each period's rows at once: period 3's are sent in its out
        // slice, before its record, and the hand landed on round 2's byte.
        assert_eq!(double.sim().read(name).unwrap()[0], 2 ^ 0x40);
    }

    #[test]
    fn a_row_turned_is_sent_with_its_byte_turned_and_no_other_row_is() {
        let mut double = Double::new(1, None).turning_row(2, 4, 23, 0x01);
        double.go_on().unwrap();
        let mut sent = Vec::new();
        while sent.len() < 3 {
            if let Heard::Bytes(bytes) = double.heard(Duration::ZERO).unwrap() {
                sent.push(bytes);
            }
        }
        // The cells of the row sent `at`, from 0, of a period's bytes.
        let row = |bytes: &[u8], at: usize| {
            String::from_utf8(bytes[at * 88 + 8..(at + 1) * 88].to_vec())
                .unwrap()
                .trim_end()
                .to_string()
        };
        let nothing_typed = format!("value: typed {:020} last {} end no", 0, ".".repeat(32));
        // Period 1's scan begins at the value's second row, period 2's at its first.
        assert_eq!(row(&sent[1], 4), nothing_typed);
        assert_eq!(row(&sent[1], 5), format!("value: counter {:020}", 0));
        // Byte 23 of the counter's row is the first digit's: '0' turned by one is '1'.
        assert_eq!(row(&sent[2], 4), format!("value: counter 1{:019}", 1));
        assert_eq!(row(&sent[2], 5), nothing_typed);
    }

    #[test]
    fn not_every_hart_waits_until_a_slice_s_entries_are_done() {
        let mut double = Double::new(1, None);
        double.go_on().unwrap();
        // The out slice, H0's send's, the sixth of fourteen since the in slice is first
        // and the program's first look and work come before it.
        double.pass(slice_start(1, 5) + 10).unwrap();
        assert!(!crate::stopped::still(&double.harts().unwrap()));
        double
            .pass((slice_start(1, 6) - slice_start(1, 5)) * DONE_AFTER / 10)
            .unwrap();
        assert!(crate::stopped::still(&double.harts().unwrap()));
        assert_eq!(period_at(double.counter().unwrap()), Tick::new(1));
        assert_eq!(slices().count(), 14);
    }
}
