//! Tests of the order of acts, by a double of the machine that records what it was asked,
//! in order, and answers from a script: which hart it is, the readings the counter gives,
//! whether the timer has fired, how a run ends, which of a domain's things and references
//! hold other bytes, what a first table holds, whether its programs are in their pages, and
//! whether the firmware and the console refuse. Its interrupts closed and open are values of
//! its own, which only its closing and its opening make.

use super::*;
use crate::agreed;
use crate::begin::{self, Edge, In, Kernel, Unbegun, Which};
use crate::cause::{CALL, INTERRUPT, TIMER_CAUSE};
use crate::changed;
use crate::loaded;
use crate::routine::Own;
use crate::send::tests::{asked, not_asked};
use crate::way_in::Registers;
use sos_clock::{start_of, Slice, When, SLICES, THIS_BUILD};
use sos_pages::fake::Fake;
use sos_pages::store::Memory;
use sos_parts::address::{Region, ENTRIES, ENTRY_LEN};
use sos_parts::domain::Domain;
use sos_parts::fixed::{Fixed, Kind};
use sos_parts::layout::Paged;
use sos_parts::map::Name;
use sos_parts::page::PAGE_LEN;
use sos_parts::page_table::{PageTable, ROOT};
use sos_parts::paged::WORD_LEN;
use sos_parts::program::Name as ProgramName;
use sos_period::program::{
    Copying as ProgramCopying, ProgramFault, ProgramStore, Scoped, ScopedPiece,
    Writing as ProgramWriting,
};
use sos_period::{Begins, Copying, Runs, Seen, Store, Writing};
use sos_types::{Hart, Third, Tick};

/// What `sstatus` held at a timer trap from supervisor mode, read on the emulator.
const FROM_SUPERVISOR: u64 = 0x8000_0002_0000_6120;

/// What `sstatus` held at every trap from user mode, read on the emulator.
const FROM_USER: u64 = 0x2_0000_0020;

/// What the machine was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Read,
    Fired,
    SetTimer(EdgeAt),
    OpenTimer,
    Run(ScopedPiece, Period),
    Drain(Period),
    Send(Words),
    References(User),
    Held(User),
    Close,
    Programs,
}

/// Interrupts closed, as the double holds them: made only by the tests, as the machine's
/// entry would, and by its closing.
#[derive(Debug, PartialEq, Eq)]
struct Shut;

/// The timer's interrupt open, as the double holds it: made only by its opening.
#[derive(Debug)]
struct Opened;

/// The double's store: it answers comparisons alone, from a script of which names hold
/// bytes other than the rest, and which name it stops at. Every name holds the same bytes
/// but those the script names, and two names the script gives one mask hold the same bytes
/// as each other.
#[derive(Clone, Copy, Debug)]
struct Answers {
    changed: [Option<(Name, u8)>; 2],
    stops_at: Option<Name>,
}

impl Answers {
    /// Every name alike, and no stop.
    const ALIKE: Answers = Answers {
        changed: [None, None],
        stops_at: None,
    };

    /// The mask the bytes at `name` are turned by: 0 for a name the script does not name.
    fn mask(&self, name: Name) -> u8 {
        self.changed
            .iter()
            .flatten()
            .find(|(changed, _)| *changed == name)
            .map_or(0, |(_, mask)| *mask)
    }
}

impl Store for Answers {
    type Stop = Stop;
    type Layout = Paged;

    /// Nothing is typed: the way in answers none, as the machine's does where nothing was.
    fn way_in(&mut self, _: &mut [u8; sos_parts::input::TYPED]) -> Result<usize, Stop> {
        Ok(0)
    }

    fn word(&self, name: Name) -> Result<[u8; WORD_LEN], Stop> {
        Err(Stop::Outside(name))
    }

    fn twice(&self, name: Name, _: &mut [u8]) -> Result<Seen, Stop> {
        Err(Stop::Outside(name))
    }

    fn equal(&self, a: Name, b: Name) -> Result<bool, Stop> {
        for name in [a, b] {
            if self.stops_at == Some(name) {
                return Err(Stop::Refused(name));
            }
        }
        Ok(self.mask(a) == self.mask(b))
    }

    fn write(&mut self, writing: Writing<'_>) -> Result<(), Stop> {
        Err(Stop::Outside(writing.name()))
    }

    fn copy(&mut self, copying: Copying) -> Result<(), Stop> {
        Err(Stop::Outside(copying.to()))
    }
}

/// The script holds every one of the program's things alike: each of its pieces' code and
/// page table equals each OS member's reference of it. Nothing else of the program's is
/// read or written through it.
impl ProgramStore for Answers {
    fn stop(fault: ProgramFault) -> Stop {
        Stop::Program(fault)
    }

    fn program_word(&self, name: ProgramName) -> Result<[u8; WORD_LEN], Stop> {
        Err(Stop::ProgramOutside(name))
    }

    fn program_twice(&self, name: ProgramName, _: &mut [u8]) -> Result<Seen, Stop> {
        Err(Stop::ProgramOutside(name))
    }

    fn program_equal(&self, _: ProgramName, _: ProgramName) -> Result<bool, Stop> {
        Ok(true)
    }

    fn program_write(&mut self, writing: ProgramWriting<'_>) -> Result<(), Stop> {
        Err(Stop::ProgramOutside(writing.name()))
    }

    fn program_copy(&mut self, copying: ProgramCopying) -> Result<(), Stop> {
        Err(Stop::ProgramOutside(copying.to()))
    }
}

/// The counter's reading `count`, as the machine's read of the counter makes it: the tests
/// hold the order at numbers.
fn counted(count: u64) -> Reading {
    Reading::from_counter(count)
}

/// How many counts a period lasts, by this build's clock.
const PERIOD_LEN: u64 = THIS_BUILD.period_len();

/// The first reading of slice `k` of `period`, by this build's clock.
fn first_of(period: u64, k: u64) -> u64 {
    let slice = Slice::every().nth(usize::try_from(k).unwrap()).unwrap();
    start_of(Tick::new(period)) + THIS_BUILD.start(slice)
}

/// Where the counter's reading `count` is in time, by the clock.
fn at(count: u64) -> When {
    sos_clock::at(counted(count))
}

/// The act of running `begin` in the kernel's mode, in its period.
fn ran(begin: Begin) -> Act {
    Act::Run(begin.piece(), begin.period().unwrap())
}

/// What the first table of the domain entered holds, as the double reads it.
#[derive(Clone, Copy, Debug)]
enum Held {
    /// The table as boot builds it from `parts`.
    Built,
    /// The same, with entry `index` changed to `index ^ with`.
    Changed { index: usize, with: u64 },
    /// The same, with entry `index` set to `word`.
    Set { index: usize, word: u64 },
    /// Nothing: the memory has no bytes there.
    Unread,
}

/// A machine that records what it was asked, in order.
struct Double {
    /// Which hart it is.
    own: Own,
    asked: [Option<Act>; 12],
    count: usize,
    readings: [u64; 3],
    reads: usize,
    fired: Fired,
    end: End<Stop>,
    answers: Answers,
    /// The pages, where a test hands them: the references are then compared over them, and
    /// not answered from the script.
    pages: Option<Fake>,
    held: Held,
    /// The bytes of the first table last read, as `held` says.
    first: [u8; PAGE_LEN],
    timer_refused: bool,
    console_refused: bool,
    /// What its send gives back, where the console takes its rows: the end asked or not,
    /// made afresh by `period`'s send at each send, since an end is used once.
    the_end: fn() -> TheEnd,
    /// Whether every program its hart enters is in its pages.
    laid: bool,
    /// Whether the comparison with the references finds no registers to enter a domain
    /// with, which the layout never gives.
    no_way_in: bool,
}

impl Double {
    /// A machine whose counter reads `first` and then `then`, whose timer has not fired,
    /// whose every run ends as `end`, whose every thing equals its every reference, and
    /// whose every first table is as boot builds it. Nothing is refused.
    fn new(first: u64, then: u64, end: End<Stop>) -> Double {
        Double {
            own: Own::of(Hart::H0).unwrap(),
            asked: [None; 12],
            count: 0,
            readings: [first, then, then],
            reads: 0,
            fired: Fired::No,
            end,
            answers: Answers::ALIKE,
            pages: None,
            held: Held::Built,
            first: [0; PAGE_LEN],
            timer_refused: false,
            console_refused: false,
            the_end: not_asked,
            laid: true,
            no_way_in: false,
        }
    }

    /// The same machine, of `hart`'s kernel.
    fn on(hart: Hart, first: u64, then: u64, end: End<Stop>) -> Double {
        Double {
            own: Own::of(hart).unwrap(),
            ..Double::new(first, then, end)
        }
    }

    fn ask(&mut self, act: Act) {
        self.asked[self.count] = Some(act);
        self.count += 1;
    }

    fn asked(&self) -> impl Iterator<Item = Act> + '_ {
        self.asked[..self.count].iter().map(|act| act.unwrap())
    }

    /// Where `act` was asked first, if it was.
    fn first(&self, act: impl Fn(Act) -> bool) -> Option<usize> {
        self.asked().position(act)
    }
}

impl Whose for Double {
    fn own(&self) -> &Own {
        &self.own
    }
}

impl Acts for Double {
    type Closed = Shut;
    type Open = Opened;

    fn read_counter(&mut self) -> Reading {
        self.ask(Act::Read);
        let reading = self.readings[self.reads];
        self.reads += 1;
        Reading::from_counter(reading)
    }

    fn fired(&mut self) -> Fired {
        self.ask(Act::Fired);
        self.fired
    }

    fn set_timer(&mut self, _: &Shut, ends: EdgeAt) -> Result<(), TimerRefused> {
        self.ask(Act::SetTimer(ends));
        if self.timer_refused {
            Err(TimerRefused)
        } else {
            Ok(())
        }
    }

    fn open_timer(&mut self, _: Shut) -> Opened {
        self.ask(Act::OpenTimer);
        Opened
    }

    fn close(&mut self, _: Opened) -> Shut {
        self.ask(Act::Close);
        Shut
    }

    fn run(&mut self, _: &Opened, run: Run, now: Period) -> End<Stop> {
        self.ask(Act::Run(run.piece(), now));
        self.end
    }

    fn drain(&mut self, _: &Shut, leave: In) -> Result<(), Why<'static>> {
        self.ask(Act::Drain(leave.now()));
        Ok(())
    }

    fn send(&mut self, _: &Shut, out: Out) -> Result<TheEnd, Why<'static>> {
        self.ask(Act::Send(out.words()));
        if self.console_refused {
            Err(Why::RefusedConsole)
        } else {
            Ok((self.the_end)())
        }
    }

    fn references(&mut self, _: &Opened, enters: &Enters) -> Agreement<Stop> {
        self.ask(Act::References(enters.user()));
        if self.no_way_in {
            return Agreement::NoWayIn;
        }
        match &mut self.pages {
            Some(pages) => agreed::compared(&Memory::without_device(pages), enters),
            None => agreed::compared(&self.answers, enters),
        }
    }

    fn first_table(&mut self, _: &Opened, expected: &Expected) -> Compared {
        let user = expected.user();
        self.ask(Act::Held(user));
        let mut words = PageTable::of(user.domain()).unwrap().page(ROOT).unwrap();
        match self.held {
            Held::Built => {}
            Held::Changed { index, with } => words[index] ^= with,
            Held::Set { index, word } => words[index] = word,
            Held::Unread => return crate::first_table::compare(None, expected),
        }
        let (entries, _) = self.first.as_chunks_mut::<ENTRY_LEN>();
        for (at, word) in entries.iter_mut().zip(words) {
            *at = word.to_le_bytes();
        }
        crate::first_table::compare(Some(&self.first), expected)
    }

    /// Its programs looked at over memory whose every byte is one, where each begins with
    /// an instruction, or over memory of zeros, where none does.
    fn programs(&mut self, _: &Shut) -> Result<loaded::Entered, Why<'static>> {
        self.ask(Act::Programs);
        let byte = if self.laid { 0x5A } else { 0 };
        loaded::entered(&Fake::filled(byte), self.own.hart())
    }
}

/// The edge, on a double that is `hart`'s, entered with interrupts closed.
fn edge_on(machine: &mut Double, hart: Hart) -> Last<Shut> {
    machine.own = Own::of(hart).unwrap();
    edge(machine, Shut)
}

/// A trap, on a double that is `hart`'s.
fn trap_on(machine: &mut Double, hart: Hart, this: Trap) -> Last<Shut> {
    machine.own = Own::of(hart).unwrap();
    trap(machine, Shut, this)
}

/// Where the routine between two pieces enters Rust, on a double that is `hart`'s.
fn afresh_on(machine: &mut Double, hart: Hart, words: Words) -> Last<Shut> {
    machine.own = Own::of(hart).unwrap();
    afresh(machine, Shut, words)
}

/// `begin` begun, on a double that is the hart's whose piece it is.
fn piece_on(machine: &mut Double, begin: Begin) -> Last<Shut> {
    machine.own = Own::of(begin.piece().hart()).unwrap();
    piece(machine, Shut, begin)
}

/// How a try ended, in a form two can be compared in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ended {
    Wait,
    Afresh(Words),
    Enter(Registers),
    End,
    Trap { cause: u64, at: u64, value: u64 },
    Stopped(Words, Stop),
    Unbegun(Words, Unbegun),
    NoWayIn(User),
    Refused,
}

/// `last`, as an [`Ended`].
fn ended(last: Last<Shut>) -> Ended {
    match last {
        Last::Wait(_) => Ended::Wait,
        Last::Afresh(words) => Ended::Afresh(words),
        Last::Enter(admitted, Shut) => Ended::Enter(*admitted.registers()),
        Last::End(_) => Ended::End,
        Last::Stop(Why::Trap { cause, at, value }, Shut) => Ended::Trap { cause, at, value },
        Last::Stop(Why::Stopped(words, stop), Shut) => Ended::Stopped(words, stop),
        Last::Stop(Why::Unbegun(words, why), Shut) => Ended::Unbegun(words, why),
        Last::Stop(Why::NoWayIn(user), Shut) => Ended::NoWayIn(user),
        Last::Stop(
            Why::RefusedFill(_)
            | Why::RefusedReference(_)
            | Why::RefusedTable(_)
            | Why::RefusedTimer
            | Why::RefusedShutDown
            | Why::NoPages
            | Why::RefusedConsole
            | Why::Unscheduled
            | Why::Panic { .. }
            | Why::Unheld(_)
            | Why::DescriptionInPages { .. }
            | Why::NoRoutine(_)
            | Why::DescriptionAmongPlaces { .. }
            | Why::RefusedStart { .. }
            | Why::ProgramNotLaid { .. }
            | Why::KernelNotAsDesigned { .. }
            | Why::ImageNotAsBuilt { .. }
            | Why::StackPastItsPages { .. },
            Shut,
        ) => Ended::Refused,
    }
}

/// The words `last` begins afresh with, `None` for the wait, and `Err` for anything else.
fn afresh_or_wait(last: Last<Shut>) -> Result<Option<Words>, ()> {
    match last {
        Last::Afresh(words) => Ok(Some(words)),
        Last::Wait(_) => Ok(None),
        Last::Stop(..) | Last::Enter(..) | Last::End(_) => Err(()),
    }
}

/// The words and the reason of a store's stop, if `last` is one.
fn store_stop(last: Last<Shut>) -> Option<(Words, Stop)> {
    match last {
        Last::Stop(Why::Stopped(words, stop), _) => Some((words, stop)),
        _ => None,
    }
}

/// The user domain whose registers `last` enters with, if it enters one.
fn entered(last: Last<Shut>) -> Option<Domain> {
    match last {
        Last::Enter(admitted, _) => {
            Domain::entered().find(|domain| registers_of(*domain) == Some(*admitted.registers()))
        }
        _ => None,
    }
}

/// The registers `domain` is entered with, if it is a user domain.
fn registers_of(domain: Domain) -> Option<Registers> {
    Registers::of(User::of(domain)?)
}

/// Whether `begin` is an owner's piece: one entered in user mode, in a user domain. Every
/// other piece is a kernel's, in its own hart's kernel.
fn is_owners(begin: &Begin) -> bool {
    match begin.piece().domain() {
        Domain::Observer(_) | Domain::Step(_) | Domain::Program(_) => true,
        Domain::HartKernel(_) => false,
    }
}

/// What `hart` runs in the slice `reading` is in.
fn runs(reading: u64, hart: Hart) -> Runs {
    at(reading).slice.runs(hart)
}

/// The first hart, in the order of the harts, that runs something in the slice `reading`
/// is in: an entry of its own. Every slice has one.
fn owner(reading: u64) -> Hart {
    Hart::ALL
        .into_iter()
        .find(|hart| runs(reading, *hart) != Runs::Nothing)
        .unwrap()
}

/// A reading in every slice of `period`: the first, a middle and the last of each.
fn readings(period: u64) -> impl Iterator<Item = u64> {
    (0..SLICES).flat_map(move |k| {
        let start = first_of(period, k);
        let end = at(start).ends.count();
        [start, (start + end) / 2, end - 1]
    })
}

/// The kernel's own piece `begin` is, if it is one.
fn kernel(begin: Begin) -> Option<Kernel> {
    match begin.which() {
        Which::Kernel(kernel) => Some(kernel),
        Which::Observer(..) | Which::Step(_) | Which::ProgramObserver(..) | Which::ProgramStep => {
            None
        }
    }
}

/// The piece after `begin` in its slice, from a reading at `reading`, as the kernel finds
/// it where each piece goes on: after a piece of the kernel's own, by `begin::after`; after
/// a piece entered in user mode, which ends by its call, the piece that call begins, by
/// `begin::at_call`.
fn next(begin: Begin, reading: u64) -> Option<Begin> {
    match begin.which() {
        Which::Kernel(kernel) => begin::after(kernel, counted(reading)),
        Which::Step(_) | Which::ProgramStep | Which::Observer(..) | Which::ProgramObserver(..) => {
            begin::at_call(begin.piece().hart(), counted(reading))
        }
    }
}

/// Every edge of `period` at which a hart may begin a piece: each slice's start, and the
/// middle of a slice in which some hart runs two entries in its halves.
fn edges(period: u64) -> impl Iterator<Item = u64> {
    (0..SLICES).flat_map(move |k| {
        let start = first_of(period, k);
        let halves = Hart::ALL
            .into_iter()
            .any(|hart| matches!(runs(start, hart), Runs::Halves(..)));
        core::iter::once(start).chain(halves.then_some(at(start).middle.count()))
    })
}

/// Every piece the clock begins in `period`, with a reading in its slice, or its half: on
/// each hart, each entry's first piece from the edge, and each piece after it as the kernel
/// finds it.
fn every_begin(period: u64) -> impl Iterator<Item = (Begin, u64)> {
    edges(period).flat_map(move |start| {
        Hart::ALL.into_iter().flat_map(move |hart| {
            let first = match begin::at_edge(hart, counted(start)) {
                Edge::Begin { begin, .. } => Some(begin),
                _ => None,
            };
            core::iter::successors(first, move |begin| next(*begin, start))
                .map(move |begin| (begin, start))
        })
    })
}

/// Every piece the clock begins in `period` that the kernel's mode runs: the kernel's own.
fn every_run_begin(period: u64) -> impl Iterator<Item = (Begin, u64)> {
    every_begin(period).filter(|(begin, _)| !is_owners(begin))
}

/// Every cause a trap can give: every exception's code the specification has room for and
/// some above them, which are none of its codes, and every interrupt's.
fn causes() -> impl Iterator<Item = u64> {
    let above = [64, CALL | 64, CALL | 1 << 32, (1 << 63) - 1];
    (0..64)
        .chain(above)
        .chain((0..64).map(|code| INTERRUPT | code))
        .chain([INTERRUPT | 64, u64::MAX])
}

#[test]
fn at_the_edge_the_counter_is_read_and_the_timer_set_before_anything_is_begun() {
    let mut count = 0;
    for period in [0, 1, 3, 6] {
        for reading in readings(period) {
            let mut machine = Double::new(reading, reading, End::Ends);
            let last = edge_on(&mut machine, owner(reading));
            let ends = at(reading).ends;
            let set = machine.first(|act| act == Act::SetTimer(ends));
            assert_eq!(machine.first(|act| act == Act::Read), Some(0), "{reading}");
            assert_eq!(set, Some(1), "{reading}");
            let begun = machine.first(|act| matches!(act, Act::OpenTimer | Act::Run(..)));
            let sent = machine.first(|act| matches!(act, Act::Send(_)));
            let drained = machine.first(|act| matches!(act, Act::Drain(_)));
            match begin::at_edge(owner(reading), counted(reading)) {
                Edge::Begin { begin, .. } => {
                    assert_eq!(begun, Some(2), "{reading}");
                    // An owner's piece is entered, once its word is compared; one of the
                    // kernel's own is run.
                    let begun = match User::of(begin.piece().domain()) {
                        Some(user) if is_owners(&begin) => Act::Held(user),
                        _ => ran(begin),
                    };
                    assert!(machine.asked().any(|act| act == begun), "{reading}");
                }
                Edge::Drain { leave, .. } => {
                    assert_eq!(drained, Some(2), "{reading}");
                    assert_eq!(machine.asked().nth(2), Some(Act::Drain(leave.now())));
                    assert_eq!(machine.count, 3, "{reading}");
                    assert!(matches!(last, Last::Wait(_)));
                }
                Edge::Send { out, .. } => {
                    assert_eq!(sent, Some(2), "{reading}");
                    assert_eq!(machine.asked().nth(2), Some(Act::Send(out.words())));
                    assert_eq!(machine.count, 3, "{reading}");
                    assert!(matches!(last, Last::Wait(_)));
                }
                Edge::Nothing { .. } | Edge::Wait { .. } => {
                    assert_eq!(machine.count, 2, "{reading}");
                    assert!(matches!(last, Last::Wait(_)));
                }
                // Not reached: the clock holds every entry it names, by `period`'s tests.
                Edge::Unscheduled => assert!(matches!(last, Last::Stop(..)), "{reading}"),
            }
            count += 1;
        }
    }
    assert_eq!(count, 4 * 3 * SLICES);
}

/// `records/briefs/135`: in the program's first look a member's hart's kernel sets its timer
/// for the slice's middle at the edge and enters its OS member for its entry for the
/// program, and at the middle sets it for the slice's end and enters the program's member;
/// a call from either begins nothing and waits for the next edge.
#[test]
fn in_the_program_s_first_look_a_member_s_hart_enters_its_two_domains_one_at_each_edge() {
    use sos_parts::program::Piece as ProgramDomain;
    let k = 2;
    for period in [1, 3] {
        let start = first_of(period, k);
        let middle = at(start).middle.count();
        let end = at(start).ends.count();
        assert_eq!(at(start).slice.is(), sos_period::SliceFor::ProgramFirstLook);
        for member in Third::ALL {
            let seat = sos_types::Seat::Member(member);
            let hart = seat.hart();
            for (reading, timer, user) in [
                (start, middle, User::Observer(seat)),
                (middle - 1, middle, User::Observer(seat)),
                (middle, end, User::Program(ProgramDomain::Observer(seat))),
                (end - 1, end, User::Program(ProgramDomain::Observer(seat))),
            ] {
                let mut machine = Double::new(reading, reading, End::Ends);
                let last = edge_on(&mut machine, hart);
                assert_eq!(entered(last), Some(user.domain()), "{member:?} {reading}");
                let want = [
                    Act::Read,
                    Act::SetTimer(edge_at(timer)),
                    Act::OpenTimer,
                    Act::References(user),
                    Act::Held(user),
                    Act::Close,
                ];
                assert!(machine.asked().eq(want), "{member:?} {reading}");
                // Its call waits: nothing follows in its half.
                let call = Trap {
                    status: FROM_USER,
                    cause: CALL,
                    at: 0x1000,
                    value: 0,
                };
                let mut machine = Double::new(reading, reading, End::Ends);
                let last = trap_on(&mut machine, hart, call);
                assert_eq!(ended(last), Ended::Wait, "{member:?} {reading}");
                assert!(machine.asked().eq([Act::Read, Act::Fired]));
            }
        }
    }
}

/// The edge at the counter's reading `count`, as the clock reckons it: a slice's end or its
/// middle.
fn edge_at(count: u64) -> EdgeAt {
    let when = at(count - 1);
    if when.middle.count() == count {
        when.middle
    } else {
        when.ends
    }
}

/// `records/briefs/115`, decided 1 and 2: the end is acted on in one place. Where H0's
/// send gives back the end asked, the edge's last act is the end of the run, with nothing
/// asked after the send; where it gives back the end not asked, the wait. No period stops
/// a hart: the edges of the seventh period and of periods long after it begin what the
/// clock names there, and none is a stop.
#[test]
fn where_the_send_asks_the_end_the_edge_ends_the_run_and_where_it_does_not_it_waits() {
    let mut sends = 0;
    for period in [2, 7, 1_000] {
        for reading in readings(period) {
            let Edge::Send { out, .. } = begin::at_edge(Hart::H0, counted(reading)) else {
                continue;
            };
            let mut machine = Double::new(reading, reading, End::GoesOn);
            machine.the_end = asked;
            let last = edge_on(&mut machine, Hart::H0);
            assert_eq!(ended(last), Ended::End, "{reading}");
            let ends = at(reading).ends;
            let acts = [Act::Read, Act::SetTimer(ends), Act::Send(out.words())];
            assert!(machine.asked().eq(acts), "{reading}");
            let mut machine = Double::new(reading, reading, End::GoesOn);
            let last = edge_on(&mut machine, Hart::H0);
            assert_eq!(ended(last), Ended::Wait, "{reading}");
            sends += 1;
        }
        for reading in readings(period).chain([u64::MAX]) {
            let mut machine = Double::new(reading, reading, End::Ends);
            let last = edge_on(&mut machine, owner(reading));
            assert_ne!(ended(last), Ended::End, "{reading}");
        }
    }
    assert!(sends >= 3, "{sends}");
}

#[test]
fn at_the_edge_a_timer_the_firmware_refuses_stops_the_machine_and_nothing_is_begun() {
    for reading in readings(2) {
        let mut machine = Double::new(reading, reading, End::GoesOn);
        machine.timer_refused = true;
        let last = edge_on(&mut machine, owner(reading));
        assert!(
            matches!(last, Last::Stop(Why::RefusedTimer, _)),
            "{reading}"
        );
        let ends = at(reading).ends;
        assert!(
            machine.asked().eq([Act::Read, Act::SetTimer(ends)]),
            "{reading}"
        );
    }
}

/// The out slice: its number in a period, after the in slice, the first look and the work of
/// the one row.
const OUT_SLICE: u64 = 5;

/// The in slice: its number in a period, the first.
const IN_SLICE: u64 = 0;

#[test]
fn the_drain_is_made_once_the_timer_is_set_with_its_leave_and_then_the_hart_waits() {
    let start = first_of(4, IN_SLICE);
    let ends = at(start).ends;
    assert_eq!(at(start).slice.is(), sos_period::SliceFor::In);
    let mut machine = Double::new(start, start, End::Ends);
    let last = edge_on(&mut machine, sos_period::IN);
    let want = [
        Act::Read,
        Act::SetTimer(ends),
        Act::Drain(Period::new(Tick::new(4)).unwrap()),
    ];
    assert!(machine.asked().eq(want));
    assert!(matches!(last, Last::Wait(_)));
}

#[test]
fn an_in_slice_s_edge_taken_in_its_second_half_drains_nothing_and_the_hart_waits() {
    let start = first_of(4, IN_SLICE);
    let end = at(start).ends.count();
    let half = start + (end - start) / 2;
    for reading in [half, half + 1, end - 1] {
        let mut machine = Double::new(reading, reading, End::Ends);
        let last = edge_on(&mut machine, sos_period::IN);
        assert!(matches!(last, Last::Wait(_)), "{reading}");
        assert!(
            machine
                .asked()
                .eq([Act::Read, Act::SetTimer(at(reading).ends)]),
            "{reading}"
        );
    }
    let mut machine = Double::new(half - 1, half - 1, End::Ends);
    let _ = edge_on(&mut machine, sos_period::IN);
    assert!(machine.asked().any(|act| matches!(act, Act::Drain(_))));
}

#[test]
fn the_send_is_made_once_the_timer_is_set_and_then_the_hart_waits_or_a_refused_row_stops() {
    let start = first_of(4, OUT_SLICE);
    let ends = at(start).ends;
    assert_eq!(at(start).slice.is(), sos_period::SliceFor::Out);
    let Edge::Send { out, .. } = begin::at_edge(sos_period::OUT, counted(start)) else {
        unreachable!()
    };
    assert_eq!(out.now(), Period::new(Tick::new(4)).unwrap());
    for refused in [false, true] {
        let mut machine = Double::new(start, start, End::Ends);
        machine.console_refused = refused;
        let last = edge_on(&mut machine, sos_period::OUT);
        let want = [Act::Read, Act::SetTimer(ends), Act::Send(out.words())];
        assert!(machine.asked().eq(want), "{refused}");
        match refused {
            false => assert!(matches!(last, Last::Wait(_))),
            true => assert!(matches!(last, Last::Stop(Why::RefusedConsole, _))),
        }
    }
}

#[test]
fn an_out_slice_s_edge_taken_in_its_second_half_sends_nothing_and_the_hart_waits() {
    let start = first_of(4, OUT_SLICE);
    let end = at(start).ends.count();
    let half = start + (end - start) / 2;
    for reading in [half, half + 1, end - 1] {
        let mut machine = Double::new(reading, reading, End::Ends);
        let last = edge_on(&mut machine, sos_period::OUT);
        assert!(matches!(last, Last::Wait(_)), "{reading}");
        assert!(
            machine
                .asked()
                .eq([Act::Read, Act::SetTimer(at(reading).ends)]),
            "{reading}"
        );
    }
    // The last reading of the first half sends.
    let mut machine = Double::new(half - 1, half - 1, End::Ends);
    let _ = edge_on(&mut machine, sos_period::OUT);
    assert!(machine.asked().any(|act| matches!(act, Act::Send(_))));
}

#[test]
fn a_piece_opens_the_timer_before_it_reads_memory_or_the_clock() {
    let mut count = 0;
    for (begin, reading) in every_run_begin(2) {
        for end in [
            End::GoesOn,
            End::Ends,
            End::Stopped(Stop::Outside(Name::Round(Hart::H0))),
        ] {
            let mut machine = Double::new(reading, reading, end);
            let _ = piece_on(&mut machine, begin);
            let want = [Act::OpenTimer, ran(begin), Act::Read];
            assert!(machine.asked().take(3).eq(want), "{begin:?} {end:?}");
        }
        count += 1;
    }
    // Each doing's check and fill and copy, and every vote, record and repair slice's
    // first piece; and the program's doing's two and its vote, record and repair's kernel's
    // pieces (`records/briefs/135`).
    assert_eq!(count, KERNEL_RUNS);
}

/// How many pieces of either scope the kernel's mode runs in a period: each doing's check
/// and fill and copy, and every vote, record and repair's kernel's piece, of the kernel's
/// scope and of the program's.
const KERNEL_RUNS: usize = 2 * 2 + 4 + 4 + 4 + 2 + 4 + 4 + 4;

/// How many pieces entered in user mode the clock begins in a period, from each edge: every
/// look, each doing's step and each member's step 4; and of the program's, its
/// coordinator's first look, from the edge and again from the middle of its slice, each
/// member's entry for it and its members' first looks, its step, and its four second looks.
const OWNERS: usize = 4 + 4 + 2 + 3 + 2 + 3 + 3 + 1 + 4;

/// Whether `begin` is begun afresh by the routine between two pieces: past its entry's
/// first piece, or the first piece of the program's entry that the kernel's scope's ends
/// begin in the vote, the record and a repair; and not by an edge.
fn begun_afresh(begin: &Begin, reading: u64) -> bool {
    begin.words().place.get() > 0
        || matches!(
            runs(reading, begin.piece().hart()),
            Runs::Then(_, program) if begin.piece().entry() == Scoped::Program(program)
        )
}

#[test]
fn after_a_piece_the_reading_is_made_before_the_next_is_chosen() {
    let mut afresh_count = 0;
    for (begin, reading) in every_run_begin(3) {
        let next_slice = at(reading).ends.count();
        for later in [reading, next_slice, reading + PERIOD_LEN] {
            // The counter reads `later` only after the run: a choice made from the edge's
            // reading would not see it.
            let mut machine = Double::new(later, later, End::GoesOn);
            let last = piece_on(&mut machine, begin);
            let want = begin::after(kernel(begin).unwrap(), counted(later)).map(Begin::words);
            assert_eq!(afresh_or_wait(last), Ok(want), "{begin:?} {later}");
            afresh_count += usize::from(want.is_some());
        }
    }
    // Each step after its check and fill, the program's among them, each member's step 4
    // after its hart's repair, and the program's vote, record and repair after the kernel's
    // scope's, from a reading in its own slice. A copy follows a step, which the kernel's
    // mode does not run.
    // On a member's hart the program's repair follows the member's call, not the kernel's
    // piece: so of the repairs, H0's alone.
    assert_eq!(afresh_count, 3 + 3 + 4 + 4 + 1);
}

#[test]
fn every_try_with_no_next_piece_ends_in_the_wait() {
    // A piece whose entry goes on past its slice, and one whose entry ends with no entry
    // of its hart's after it in the slice.
    for (begin, reading) in every_run_begin(2) {
        let left = at(reading).ends.count();
        let mut machine = Double::new(left, left, End::GoesOn);
        assert!(
            matches!(piece_on(&mut machine, begin), Last::Wait(_)),
            "{begin:?}"
        );
        let mut machine = Double::new(reading, reading, End::Ends);
        let last = piece_on(&mut machine, begin);
        let want = begin::past(begin, counted(reading)).map(Begin::words);
        assert_eq!(afresh_or_wait(last), Ok(want), "{begin:?}");
    }
    // The edge in period 0, and the out slice's edge taken in its second half.
    let late = at(first_of(1, OUT_SLICE)).ends.count() - 1;
    for reading in [0, PERIOD_LEN - 1, late] {
        let mut machine = Double::new(reading, reading, End::Ends);
        assert!(
            matches!(edge_on(&mut machine, owner(reading)), Last::Wait(_)),
            "{reading}"
        );
    }
    // Words behind the clock: the reading is in the next slice.
    for (begin, reading) in every_begin(2).filter(|(begin, _)| begin.words().place.get() > 0) {
        let later = at(reading).ends.count();
        let mut machine = Double::new(later, 0, End::Ends);
        let last = afresh_on(&mut machine, begin.piece().hart(), begin.words());
        assert!(matches!(last, Last::Wait(_)));
        assert!(machine.asked().eq([Act::Read]));
    }
}

#[test]
fn a_kernel_piece_the_store_stopped_stops_the_machine_with_its_words_and_reason() {
    let stop = Stop::Refused(Name::Round(Hart::H2));
    let mut count = 0;
    for (begin, reading) in every_begin(2) {
        if is_owners(&begin) {
            continue;
        }
        let mut machine = Double::new(reading, reading, End::Stopped(stop));
        let last = piece_on(&mut machine, begin);
        assert_eq!(store_stop(last), Some((begin.words(), stop)), "{begin:?}");
        count += 1;
    }
    assert_eq!(count, KERNEL_RUNS);
}

#[test]
fn where_the_routine_between_two_pieces_enters_the_clock_is_read_before_anything_is_begun() {
    let mut count = 0;
    for (begin, reading) in every_begin(2).filter(|(begin, _)| begin.words().place.get() > 0) {
        let words = begin.words();
        // The clock agrees: read, then the piece, timer first; a step is entered, after
        // its word is compared, and anything else is run.
        let mut machine = Double::new(reading, reading, End::Ends);
        let last = afresh_on(&mut machine, begin.piece().hart(), words);
        if is_owners(&begin) {
            let user = User::of(begin.piece().domain()).unwrap();
            assert_eq!(entered(last), Some(user.domain()), "{begin:?}");
            let want = [
                Act::Read,
                Act::OpenTimer,
                Act::References(user),
                Act::Held(user),
                Act::Close,
            ];
            assert!(machine.asked().eq(want), "{begin:?}");
        } else {
            assert!(matches!(last, Last::Wait(_)));
            let want = [Act::Read, Act::OpenTimer, ran(begin), Act::Read, Act::Close];
            assert!(machine.asked().eq(want), "{begin:?}");
        }
        // The words ahead of the clock, a reading in the slice before, its last: read,
        // nothing begun, a stop.
        let early = reading - 1;
        let mut machine = Double::new(early, early, End::Ends);
        let last = afresh_on(&mut machine, begin.piece().hart(), words);
        assert!(
            matches!(
                last,
                Last::Stop(Why::Unbegun(said, Unbegun::Ahead { reading }), _)
                    if said == words && reading == early
            ),
            "{begin:?}"
        );
        assert!(machine.asked().eq([Act::Read]), "{begin:?}");
        count += 1;
    }
    // Each doing's step and copy and each member's step 4; and the program's step and copy
    // and each member's hart's kernel's repair for it after its references.
    assert_eq!(count, 2 * 2 + 3 + 2 + 3);
}

#[test]
fn an_owner_s_piece_opens_the_timer_and_compares_its_references_and_then_its_first_table_before_it_is_entered(
) {
    let mut count = 0;
    for (begin, reading) in every_begin(2) {
        let mut machine = Double::new(reading, reading, End::Ends);
        let last = piece_on(&mut machine, begin);
        match begin.piece().domain() {
            Domain::HartKernel(_) => {
                assert!(afresh_or_wait(last).is_ok(), "{begin:?}");
            }
            domain @ (Domain::Observer(_) | Domain::Step(_) | Domain::Program(_)) => {
                let user = User::of(domain).unwrap();
                assert_eq!(entered(last), Some(domain), "{begin:?}");
                let want = [
                    Act::OpenTimer,
                    Act::References(user),
                    Act::Held(user),
                    Act::Close,
                ];
                assert!(machine.asked().eq(want), "{begin:?}");
                count += 1;
            }
        }
    }
    assert_eq!(count, OWNERS);
}

/// Where the comparison with the references finds no registers to enter the domain with,
/// which the layout never gives, the hart stops, naming the domain, with interrupts closed
/// again: its first table is not compared, and nothing is entered (`records/briefs/71`,
/// decided 5).
#[test]
fn a_domain_the_references_give_no_way_into_stops_the_hart_and_its_first_table_is_not_compared() {
    let mut count = 0;
    for (begin, reading) in every_begin(2) {
        let Some(user) = User::of(begin.piece().domain()) else {
            continue;
        };
        let mut machine = Double::new(reading, reading, End::Ends);
        machine.no_way_in = true;
        let last = piece_on(&mut machine, begin);
        assert_eq!(ended(last), Ended::NoWayIn(user), "{begin:?}");
        let want = [Act::OpenTimer, Act::References(user), Act::Close];
        assert!(machine.asked().eq(want), "{begin:?}");
        count += 1;
    }
    assert_eq!(count, OWNERS);
}

#[test]
fn begun_at_the_edge_or_afresh_every_owner_s_piece_is_entered_and_only_the_kernel_s_own_run() {
    let mut entered_here = 0;
    for (begin, reading) in every_begin(2) {
        let mut machine = Double::new(reading, reading, End::Ends);
        // An entry's first piece is begun at the edge; every later piece afresh, and the
        // first of the program's entry that the kernel's scope's ends begin.
        let last = if begun_afresh(&begin, reading) {
            afresh_on(&mut machine, begin.piece().hart(), begin.words())
        } else {
            edge_on(&mut machine, begin.piece().hart())
        };
        if is_owners(&begin) {
            assert_eq!(entered(last), Some(begin.piece().domain()), "{begin:?}");
            assert!(!machine.asked().any(|act| matches!(act, Act::Run(..))));
            entered_here += 1;
        } else {
            assert_eq!(entered(last), None, "{begin:?}");
            assert!(machine.asked().any(|act| act == ran(begin)), "{begin:?}");
        }
    }
    assert_eq!(entered_here, OWNERS);
}

/// A first table that differs from the one boot builds: one bit of each entry, every bit of
/// the entry for the kernel's region, that entry zero and every bit set, the check's leaf
/// of a gigabyte for user mode in the fourth entry, and a table that cannot be read.
fn differing() -> impl Iterator<Item = Held> {
    let kernel = Region::Kernel.entry();
    let one_bit = (0..ENTRIES).map(|index| Held::Changed {
        index,
        with: 1 << (index % 64),
    });
    let kernel_bits = (0..64).map(move |bit| Held::Changed {
        index: kernel,
        with: 1 << bit,
    });
    let leaf = Held::Set {
        index: 3,
        word: (0x8000_0000 >> 12 << 10) | 0b1101_1111,
    };
    let words = [0, u64::MAX].map(|word| Held::Set {
        index: kernel,
        word,
    });
    one_bit
        .chain(kernel_bits)
        .chain(words)
        .chain([leaf, Held::Unread])
}

#[test]
fn a_first_table_that_differs_in_any_entry_or_cannot_be_read_leads_to_the_wait_and_to_no_register_written(
) {
    let mut count = 0;
    for held in differing() {
        for (begin, reading) in every_begin(2) {
            let Some(user) = User::of(begin.piece().domain()) else {
                continue;
            };
            let mut machine = Double::new(reading, reading, End::Ends);
            machine.held = held;
            let last = piece_on(&mut machine, begin);
            let then = refused_then(begin, reading);
            assert_eq!(ended(last), then, "{held:?} {begin:?}");
            // Its entry ends: the counter read again, and the wait, or the first piece of
            // its hart's entry after it in the slice, begun afresh.
            let want: &[Act] = if then == Ended::Wait {
                &[
                    Act::OpenTimer,
                    Act::References(user),
                    Act::Held(user),
                    Act::Read,
                    Act::Close,
                ]
            } else {
                &[
                    Act::OpenTimer,
                    Act::References(user),
                    Act::Held(user),
                    Act::Read,
                ]
            };
            assert!(
                machine.asked().eq(want.iter().copied()),
                "{held:?} {begin:?}"
            );
            count += 1;
        }
    }
    assert_eq!(count, (ENTRIES + 64 + 4) * OWNERS);
}

#[test]
fn the_first_table_parts_and_the_link_give_leads_to_the_registers_of_that_domain_alone() {
    for (begin, reading) in every_begin(2) {
        let Some(user) = User::of(begin.piece().domain()) else {
            continue;
        };
        let mut machine = Double::new(reading, reading, End::Ends);
        let last = piece_on(&mut machine, begin);
        let registers = Registers::of(user).unwrap();
        assert_eq!(ended(last), Ended::Enter(registers), "{begin:?}");
    }
}

#[test]
fn a_trap_from_user_mode_reads_the_counter_and_then_the_flag_before_anything_else() {
    for cause in causes() {
        for fired in [Fired::Yes, Fired::No] {
            for reading in readings(2) {
                let mut machine = Double::new(reading, reading, End::Ends);
                machine.fired = fired;
                let this = Trap {
                    status: FROM_USER,
                    cause,
                    at: 0x1000,
                    value: 0,
                };
                let _ = trap_on(&mut machine, owner(reading), this);
                let mut asked = machine.asked();
                assert_eq!(asked.next(), Some(Act::Read), "{cause:#x} {fired:?}");
                assert_eq!(asked.next(), Some(Act::Fired), "{cause:#x} {fired:?}");
                assert!(!asked.any(|act| act == Act::Fired), "{cause:#x} {fired:?}");
            }
        }
    }
}

#[test]
fn a_trap_from_supervisor_mode_reads_neither_the_counter_nor_the_flag_for_itself() {
    for cause in causes() {
        for reading in readings(2) {
            let mut machine = Double::new(reading, reading, End::Ends);
            let this = Trap {
                status: FROM_SUPERVISOR,
                cause,
                at: 0x8020_1234,
                value: 0,
            };
            let last = trap_on(&mut machine, owner(reading), this);
            assert!(!machine.asked().any(|act| act == Act::Fired), "{cause:#x}");
            if cause != TIMER_CAUSE {
                assert_eq!(machine.count, 0, "{cause:#x}");
                assert!(matches!(ended(last), Ended::Trap { .. }), "{cause:#x}");
            }
        }
    }
}

#[test]
fn each_kind_of_trap_leads_to_its_act_and_no_other() {
    let mut kinds = [0; 4];
    for status in [FROM_SUPERVISOR, FROM_USER] {
        for cause in causes() {
            for fired in [Fired::Yes, Fired::No] {
                for reading in [0, 1, 3, 6, 7].into_iter().flat_map(readings) {
                    let this = Trap {
                        status,
                        cause,
                        at: 0x1234,
                        value: 0x5678,
                    };
                    let mut machine = Double::new(reading, reading, End::Ends);
                    machine.fired = fired;
                    let last = ended(trap_on(&mut machine, owner(reading), this));
                    // What the trap is, and the acts it reads that by.
                    let (origin, read) = match Mode::before(status) {
                        Mode::Supervisor => (Origin::Supervisor, 0),
                        Mode::User => {
                            let reading = counted(reading);
                            (Origin::User { reading, fired }, 2)
                        }
                    };
                    let after = || machine.asked().skip(read);
                    // The same act, made alone on a machine of its own.
                    let mut alone = Double::new(reading, reading, End::Ends);
                    match trapped::taken(owner(reading), cause, origin) {
                        Taken::Edge => {
                            kinds[0] += 1;
                            let want = ended(edge_on(&mut alone, owner(reading)));
                            assert_eq!(last, want, "{cause:#x} {origin:?}");
                            assert!(after().eq(alone.asked()), "{cause:#x} {origin:?}");
                        }
                        Taken::Next(next) => {
                            kinds[1] += 1;
                            let want = ended(piece_on(&mut alone, next));
                            assert_eq!(last, want, "{cause:#x} {origin:?}");
                            assert!(after().eq(alone.asked()), "{cause:#x} {origin:?}");
                        }
                        Taken::Wait | Taken::Ended => {
                            kinds[2] += 1;
                            assert_eq!(last, Ended::Wait, "{cause:#x} {origin:?}");
                            assert_eq!(after().count(), 0, "{cause:#x} {origin:?}");
                        }
                        Taken::Stop => {
                            kinds[3] += 1;
                            let want = Ended::Trap {
                                cause,
                                at: 0x1234,
                                value: 0x5678,
                            };
                            assert_eq!(last, want, "{cause:#x} {origin:?}");
                            assert_eq!(after().count(), 0, "{cause:#x} {origin:?}");
                        }
                    }
                }
            }
        }
    }
    // Every kind was met.
    assert!(kinds.iter().all(|count| *count > 0), "{kinds:?}");
}

#[test]
fn an_exception_from_user_mode_with_the_timer_not_fired_ends_the_piece_whatever_its_code() {
    let mut count = 0;
    for cause in causes().filter(|cause| cause & INTERRUPT == 0 && *cause != CALL) {
        for reading in readings(2) {
            let mut machine = Double::new(reading, reading, End::Ends);
            let this = Trap {
                status: FROM_USER,
                cause,
                at: 0x1000,
                value: 8,
            };
            let last = trap_on(&mut machine, owner(reading), this);
            assert_eq!(ended(last), Ended::Wait, "{cause:#x}");
            assert!(machine.asked().eq([Act::Read, Act::Fired]), "{cause:#x}");
            count += 1;
        }
    }
    assert_eq!(count, (64 + 4 - 1) * 3 * usize::try_from(SLICES).unwrap());
}

/// Every owner's piece of the kernel's scope the clock begins in period 2, with a reading
/// in its slice, and the user domain it is entered in: every look, each doing's step, and
/// each member's step 4. The program's pieces are held to the OS members' references by
/// tests of their own.
fn every_owner_s_begin() -> impl Iterator<Item = (Begin, u64, User)> {
    every_begin(2).filter_map(|(begin, reading)| {
        let ScopedPiece::Kernel(_) = begin.piece() else {
            return None;
        };
        User::of(begin.piece().domain()).map(|user| (begin, reading, user))
    })
}

/// How a try ends where `begin`, a user piece, is refused at `reading`: the first piece of
/// its hart's entry after it in the slice begun afresh, or the wait.
fn refused_then(begin: Begin, reading: u64) -> Ended {
    match begin::past(begin, counted(reading)) {
        Some(next) => Ended::Afresh(next.words()),
        None => Ended::Wait,
    }
}

/// Every way the script can change `user`'s code or page table and its references, each
/// with whether the domain may still be entered: one reference changed, two alike, two
/// apart, the thing changed, and the thing and one reference alike, for each kind.
fn changes(user: User) -> impl Iterator<Item = (Answers, bool)> {
    let pairs = [
        (Third::Zero, Third::One),
        (Third::Zero, Third::Two),
        (Third::One, Third::Two),
    ];
    Kind::ALL.into_iter().flat_map(move |kind| {
        let thing = Fixed::of(user.owner().unwrap(), kind).unwrap();
        let reference = move |member| Name::Reference { member, of: thing };
        let script = |changed| Answers {
            changed,
            stops_at: None,
        };
        let one = Third::ALL.map(|m| (script([Some((reference(m), 1)), None]), true));
        let alike = pairs.map(|(a, b)| {
            let changed = [Some((reference(a), 1)), Some((reference(b), 1))];
            (script(changed), false)
        });
        let apart = pairs.map(|(a, b)| {
            let changed = [Some((reference(a), 1)), Some((reference(b), 2))];
            (script(changed), false)
        });
        let the_thing = (script([Some((Name::Fixed(thing), 1)), None]), false);
        let with_one = Third::ALL.map(|m| {
            let changed = [Some((Name::Fixed(thing), 1)), Some((reference(m), 1))];
            (script(changed), false)
        });
        one.into_iter()
            .chain(alike)
            .chain(apart)
            .chain([the_thing])
            .chain(with_one)
    })
}

#[test]
fn every_kind_of_piece_is_entered_only_where_its_code_and_page_table_each_equal_two_references() {
    let mut count = 0;
    for (begin, reading, user) in every_owner_s_begin() {
        for (answers, enters) in changes(user) {
            let mut machine = Double::new(reading, reading, End::Ends);
            machine.answers = answers;
            let last = piece_on(&mut machine, begin);
            if enters {
                let registers = Registers::of(user).unwrap();
                assert_eq!(
                    ended(last),
                    Ended::Enter(registers),
                    "{begin:?} {answers:?}"
                );
            } else {
                let want = refused_then(begin, reading);
                assert_eq!(ended(last), want, "{begin:?} {answers:?}");
            }
            count += 1;
        }
    }
    // Every look, each doing's step and each member's step 4; for code and page table,
    // three references alone, three pairs alike and three apart, the thing, and the thing
    // with each reference.
    assert_eq!(count, (4 + 4 + 2 + 3) * 2 * (3 + 3 + 3 + 1 + 3));
}

#[test]
fn a_domain_refused_is_not_entered_its_first_table_is_not_read_and_no_register_is_written() {
    for (begin, reading, user) in every_owner_s_begin() {
        for (answers, enters) in changes(user) {
            if enters {
                continue;
            }
            for way in [Start::Edge, Start::Afresh] {
                let mut machine = Double::new(reading, reading, End::Ends);
                machine.answers = answers;
                let last = match way {
                    Start::Edge => piece_on(&mut machine, begin),
                    Start::Afresh if begin.words().place.get() > 0 => {
                        afresh_on(&mut machine, begin.piece().hart(), begin.words())
                    }
                    Start::Afresh => continue,
                };
                // Its entry ends: the wait, or the first piece of the hart's entry after it
                // in the slice, begun afresh, the counter read again for it.
                let then = refused_then(begin, reading);
                assert_eq!(ended(last), then, "{begin:?} {answers:?}");
                let compared = machine.first(|act| matches!(act, Act::References(_)));
                assert!(compared.is_some(), "{begin:?}");
                assert!(machine.asked().all(|act| !matches!(act, Act::Held(_))));
                let tail = machine
                    .asked()
                    .skip_while(|act| *act != Act::References(user));
                let want: &[Act] = if then == Ended::Wait {
                    &[Act::References(user), Act::Read, Act::Close]
                } else {
                    &[Act::References(user), Act::Read]
                };
                assert!(tail.eq(want.iter().copied()), "{begin:?}");
            }
        }
    }
}

/// How a piece is begun in the test above: by the edge's own `piece`, or afresh.
#[derive(Clone, Copy)]
enum Start {
    Edge,
    Afresh,
}

#[test]
fn the_references_are_compared_before_the_first_table_every_time_and_nothing_is_kept() {
    for (begin, reading, user) in every_owner_s_begin() {
        let mut machine = Double::new(reading, reading, End::Ends);
        let first = piece_on(&mut machine, begin);
        let again = piece_on(&mut machine, begin);
        assert_eq!(ended(first), ended(again), "{begin:?}");
        let references: usize = machine
            .asked()
            .filter(|act| *act == Act::References(user))
            .count();
        assert_eq!(references, 2, "{begin:?}");
        let order: [Option<usize>; 2] = [
            machine.first(|act| act == Act::References(user)),
            machine.first(|act| act == Act::Held(user)),
        ];
        assert!(order[0] < order[1], "{begin:?}");
    }
}

#[test]
fn a_comparison_the_store_stops_stops_the_machine_with_the_piece_s_words_and_reason() {
    for (begin, reading, user) in every_owner_s_begin() {
        for kind in Kind::ALL {
            let thing = Name::Fixed(Fixed::of(user.owner().unwrap(), kind).unwrap());
            let mut machine = Double::new(reading, reading, End::Ends);
            machine.answers = Answers {
                changed: [None, None],
                stops_at: Some(thing),
            };
            let last = piece_on(&mut machine, begin);
            let want = Some((begin.words(), Stop::Refused(thing)));
            assert_eq!(store_stop(last), want, "{begin:?} {kind:?}");
            assert!(machine.asked().all(|act| !matches!(act, Act::Held(_))));
        }
    }
}

#[test]
fn every_kind_of_piece_is_held_to_its_references_over_the_pages_at_each_level() {
    let mut pages = Some(changed::booted());
    let mut count = 0;
    for (begin, reading, user) in every_owner_s_begin() {
        for (thing, place, at) in changed::places(user) {
            for change in changed::changes() {
                let mut memory = pages.take().unwrap();
                changed::turn(&mut memory, thing, change, at);
                let mut machine = Double::new(reading, reading, End::Ends);
                machine.pages = Some(memory);
                let last = piece_on(&mut machine, begin);
                let mut memory = machine.pages.take().unwrap();
                changed::turn(&mut memory, thing, change, at);
                pages = Some(memory);
                let want = if changed::still_agreed(change) {
                    Ended::Enter(Registers::of(user).unwrap())
                } else {
                    refused_then(begin, reading)
                };
                assert_eq!(ended(last), want, "{begin:?} {place} {change:?}");
                count += 1;
            }
        }
    }
    // Every look, each doing's step and each member's step 4; five bytes of each domain's
    // things, two of its code and one at each level of its page table; fourteen changes.
    assert_eq!(count, (4 + 4 + 2 + 3) * 5 * 14);
    assert!(
        pages.unwrap() == changed::booted(),
        "every change was put back"
    );
}

/// The kernel and the simulator ask one thing: over the same pages, with each change to a
/// user domain's code or page table at each level or to their references, the order
/// enters a user piece exactly where `period::begins`, which the simulator and every run
/// with no user mode ask just before the piece, says it is entered, and waits exactly where
/// it says it is not.
#[test]
fn the_order_enters_a_user_piece_exactly_where_period_s_begins_says_it_is_entered() {
    let mut pages = Some(changed::booted());
    let mut count = [0; 2];
    for (begin, reading, user) in every_owner_s_begin() {
        for (thing, place, at) in changed::places(user) {
            for change in changed::changes() {
                let mut memory = pages.take().unwrap();
                changed::turn(&mut memory, thing, change, at);
                let ScopedPiece::Kernel(piece) = begin.piece() else {
                    unreachable!("{begin:?} is the kernel's scope's")
                };
                let begins = sos_period::begins(&Memory::without_device(&mut memory), piece);
                let mut machine = Double::new(reading, reading, End::Ends);
                machine.pages = Some(memory);
                let last = piece_on(&mut machine, begin);
                let mut memory = machine.pages.take().unwrap();
                changed::turn(&mut memory, thing, change, at);
                pages = Some(memory);
                let begins = begins.unwrap();
                assert_ne!(begins, Begins::Runs, "{begin:?}");
                let entered = begins == Begins::Entered;
                let want = if entered {
                    Ended::Enter(Registers::of(user).unwrap())
                } else {
                    refused_then(begin, reading)
                };
                assert_eq!(ended(last), want, "{begin:?} {place} {change:?}");
                count[usize::from(!entered)] += 1;
            }
        }
    }
    // Every look, each doing's step and each member's step 4; five bytes of each domain's
    // things; fourteen changes, of which none and one reference alone are entered.
    assert_eq!(count, [(4 + 4 + 2 + 3) * 5 * 4, (4 + 4 + 2 + 3) * 5 * 10]);
    assert!(
        pages.unwrap() == changed::booted(),
        "every change was put back"
    );
}

#[test]
fn at_the_edge_of_a_slice_that_is_another_hart_s_a_kernel_sets_its_timer_and_waits_through_it() {
    let mut waits = 0;
    for reading in readings(2) {
        let ends = at(reading).ends;
        for hart in Hart::ALL
            .into_iter()
            .filter(|hart| runs(reading, *hart) == Runs::Nothing)
        {
            let mut machine = Double::new(reading, reading, End::GoesOn);
            let last = edge_on(&mut machine, hart);
            assert!(matches!(last, Last::Wait(_)), "{hart:?} {reading}");
            assert!(
                machine.asked().eq([Act::Read, Act::SetTimer(ends)]),
                "{hart:?} {reading}"
            );
            waits += 1;
        }
    }
    // At three readings of each slice, the harts with nothing there: H1 and H3 in the work,
    // three in the program's work, three in each repair slice, three in the out slice and
    // three in the in slice.
    assert_eq!(waits, 3 * (2 + 3 + 4 * 3 + 3 + 3));
}

/// The order a begun kernel makes its acts in: its programs looked at, one reading, its
/// timer set to the start of the next whole period that reading is not in, and the wait,
/// which takes what the look gave. It says nothing: no kernel prints a line (`edge.md`,
/// "Once boot is over, a kernel sends rows and nothing else").
#[test]
fn a_begun_kernel_looks_at_its_programs_sets_its_timer_to_the_next_period_and_says_nothing() {
    for hart in Hart::ALL {
        for reading in [0, 1, PERIOD_LEN - 1, PERIOD_LEN, first_of(3, 1)] {
            let mut machine = Double::on(hart, reading, reading, End::Ends);
            let last = begun(&mut machine, Shut).last();
            assert!(matches!(last, Last::Wait(_)), "{hart:?} {reading}");
            let next = sos_clock::start_after(counted(reading));
            assert_eq!(
                next.count(),
                (reading / PERIOD_LEN + 1) * PERIOD_LEN,
                "{reading}"
            );
            let want = [Act::Programs, Act::Read, Act::SetTimer(next)];
            assert!(machine.asked().eq(want), "{hart:?} {reading}");
        }
    }
}

/// A timer the firmware refuses and a program not in its pages each stop a begun kernel's
/// hart, for that reason, with interrupts closed as the stop takes them; a timer set waits.
/// A console that refuses every line changes nothing: a begun kernel writes none.
#[test]
fn a_begun_kernel_whose_timer_or_programs_are_refused_stops_and_only_then() {
    for hart in Hart::ALL {
        let mut machine = Double::on(hart, 5, 5, End::Ends);
        machine.timer_refused = true;
        let last = begun(&mut machine, Shut).last();
        assert!(
            matches!(last, Last::Stop(Why::RefusedTimer, Shut)),
            "{hart:?}"
        );
        assert_eq!(machine.count, 3);

        let mut machine = Double::on(hart, 5, 5, End::Ends);
        machine.console_refused = true;
        let last = begun(&mut machine, Shut).last();
        assert!(matches!(last, Last::Wait(_)), "{hart:?}");
        assert_eq!(machine.count, 3);

        let mut machine = Double::on(hart, 5, 5, End::Ends);
        machine.laid = false;
        let last = begun(&mut machine, Shut).last();
        assert!(
            matches!(last, Last::Stop(Why::ProgramNotLaid { .. }, Shut)),
            "{hart:?}"
        );
        assert!(machine.asked().eq([Act::Programs]));
    }
}

/// Every try that opened the timer closes interrupts again, once, as its last act, before
/// it ends in the wait, a stop or an entry; and the next piece begun afresh is handed on
/// with the timer open, the routine between two pieces closing it itself. A try that never
/// opened it never closes it.
#[test]
fn a_try_that_opened_the_timer_closes_it_last_before_a_wait_a_stop_or_an_entry() {
    let mut tried = [0; 4];
    for period in [2, 6] {
        for (begin, reading) in every_begin(period) {
            let later = at(reading).ends.count();
            let stop = Stop::Refused(Name::Round(Hart::H1));
            for (end, then) in [
                (End::GoesOn, reading),
                (End::GoesOn, later),
                (End::Ends, reading),
                (End::Stopped(stop), reading),
            ] {
                let mut machine = Double::new(then, then, end);
                let last = piece_on(&mut machine, begin);
                let opened = machine.asked().filter(|act| *act == Act::OpenTimer).count();
                let closed = machine.asked().filter(|act| *act == Act::Close).count();
                assert_eq!(opened, 1, "{begin:?} {end:?}");
                match last {
                    Last::Afresh(_) => {
                        assert_eq!(closed, 0, "{begin:?}");
                        tried[0] += 1;
                    }
                    Last::Wait(_) | Last::Stop(..) | Last::Enter(..) => {
                        assert_eq!(closed, 1, "{begin:?} {end:?}");
                        assert_eq!(machine.asked().last(), Some(Act::Close), "{begin:?}");
                        let at = |act| machine.first(|asked| asked == act);
                        assert!(at(Act::OpenTimer) < at(Act::Close), "{begin:?}");
                        let kind = match last {
                            Last::Wait(_) => 1,
                            Last::Stop(..) => 2,
                            _ => 3,
                        };
                        tried[kind] += 1;
                    }
                    Last::End(_) => unreachable!("a piece never ends the run: {begin:?}"),
                }
            }
        }
    }
    assert!(tried.iter().all(|count| *count > 0), "{tried:?}");
    // A trap that begins nothing, the send, a wait through another's slice: no opening,
    // no closing.
    for reading in readings(3) {
        for hart in Hart::ALL {
            let mut machine = Double::new(reading, reading, End::Ends);
            let last = edge_on(&mut machine, hart);
            if runs(reading, hart) == Runs::Nothing {
                assert!(matches!(last, Last::Wait(_)));
                assert!(!machine.asked().any(|act| act == Act::Close), "{hart:?}");
            }
        }
    }
}

/// A piece of a user domain another hart enters, handed to a kernel, enters nothing and
/// compares nothing: its kernel holds no words of that domain's first table, so it can
/// make no expected table of it, and its hart stops.
#[test]
fn a_kernel_handed_a_piece_of_a_domain_another_hart_enters_compares_nothing_and_stops() {
    let mut count = 0;
    for (begin, reading) in every_begin(2) {
        let Some(user) = User::of(begin.piece().domain()) else {
            continue;
        };
        let its = begin.piece().hart();
        for hart in Hart::ALL.into_iter().filter(|hart| *hart != its) {
            let mut machine = Double::on(hart, reading, reading, End::Ends);
            let last = piece(&mut machine, Shut, begin);
            assert_eq!(ended(last), Ended::NoWayIn(user), "{hart:?} {begin:?}");
            assert!(
                machine.asked().eq([Act::OpenTimer, Act::Close]),
                "{hart:?} {begin:?}"
            );
            count += 1;
        }
    }
    // Every piece entered in user mode, on three harts each.
    assert_eq!(count, OWNERS * 3);
}
