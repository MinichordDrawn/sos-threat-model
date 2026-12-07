//! The run of one fault: the one function that knows how a run goes. `simulator.md`, "A
//! run": from boot, no clean period, one or two; then the fault's
//! period, with the fault; then eight periods with no other fault, and a stopped hart
//! stays stopped. After those eight the run is given four more: the fault run types the
//! end key in each of them, once where the menu is shown and once more in the next period
//! where a program was, and a run ends at the last it was given, or earlier, right after a
//! send that asks the end, with no entry after it (`records/briefs/114`, decided 2 and 4;
//! `138`, decided 6). In the share of runs typed so that the menu's mark is on `exit` when
//! the fault lands ([`on_exit`]), a choosing key drawn after the fault's period may choose
//! `exit` and end the run before the eight (`records/briefs/144`, "What to build", 3).
//!
//! An owner doing wrong does wrong in one entry only: its change lands in its piece of the
//! fault's period just after the comparison has let the piece in, as a change landing
//! while the piece runs does on the machine, and there it does what the fault says. Every
//! later entry of it is run by the rules, and the comparison before its piece decides, as
//! on the machine: it is not entered while its code or page table differs from two or more
//! of the references, and once repair has put that right it is entered and does right.
//!
//! Every period runs the schedule phase by phase. Within a phase the entries run in
//! schedule order, but where the fault lands between them, when the ones it names run
//! first, and around the look a wrong observer does wrong in, when the other looks it
//! names run first. The drain is first in every period: no place has a look run before it. Everything the run gives back is plain data, in [`Run`].

use crate::note::{Drains, Found, Note, Read, Run, Sends, Step};
use crate::one::{
    Clean, Cut, Leave, Lie, Look, MemberEntry, OneFault, Spoils, StopAt, What, WrongLook,
};
use crate::outcome::{Did, Limit, Outcome};
use crate::place::{entries_of, Between, Place};
use crate::scoped::one::ScopedFault;
use crate::{draw, Entry, Fault, Hand, Handed, Leaves, Machine, Phase, Piece, Told, Typed};
use core::cmp::Ordering;
use sos_parts::fixed::{Fixed, Kind, Owner};
use sos_parts::input::{CopyId, Input, COPIES, INPUT_LEN};
use sos_parts::kernel_part::{KernelPart, KERNEL_PART_LEN};
use sos_parts::map::Name;
use sos_parts::tables::{self, Doing, Row, PARTS};
use sos_parts::take::ToTake;
use sos_types::{
    Finding, Hart, Instance, Part, Round, Seat, Third, Tick, Verdict, HARTS, PATTERN, ROUND_LEN,
};

/// How many periods run after the fault's.
pub const AFTER: u64 = 8;

/// The period, counted after the fault's, from which the fault run types the end key: the
/// first after the eight the judge holds a run to coming back in, so that every rule is
/// judged over the eight as before (`records/briefs/114`, decided 4).
pub const END_TYPED: u64 = AFTER + 1;

/// How many periods after the fault's a run is given: the eight; the end's period, whose
/// end key brings a program's screen back to the menu, or chooses `exit` from the menu;
/// the next, whose end key chooses `exit` where the first brought the menu back; the one
/// whose send asks the end where nothing kept it from being recorded; and one more for a
/// device that held sixteen bytes or more before the end key. A run ends at the last of
/// them, or earlier, where a send asks the end.
pub const GIVEN: u64 = END_TYPED + 3;

/// The most periods a run has: the most clean periods, the fault's and the [`GIVEN`]
/// after it.
pub const PERIODS: usize = 2 + 1 + 12;

// The most clean periods are two, and the periods given after the fault's twelve: a change to
// either is met here.
const _: () = assert!(GIVEN == 12 && PERIODS == 2 + 1 + 12);

/// What is typed in each period of the run of the fault at `index`, after `clean` clean
/// periods: drawn by the run's `seed`, with no end key and never the key that moves the
/// menu's mark down, and the end key typed alone in every period from the [`END_TYPED`]th
/// after the fault's to the last given, until a send asks the end (`records/briefs/138`,
/// decided 6). In one run in [`ON_EXIT_ONE_IN`] ([`on_exit`]) the key down is typed first
/// in period 1, and no key up and no choosing key through the fault's period, so the menu's
/// mark is on `exit` when the fault lands (`records/briefs/144`, "What to build", 3). The
/// same seed and index give the same bytes, so any fault can be run again alone, typed as it
/// was.
pub fn typing(seed: u64, index: u64, clean: Clean) -> Typed {
    typed(seed, index, clean, on_exit(seed, index))
}

/// What [`typing`] types for the run of the fault at `index`, after `clean` clean periods,
/// typed so that the menu's mark is on `exit` when the fault lands where `marked` says.
fn typed(seed: u64, index: u64, clean: Clean, marked: bool) -> Typed {
    let fault = clean.periods().saturating_add(1);
    let end = fault.saturating_add(END_TYPED);
    let last = fault.saturating_add(GIVEN);
    let drawn = Typed::drawn(draw::number(seed, index), PERIODS);
    let drawn = if marked {
        drawn.marking_exit(Tick::new(fault))
    } else {
        drawn
    };
    drawn.with_end_alone(Tick::new(end), Tick::new(last))
}

/// What is typed in each period of the counter's run of `fault`, at `index`: as [`typing`]
/// gives, with a choosing key typed first in period 1, which chooses the counter from the
/// menu at boot (`records/briefs/138`, decided 8); but in a run of the share whose mark is
/// on `exit` ([`on_exit_of`]), as [`typing`] gives alone, so the menu stays shown with its
/// mark on `exit`. A fault that lands in a step is never of the share.
pub fn typing_choosing(seed: u64, index: u64, fault: &ScopedFault) -> Typed {
    let clean = fault.clean();
    if on_exit_of(seed, index, fault) {
        typed(seed, index, clean, true)
    } else {
        typed(seed, index, clean, false).choosing_first()
    }
}

/// Whether the counter's run of `fault`, at `index`, typed by `seed`, is of the share typed
/// so that the menu's mark is on `exit` when its fault lands: drawn so by [`on_exit`], and
/// its fault one that can land with the menu shown, not in a step
/// (`ScopedFault::lands_in_a_step`).
pub fn on_exit_of(seed: u64, index: u64, fault: &ScopedFault) -> bool {
    on_exit(seed, index) && !fault.lands_in_a_step()
}

/// One fault run in this many is typed so that the menu's mark is on `exit` when its fault
/// lands (`records/briefs/144`, "What to build", 3).
pub const ON_EXIT_ONE_IN: u64 = 8;

/// Whether the run of the fault at `index`, typed by `seed`, is one of the share typed so
/// that the menu's mark is on `exit` when its fault lands: one in [`ON_EXIT_ONE_IN`], by a
/// number drawn from the number its bytes are drawn by, at a step past every one those
/// bytes take (`Typed::drawn` takes a few hundred at most). In a run of the share, the key
/// that moves the mark down is typed first in period 1, and through the fault's period no
/// key up and no choosing key, by [`Typed::marking_exit`]; after it the bytes are drawn as
/// in every run, so a choosing key may choose `exit` and end the run before the eight
/// periods rule 3 and claim 6 look over: such a run is judged as far as it goes
/// (`judge::judge_as_far`). A run with no clean period has its fault in period 1, before any
/// key is taken, and cannot have the mark on `exit` then.
pub fn on_exit(seed: u64, index: u64) -> bool {
    draw::number(draw::number(seed, index), u64::MAX).checked_rem(ON_EXIT_ONE_IN) == Some(0)
}

/// Which of a run's periods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Which {
    /// One of the clean periods before the fault's.
    Clean,
    /// The fault's period.
    Fault,
    /// One of the periods after it.
    After,
}

/// Runs `fault` from boot, with nothing typed, and gives back what happened.
pub fn run(fault: &OneFault) -> Result<Run, Fault> {
    run_typed(fault, &Typed::none())
}

/// Runs `fault` from boot and gives back what happened, with what `typed` gives for each
/// period put in the device before that period's in slice (`records/briefs/104`, decided
/// 5).
///
/// The run is given the clean periods, the fault's and [`GIVEN`] after it, and ends at
/// the last of them; or earlier, right after a send that asks the end, where no entry runs
/// after it and no period follows (`records/briefs/114`, decided 2).
pub fn run_typed(fault: &OneFault, typed: &Typed) -> Result<Run, Fault> {
    let fault_period = Tick::new(fault.clean.periods().checked_add(1).ok_or(Fault::Count)?);
    let last = Tick::new(fault_period.get().checked_add(GIVEN).ok_or(Fault::Count)?);
    let clean = (0..fault.clean.periods()).map(|_| Which::Clean);
    let after = (0..GIVEN).map(|_| Which::After);
    let mut machine = Machine::boot()?;
    let mut periods = Vec::new();
    let mut order = Vec::new();
    for which in clean.chain([Which::Fault]).chain(after) {
        let now = machine.tick()?;
        machine.type_in(typed.in_period(now));
        let mut none = Vec::new();
        let steps = if which == Which::Fault {
            &mut order
        } else {
            &mut none
        };
        let (note, going) = period(&mut machine, fault, which, steps)?;
        periods.push(note);
        if going == Going::Ended {
            break;
        }
    }
    Ok(Run {
        fault_period,
        lands_in: fault.lands_in(),
        periods,
        last,
        order,
    })
}

/// Whether a run goes on after a period, or ended in it, right after a send that asked the
/// end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Going {
    /// The period ran every entry it had, and the next may follow.
    On,
    /// A send asked the end, and nothing ran after it.
    Ended,
}

/// The machine as a fault landing at `place` after `clean` clean periods finds it: the
/// clean run brought to that place in the fault's period.
pub fn state_at(clean: Clean, place: Place) -> Result<Machine, Fault> {
    let mut machine = Machine::boot()?;
    for _ in 0..clean.periods() {
        machine.clean_period()?;
    }
    machine.tick()?;
    let (between, inside) = match place {
        Place::Between(between) => (between, None),
        Place::Within(within) => {
            let entry = within.entry();
            let ran: Vec<Entry> = entries_of(entry.phase())
                .into_iter()
                .take_while(|one| *one != entry)
                .collect();
            let between = Between::new(entry.phase(), &ran).ok_or(Fault::Count)?;
            (between, Some((entry, within.after())))
        }
    };
    for entry in crate::schedule() {
        if entry.phase() < between.phase() || between.has_run(entry) {
            machine.run(entry, Limit::Whole);
        }
    }
    if let Some((entry, after)) = inside {
        machine.run(entry, Limit::Writes(after));
    }
    Ok(machine)
}

/// How many writes each entry of the fault's period makes when nothing is wrong, after
/// `clean` clean periods, in schedule order: a send's rows among its writes.
pub fn clean_writes(clean: Clean) -> Result<Vec<(Entry, usize)>, Fault> {
    let mut machine = Machine::boot()?;
    for _ in 0..clean.periods() {
        machine.clean_period()?;
    }
    Ok(machine
        .clean_period()?
        .into_iter()
        .map(|outcome| {
            // The send's rows count as its writes: a send ended early has handed out the
            // first so many.
            let writes = outcome.writes.len().saturating_add(outcome.sent.len());
            (outcome.entry, writes)
        })
        .collect())
}

/// One period of the run: phase by phase, each in the order [`steps`] gives, noting what
/// the judge reads, and whether the run goes on. The steps of the fault's period go into
/// `order`. A send that asks the end is the period's last entry: nothing runs after it, the
/// round numbers at its record phase are those it ended with, and the stored things are
/// kept as it left them.
fn period(
    machine: &mut Machine,
    fault: &OneFault,
    which: Which,
    order: &mut Vec<Step>,
) -> Result<(Note, Going), Fault> {
    let now = machine.now();
    let mut note = Note {
        period: now,
        record_start: [Round::ZERO; HARTS],
        record_end: [Round::ZERO; HARTS],
        read: Vec::new(),
        looks: Vec::new(),
        not_entered: Vec::new(),
        repair: Vec::new(),
        sends: Vec::new(),
        drains: Vec::new(),
        ran: Vec::new(),
        end: Vec::new(),
        #[cfg(test)]
        touched: Vec::new(),
    };
    let mut going = Going::On;
    'phases: for phase in Phase::ALL {
        if phase == Phase::Record {
            note.record_start = rounds(machine)?;
        }
        for step in steps(fault, which, phase) {
            if which == Which::Fault {
                order.push(step);
            }
            match step {
                Step::Landed => land(machine, fault)?,
                Step::Ran(entry) => match entry_run(machine, fault, which, entry)? {
                    Some(outcome) => {
                        note.ran.push(entry);
                        if which == Which::Fault && landed(&outcome) {
                            order.extend(fault.wrong_in().map(Step::DidWrong));
                        }
                        let asks = outcome.asks_the_end();
                        keep(&mut note, outcome);
                        if asks {
                            going = Going::Ended;
                            break 'phases;
                        }
                    }
                    // A stopped hart's drain is not made, and a slow one's not begun: the
                    // note says which.
                    None if entry == Entry::Drain => note.drains.push(match fault.what {
                        What::Slow { .. } => Drains::NotBegun,
                        _ => Drains::NotRun,
                    }),
                    None => {}
                },
                Step::DidWrong(_) => {}
            }
        }
        if phase == Phase::Record {
            note.record_end = rounds(machine)?;
        }
    }
    if going == Going::Ended {
        // No record phase ran: the round numbers it would have read are those at the end.
        note.record_start = rounds(machine)?;
        note.record_end = note.record_start;
    }
    note.end = Name::all()
        .filter(|name| {
            matches!(
                name,
                Name::Round(_)
                    | Name::Label { .. }
                    | Name::Bytes { .. }
                    | Name::Reference { .. }
                    | Name::Fixed(_)
                    | Name::Input(_)
            )
        })
        .map(|name| {
            Ok((
                name,
                machine.read(name).ok_or(Fault::Unmapped(name))?.to_vec(),
            ))
        })
        .collect::<Result<_, Fault>>()?;
    Ok((note, going))
}

/// The steps of `phase` in a period of the run, in order: every entry of the phase once,
/// and in the fault's period, where the fault lands between entries, the landing after
/// the entries its place names.
pub(crate) fn steps(fault: &OneFault, which: Which, phase: Phase) -> Vec<Step> {
    let entries = entries_of(phase);
    let landing = match (which, fault.place()) {
        (Which::Fault, Some(Place::Between(at))) if at.phase() == phase => Some(at),
        _ => None,
    };
    let Some(at) = landing else {
        return around_wrong_look(fault, which, entries)
            .into_iter()
            .map(Step::Ran)
            .collect();
    };
    let (ran, rest): (Vec<Entry>, Vec<Entry>) =
        entries.into_iter().partition(|entry| at.has_run(*entry));
    ran.into_iter()
        .map(Step::Ran)
        .chain([Step::Landed])
        .chain(
            around_wrong_look(fault, which, rest)
                .into_iter()
                .map(Step::Ran),
        )
        .collect()
}

/// `entries`, still to run in a phase, put in order around the look a wrong observer does
/// wrong in: in the fault's period, in that look's phase, the other looks the fault names
/// first, then the observer's, then the rest, each in schedule order. Every other phase and
/// period is left in schedule order: there the observer runs by the rules, or is not
/// entered, and the order of a phase's entries does not matter.
fn around_wrong_look(fault: &OneFault, which: Which, entries: Vec<Entry>) -> Vec<Entry> {
    let Some((me, look)) = fault.wrong_look() else {
        return entries;
    };
    let its = look.look.piece(me).entry();
    if which != Which::Fault || !entries.contains(&its) {
        return entries;
    }
    let (mine, others): (Vec<Entry>, Vec<Entry>) =
        entries.into_iter().partition(|entry| *entry == its);
    // The drain, which is no look, keeps its place first in its phase, before every look:
    // it lies in a slice of its own before the first look's.
    let (first, last): (Vec<Entry>, Vec<Entry>) = others
        .into_iter()
        .partition(|entry| looks_as(*entry).is_none_or(|seat| look.before.has(me, seat)));
    first.into_iter().chain(mine).chain(last).collect()
}

/// The fault's change, put in by hand where it lands between entries: the place's bytes
/// as they are, changed.
pub(crate) fn land(machine: &mut Machine, fault: &OneFault) -> Result<(), Fault> {
    let Some(change) = fault.change() else {
        return Ok(());
    };
    let name = change.name();
    let bytes = change.applied(machine.read(name).ok_or(Fault::Unmapped(name))?);
    machine.put_by_hand(name, &bytes)
}

/// Runs one entry of the period as the fault has it, or not at all: a stopped hart's
/// entries do not run, nor a slow hart's entry not begun; an entry that ends early, or a
/// slow hart's, runs to its count; an
/// entry the fault lands inside runs with the hand; the entry an owner doing wrong does
/// wrong in, in the fault's period, runs with its change landing in it and as the fault
/// says. Every other entry runs whole, by the rules.
///
/// The machine asks before every user piece whether its owner's code and page table each
/// equal two or more of the references, as the kernel does, so an owner whose change has
/// landed is not entered at any later entry while its changed thing differs from them,
/// and is entered once repair has put it right.
pub(crate) fn entry_run(
    machine: &mut Machine,
    fault: &OneFault,
    which: Which,
    entry: Entry,
) -> Result<Option<Outcome>, Fault> {
    if which == Which::Clean {
        return Ok(Some(machine.run(entry, Limit::Whole)));
    }
    let in_fault = which == Which::Fault;
    match &fault.what {
        What::Stops { hart, at } if entry.hart() == *hart => match stopped(entry, *at, in_fault) {
            Some(limit) => Ok(Some(machine.run(entry, limit))),
            None => Ok(None),
        },
        What::EndsEarly { entry: cut, after } if in_fault && entry == *cut => {
            Ok(Some(machine.run(entry, Limit::Writes(*after))))
        }
        What::Slow { hart, cuts } if in_fault && entry.hart() == *hart => {
            let limit = match cuts.iter().find(|(one, _)| *one == entry) {
                Some((_, Cut::NotBegun)) => return Ok(None),
                Some((_, Cut::After(after))) => Limit::Writes(*after),
                Some((_, Cut::Whole)) | None => Limit::Whole,
            };
            Ok(Some(machine.run(entry, limit)))
        }
        What::Stored {
            change,
            at: Place::Within(within),
        } if in_fault && within.entry() == entry => {
            let mut probe = machine.clone();
            probe.run(entry, Limit::Writes(within.after()));
            let name = change.name();
            let bytes = change.applied(probe.read(name).ok_or(Fault::Unmapped(name))?);
            let hand = Hand::new(within.after(), name, bytes)?;
            Ok(Some(machine.run_with_hand(entry, Limit::Whole, hand)))
        }
        _ if in_fault && fault.wrong_in().map(Piece::entry) == Some(entry) => {
            wrong_entry(machine, fault, entry).map(Some)
        }
        _ => Ok(Some(machine.run(entry, Limit::Whole))),
    }
}

/// The entry an owner doing wrong does wrong in, in the fault's period: run with the
/// fault's change landing in the owner's piece just after the comparison lets it in, and
/// with the owner, now changed, doing there what the fault says. A step leaves what the
/// fault names, an observer gives each hart what the fault names, and a member spoils what
/// the fault names once its piece has run, whether a look or its step 4, which it runs by
/// the rules.
///
/// A change that did not land, because its piece was not let in, is no fault put in: the
/// run stops there, with [`Fault::NotLanded`], and judges nothing. With one fault and clean
/// periods before it, every owner is let in at its entry of the fault's period.
fn wrong_entry(machine: &mut Machine, fault: &OneFault, entry: Entry) -> Result<Outcome, Fault> {
    let landing = fault.landing().ok_or(Fault::NoFixed)?;
    let outcome = match &fault.what {
        What::WrongStep { doing, leave, .. } => {
            let told = Told::Doing {
                doing: *doing,
                leaves: leaves(machine, *doing, *leave)?,
            };
            machine.run_as_told_landing(&told, Limit::Whole, landing)
        }
        What::WrongCoordinator { look, .. } => {
            let told = told_look(machine, Seat::Coordinator, look)?;
            machine.run_as_told_landing(&told, Limit::Whole, landing)
        }
        What::WrongMember {
            member,
            spoils,
            wrong_in,
            ..
        } => {
            let outcome = match wrong_in {
                MemberEntry::Look(look) => {
                    let told = told_look(machine, Seat::Member(*member), look)?;
                    machine.run_as_told_landing(&told, Limit::Whole, landing)
                }
                MemberEntry::StepFour => machine.run_landing(entry, Limit::Whole, landing),
            };
            if landed(&outcome) {
                spoil(machine, *member, *spoils)?;
            }
            outcome
        }
        _ => machine.run_landing(entry, Limit::Whole, landing),
    };
    if landed(&outcome) {
        Ok(outcome)
    } else {
        Err(Fault::NotLanded(landing.piece()))
    }
}

/// Whether the landing asked for with an entry landed.
pub(crate) const fn landed(outcome: &Outcome) -> bool {
    matches!(outcome.landed, Handed::Landed { .. })
}

/// How a stopped hart's entry runs: in the fault's period, whole before the stop, to its
/// count where it stops inside it, and not at all after; in every later period, not at all.
fn stopped(entry: Entry, at: StopAt, in_fault: bool) -> Option<Limit> {
    if !in_fault {
        return None;
    }
    match at {
        StopAt::Edge(phase) => (entry.phase() < phase).then_some(Limit::Whole),
        StopAt::Inside { entry: stop, after } => {
            let place = |one: Entry| crate::schedule().iter().position(|other| *other == one);
            match place(entry).cmp(&place(stop)) {
                Ordering::Less => Some(Limit::Whole),
                Ordering::Equal => Some(Limit::Writes(after)),
                Ordering::Greater => None,
            }
        }
    }
}

/// The seat whose look `entry` is, if it is a look.
const fn looks_as(entry: Entry) -> Option<Seat> {
    match entry {
        Entry::FirstLook(seat) | Entry::SecondLook(seat) => Some(seat),
        _ => None,
    }
}

/// What a step doing wrong leaves, worked out from what the step would leave: its side's
/// slot for the round its hart holds, handed to the step with a stage of the pattern, and
/// for the step of the kernel's part the three copies as they are and this period, which
/// its fill is about to write as its stage's period. The true value with one added is that
/// result, decoded as the kernel's part, made one round larger with nothing more typed: its
/// counter one larger and the rest as it is. Where the step itself leaves the pattern, there
/// is no true value, and it is left as it is. Bytes that do not decode are the true result
/// with every bit of its first byte turned over, which leaves the counter no longer its
/// complement's.
fn leaves(machine: &Machine, doing: Doing, leave: Leave) -> Result<Leaves, Fault> {
    let held = round_of(machine, doing.hart())?;
    let slots = Row::all()
        .map(|row| {
            let name = Name::Bytes {
                row,
                instance: Instance::Side(doing.side()),
                slot: held.slot(),
            };
            machine.read(name).ok_or(Fault::Unmapped(name))
        })
        .collect::<Result<Vec<&[u8]>, Fault>>()?;
    let slots = <[&[u8]; PARTS]>::try_from(slots).map_err(|_| Fault::Count)?;
    let size = doing.row().part_row().size();
    let mut stage = vec![PATTERN; size];
    match doing.row().step_row().run() {
        tables::Run::Slots(run) => run(&slots, &mut stage),
        tables::Run::Takes(run) => run(&slots, &to_take(machine, machine.now())?, &mut stage),
    }
    Ok(match leave {
        Leave::Nothing => Leaves::NotDone,
        Leave::Pattern => Leaves::Stage(vec![PATTERN; size]),
        Leave::OneMore => Leaves::Stage(
            <[u8; KERNEL_PART_LEN]>::try_from(stage.as_slice())
                .ok()
                .and_then(|bytes| KernelPart::decode(&bytes))
                .and_then(|value| value.next(&Input::NONE))
                .map_or(stage, |more| more.encode().to_vec()),
        ),
        Leave::NotAValue => Leaves::Stage(turned(stage)),
    })
}

/// What the step of the kernel's part would be handed in `period`: that period as its
/// stage's period, and the three input copies as the machine holds them.
fn to_take(machine: &Machine, period: Tick) -> Result<ToTake, Fault> {
    let mut copies = [[0; INPUT_LEN]; COPIES];
    for (id, copy) in CopyId::ALL.into_iter().zip(copies.iter_mut()) {
        let name = Name::Input(id);
        let bytes = machine.read(name).ok_or(Fault::Unmapped(name))?;
        *copy = <[u8; INPUT_LEN]>::try_from(bytes).map_err(|_| Fault::WrongLength {
            name,
            length: INPUT_LEN,
        })?;
    }
    Ok(ToTake { period, copies })
}

/// `bytes` with every bit of the first byte turned over.
fn turned(mut bytes: Vec<u8>) -> Vec<u8> {
    if let Some(first) = bytes.first_mut() {
        *first = !*first;
    }
    bytes
}

/// The look of the observer in `seat` that `look` names, as told by its answers: each hart
/// is given clear for the round the observer's hart holds, clear for the round after, a
/// finding, or nothing. At the largest round there is no round after, and that hart is
/// given nothing.
fn told_look(machine: &Machine, seat: Seat, look: &WrongLook) -> Result<Told, Fault> {
    let held = round_of(machine, seat.hart())?;
    let give = |lie: Lie| match lie {
        Lie::Clear => Some(Verdict::Clear { round: held }),
        Lie::ClearNext => held.next().map(|round| Verdict::Clear { round }),
        Lie::Finding => Some(Verdict::Found(Finding::RoundsDiffer)),
        Lie::Nothing => None,
    };
    let answers = look.answers.each.map(give);
    Ok(match look.look {
        Look::First => Told::FirstLook { seat, answers },
        Look::Second => Told::SecondLook { seat, answers },
    })
}

/// A wrong member's spoiling: every bit of the first byte turned over of each thing
/// `spoils` names, of its own slot for the round its hart holds, its own other slot, and
/// its reference of the coordinator's code.
///
/// It is put by hand, after the piece the member does wrong in, and only where its change
/// landed there, so only where the piece was entered: the spoiling is the member's own
/// doing, and a member the kernel does not enter does nothing. The page gives it at a look
/// just before the answers. At the first look the look as told writes only its answers,
/// which read nothing it spoils, so its writes are the same whichever comes first; at the
/// second look its writes after its copy are only its answers. Either way the bytes at the
/// end of the entry are those of a spoiling just before the answers. At step 4 the member
/// runs by the rules first, so what it spoils is what it leaves. The machine's hand lands
/// one name; this lands up to three at one point.
fn spoil(machine: &mut Machine, member: Third, spoils: Spoils) -> Result<(), Fault> {
    let held = round_of(machine, Seat::Member(member).hart())?;
    let instance = Instance::Member(member);
    let mut names = Vec::new();
    for row in Row::all() {
        if spoils.round_slot() {
            names.push(Name::Bytes {
                row,
                instance,
                slot: held.slot(),
            });
        }
        if spoils.other_slot() {
            names.push(Name::Bytes {
                row,
                instance,
                slot: held.slot().other(),
            });
        }
    }
    if spoils.reference() {
        let of = Fixed::of(Owner::Observer(Seat::Coordinator), Kind::Code).ok_or(Fault::NoFixed)?;
        names.push(Name::Reference { member, of });
    }
    for name in names {
        let bytes = turned(machine.read(name).ok_or(Fault::Unmapped(name))?.to_vec());
        machine.put_by_hand(name, &bytes)?;
    }
    Ok(())
}

/// What the note keeps of one entry's outcome: a look's finding, or that it was not
/// entered; a user piece not entered; a vote's reading; a repair slice's writes; a send's
/// reading and rows; a drain's reading, answer and writes; and in the simulator's tests,
/// what each of its pieces touched.
pub(crate) fn keep(note: &mut Note, outcome: Outcome) {
    #[cfg(test)]
    note.touched.extend(outcome.touched);
    note.not_entered.extend(outcome.not_entered);
    match outcome.did {
        Did::Look(_) | Did::LookAsTold(_) if outcome.not_entered.is_some() => {
            note.looks.push((outcome.entry, Found::NotEntered));
        }
        Did::Look(looked) => note
            .looks
            .push((outcome.entry, Found::Verdict(looked.verdict))),
        Did::LookAsTold(told) => note.looks.push((outcome.entry, Found::Told(told.answers))),
        Did::Vote(voted) => {
            if let (Some(first), Some(second)) = (voted.first, voted.second) {
                note.read.push(Read {
                    hart: outcome.entry.hart(),
                    first,
                    second,
                });
            }
        }
        Did::Repair(_) => note.repair.extend(outcome.writes),
        Did::Send(_) => note.sends.push(Sends {
            read: outcome.send_read,
            limit: outcome.limit,
            sent: outcome.sent,
            leaving: outcome.leaving,
        }),
        Did::Drain(drained) => note.drains.push(Drains::Ran {
            drained,
            wrote: outcome
                .writes
                .into_iter()
                .map(|write| (write.name, write.after))
                .collect(),
            ended: outcome.ended,
        }),

        Did::Doing(_) | Did::Record(_) => {}
    }
}

/// The four round numbers, in hart order.
pub(crate) fn rounds(machine: &Machine) -> Result<[Round; HARTS], Fault> {
    let mut rounds = [Round::ZERO; HARTS];
    for (hart, round) in Hart::ALL.into_iter().zip(rounds.iter_mut()) {
        *round = round_of(machine, hart)?;
    }
    Ok(rounds)
}

/// `hart`'s round number.
fn round_of(machine: &Machine, hart: Hart) -> Result<Round, Fault> {
    let name = Name::Round(hart);
    let bytes = machine.read(name).ok_or(Fault::Unmapped(name))?;
    let word = <[u8; ROUND_LEN]>::try_from(bytes).map_err(|_| Fault::WrongLength {
        name,
        length: ROUND_LEN,
    })?;
    Ok(Round::decode(&word))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::change::{ByteChange, Change};
    use crate::note::{Found, Step};
    use crate::one::{Clean, What};
    use crate::outcome::Did;
    use crate::place::{entries_of, Between, Place};
    use crate::{Machine, Phase};
    use sos_parts::counter::Counter;
    use sos_parts::input::CopyId;
    use sos_parts::map::Name;
    use sos_types::{Hart, Round, Tick};

    /// A stored fault that sets byte 0 of hart 1's round number to the value it has.
    fn nothing_at(clean: Clean, at: Between) -> OneFault {
        OneFault {
            clean,
            what: What::Stored {
                change: Change::Byte(ByteChange::none(Name::Round(Hart::H1), 0)),
                at: Place::Between(at),
            },
        }
    }

    /// What each period's drain takes, worked out here apart from the code: from the bytes
    /// typed and not yet drained, the oldest sixteen at most, in every period, typed or
    /// not, as a device with no bound gives them.
    fn drained_by_hand(typed: &Typed, periods: u64) -> Vec<Vec<u8>> {
        let mut held: Vec<u8> = Vec::new();
        (1..=periods)
            .map(|period| {
                held.extend_from_slice(typed.in_period(Tick::new(period)));
                let take = held.len().min(16);
                held.drain(..take).collect()
            })
            .collect()
    }

    /// The copy a drain in `period` that took `bytes` writes, worked out here apart from
    /// the code: the count as a word, the bytes and zeros to sixteen, the period last.
    fn copy_of(bytes: &[u8], period: u64) -> Vec<u8> {
        let mut copy = u64::try_from(bytes.len()).unwrap().to_le_bytes().to_vec();
        copy.extend_from_slice(bytes);
        copy.resize(24, 0);
        copy.extend_from_slice(&period.to_le_bytes());
        copy
    }

    #[test]
    fn in_a_typed_run_each_period_s_drain_takes_the_oldest_sixteen_and_the_note_says_so() {
        let fault = nothing_at(Clean::ALL[2], Between::all()[0]);
        for seed in [0, 104, 20_261_205] {
            let typed = typing(seed, 7, Clean::ALL[2]);
            let typed_run = run_typed(&fault, &typed).unwrap();
            let periods = u64::try_from(typed_run.periods.len()).unwrap();
            let want = drained_by_hand(&typed, periods);
            for (note, took) in typed_run.periods.iter().zip(&want) {
                let period = note.period.get();
                let copy = copy_of(took, period);
                assert_eq!(note.drains.len(), 1, "one drain a period");
                let Drains::Ran {
                    drained,
                    wrote,
                    ended,
                } = &note.drains[0]
                else {
                    unreachable!("the drain ran")
                };
                assert_eq!(drained.made, Some(false), "{seed} {period}");
                assert_eq!(drained.answered, Some(took.len()), "{seed} {period}");
                assert_eq!(*ended, crate::Ended::Whole);
                let names: Vec<Name> = wrote.iter().map(|(name, _)| *name).collect();
                assert_eq!(names, CopyId::ALL.map(Name::Input));
                for (_, bytes) in wrote {
                    assert_eq!(bytes, &copy, "{seed} {period}");
                }
            }
            assert!(want.iter().any(|took| took.len() == 16), "{seed}");
            // What was taken is recorded: the run is judged as a clean run is, the looks
            // find what they find in it, and the values recorded differ from those of a run
            // with nothing typed from the first period that took a byte on.
            // The end key, typed alone from the period after the eight, ends the typed run
            // at a later period's send, which then has no second look: that period is held
            // to the clean run's up to the send.
            let clean = run(&fault).unwrap();
            let end = typed_run.periods.last().unwrap();
            assert!(end.period.get() > 3 + END_TYPED, "{seed}");
            assert_eq!(end.ran.last(), Some(&Entry::Send), "{seed}");
            for (typed, plain) in typed_run.periods.iter().zip(&clean.periods) {
                assert_eq!(typed.looks, plain.looks[..typed.looks.len()]);
                if typed.period != end.period {
                    assert_eq!(typed.record_end, plain.record_end);
                }
            }
            let first = want.iter().position(|took| !took.is_empty()).unwrap();
            assert_ne!(typed_run.periods[first].end, clean.periods[first].end);
            assert_eq!(
                crate::judge::judge(&typed_run, fault.judging()),
                crate::judge::judge(&clean, fault.judging())
            );
            assert_eq!(
                crate::judge::judge(&typed_run, fault.judging()),
                crate::judge::Judged::Pass { back: Some(1) }
            );
        }
    }

    /// `records/briefs/144`, "What to build", 3: one fault run in eight, drawn by the run's
    /// seed and the fault's index, is typed so that the menu's mark is on `exit` when its
    /// fault lands: the key down first in period 1, and through the fault's period no key up
    /// and no choosing key. After one clean period or more, `S(r)` of the round held at the
    /// fault's period's record says the menu with its mark on `exit`; in no other run does
    /// it. The counter's runs of the share are typed alike, with no choosing key first, so
    /// the counter is not chosen; every other is chosen in period 1.
    #[test]
    fn one_run_in_eight_is_typed_so_the_menu_s_mark_is_on_exit_when_its_fault_lands() {
        use sos_parts::kernel_part::KernelShown;
        use sos_parts::menu::{Choice, Shown, CHOOSE, DOWN, UP};
        let exit: KernelShown = Shown::Menu(Choice::Exit);
        let seed = 144;
        let share = (0..8000).filter(|index| on_exit(seed, *index)).count();
        assert!((800..1200).contains(&share), "{share} of 8000");
        assert_ne!(
            (0..64)
                .filter(|index| on_exit(seed, *index))
                .collect::<Vec<u64>>(),
            (0..64)
                .filter(|index| on_exit(seed + 1, *index))
                .collect::<Vec<u64>>()
        );
        let mut met = 0;
        for clean in Clean::ALL {
            let fault = nothing_at(clean, Between::all()[0]);
            let at = usize::try_from(clean.periods()).unwrap();
            for index in 0..48 {
                let typed = typing(seed, index, clean);
                let choosing = typing_choosing(seed, index, &ScopedFault::Kernel(fault.clone()));
                let shown = crate::state::shown_in(&run_typed(&fault, &typed).unwrap().periods);
                let first = typed.in_period(Tick::new(1));
                if !on_exit(seed, index) {
                    assert_ne!(shown[at], Some(exit), "{clean:?} {index}");
                    assert_eq!(choosing.in_period(Tick::new(1))[0], b' ');
                    continue;
                }
                assert_eq!(first[0], DOWN, "{clean:?} {index}");
                assert_eq!(choosing, typed, "{clean:?} {index}");
                for period in 1..=clean.periods() + 1 {
                    let bytes = typed.in_period(Tick::new(period));
                    assert!(
                        !bytes
                            .iter()
                            .any(|byte| *byte == UP || CHOOSE.contains(byte)),
                        "{clean:?} {index} {period}: {bytes:x?}"
                    );
                }
                if clean != Clean::None {
                    assert_eq!(shown[at], Some(exit), "{clean:?} {index}");
                    met += 1;
                }
            }
        }
        assert!(met >= 4, "{met}");
    }

    /// `records/briefs/114`, decided 2: the end key typed in period 3 is taken into round 3,
    /// and period 4's send asks the end; no entry runs after it, and no period follows.
    /// Every period before it ran every entry.
    #[test]
    fn a_run_ends_right_after_the_send_that_asks_the_end_and_nothing_runs_after_it() {
        use sos_parts::input::END_KEY;
        let fault = nothing_at(Clean::One, Between::all()[0]);
        let typed = Typed::given(vec![b"a".to_vec(), b"b".to_vec(), vec![END_KEY]]);
        let run = run_typed(&fault, &typed).unwrap();
        assert_eq!(run.periods.len(), 4);
        for note in &run.periods[..3] {
            assert_eq!(note.ran, crate::schedule(), "{:?}", note.period);
        }
        let last = run.periods.last().unwrap();
        assert_eq!(last.period, Tick::new(4));
        let send = crate::schedule()
            .iter()
            .position(|entry| *entry == Entry::Send)
            .unwrap();
        assert_eq!(last.ran, crate::schedule()[..=send]);
        assert_eq!(last.sends.len(), 1);
        // The status's four, the value's two, the menu's four and period 4's group of the
        // lower rows, the lower rows 12 to 14 (`records/briefs/141`, decided 5;
        // `records/briefs/150`, decided 6).
        assert_eq!(last.sends[0].sent.len(), 13);
        assert!(last.read.is_empty());
        assert_eq!(last.record_start, [Round::new(3); 4]);
        assert_eq!(last.record_end, [Round::new(3); 4]);
        // A run with nothing typed runs every period it was given.
        let whole = run_typed(&fault, &Typed::none()).unwrap();
        assert_eq!(whole.periods.last().unwrap().period, whole.last);
        assert!(whole
            .periods
            .iter()
            .all(|note| note.ran == crate::schedule()));
    }

    #[test]
    fn a_stopped_hart_s_drain_is_noted_not_made_and_one_ended_early_has_written_so_many() {
        let stops = OneFault {
            clean: Clean::ALL[1],
            what: What::Stops {
                hart: Hart::H0,
                at: crate::one::StopAt::Edge(Phase::FirstLook),
            },
        };
        let run = run_typed(&stops, &typing(104, 0, stops.clean)).unwrap();
        let after: Vec<&Note> = run
            .periods
            .iter()
            .filter(|note| note.period.get() >= run.fault_period.get())
            .collect();
        assert!(!after.is_empty());
        for note in after {
            assert_eq!(note.drains, [Drains::NotRun], "{:?}", note.period);
        }
        for after in 0..3 {
            let cut = OneFault {
                clean: Clean::ALL[0],
                what: What::EndsEarly {
                    entry: Entry::Drain,
                    after,
                },
            };
            let run = run_typed(&cut, &Typed::given(vec![vec![7; 20]; 3])).unwrap();
            let note = run
                .periods
                .iter()
                .find(|note| note.period == run.fault_period)
                .unwrap();
            let Drains::Ran { wrote, ended, .. } = &note.drains[0] else {
                unreachable!("the drain ran")
            };
            assert_eq!(wrote.len(), after, "{after}");
            assert_eq!(*ended, crate::Ended::AtLimit, "{after}");
        }
    }

    /// `edge.md`, "A period, with the edge": out lies after the work, so the send runs
    /// after both doings. In every period of the run of a fault landing at any place between
    /// entries, by the simulator's own list of what ran, no doing runs after the send
    /// (`records/briefs/114-handback.md`, part 9; `records/briefs/120`, item 4).
    #[test]
    fn in_every_period_of_a_run_the_send_runs_after_the_doings() {
        for clean in Clean::ALL {
            for at in Between::all() {
                let run = run(&nothing_at(clean, at)).unwrap();
                for note in &run.periods {
                    let send = note.ran.iter().position(|entry| *entry == Entry::Send);
                    let send = send.unwrap();
                    for (index, entry) in note.ran.iter().enumerate() {
                        if matches!(entry, Entry::Doing(_)) {
                            assert!(index < send, "{clean:?} {at:?} {:?}", note.period);
                        }
                    }
                }
            }
        }
    }

    /// `records/briefs/116-handback.md`, break A3: the judge holds a send to the limit its
    /// entry was run with, so the limit the note keeps for a send, and the outcome's, are
    /// that limit. A send run under a limit of so many writes, its rows, is kept with that
    /// limit: in the outcome of the entry, and in the note of the fault's period of a run
    /// whose send ends early after so many; every other send of the run is kept whole.
    #[test]
    fn a_send_run_under_a_limit_of_so_many_writes_is_kept_with_that_limit() {
        let rows = sos_rules::row::STATUS_ROWS + 3;
        for clean in Clean::ALL {
            let doings: Vec<Entry> = entries_of(Phase::Work)
                .into_iter()
                .filter(|entry| *entry != Entry::Send)
                .collect();
            let before_send = Place::Between(Between::new(Phase::Work, &doings).unwrap());
            for after in 0..=rows {
                let mut machine = state_at(clean, before_send).unwrap();
                let outcome = machine.run(Entry::Send, Limit::Writes(after));
                assert_eq!(
                    outcome.limit.get(),
                    Limit::Writes(after),
                    "{clean:?} {after}"
                );
                let fault = OneFault {
                    clean,
                    what: What::EndsEarly {
                        entry: Entry::Send,
                        after,
                    },
                };
                let run = run(&fault).unwrap();
                for note in &run.periods {
                    let want = if note.period == run.fault_period {
                        assert_eq!(note.sends.len(), 1, "{clean:?} {after}");
                        Limit::Writes(after)
                    } else {
                        Limit::Whole
                    };
                    for send in &note.sends {
                        let kept = send.limit.get();
                        assert_eq!(kept, want, "{clean:?} {after} {:?}", note.period);
                    }
                }
            }
        }
    }

    #[test]
    fn a_run_with_a_fault_that_changes_nothing_is_the_machine_s_own_clean_periods() {
        for clean in Clean::ALL {
            for at in Between::all() {
                let run = run(&nothing_at(clean, at)).unwrap();
                let periods = clean.periods() + 1 + GIVEN;
                assert_eq!(run.last, Tick::new(periods));
                assert_eq!(run.fault_period, Tick::new(clean.periods() + 1));
                assert_eq!(run.lands_in, at.phase());
                assert_eq!(run.periods.len(), usize::try_from(periods).unwrap());
                let mut machine = Machine::boot().unwrap();
                for (number, note) in (1..=periods).zip(&run.periods) {
                    let outcomes = machine.clean_period().unwrap();
                    assert_eq!(note.period, Tick::new(number));
                    assert_eq!(note.record_start, [Round::new(number - 1); 4]);
                    assert_eq!(note.record_end, [Round::new(number); 4]);
                    let looks: Vec<_> = outcomes
                        .iter()
                        .filter_map(|outcome| match outcome.did {
                            Did::Look(looked) => {
                                Some((outcome.entry, Found::Verdict(looked.verdict)))
                            }
                            _ => None,
                        })
                        .collect();
                    let mut sorted = note.looks.clone();
                    sorted.sort_by_key(|(entry, _)| {
                        crate::schedule().iter().position(|one| one == entry)
                    });
                    assert_eq!(sorted, looks, "{clean:?} {at:?} {number}");
                    let read: Vec<_> = outcomes
                        .iter()
                        .filter_map(|outcome| match outcome.did {
                            Did::Vote(voted) => Some((voted.first.unwrap(), voted.second.unwrap())),
                            _ => None,
                        })
                        .collect();
                    let noted: Vec<_> = note
                        .read
                        .iter()
                        .map(|read| (read.first, read.second))
                        .collect();
                    assert_eq!(noted, read);
                    let repair: Vec<_> = outcomes
                        .iter()
                        .filter(|outcome| outcome.entry.phase() == Phase::Repair)
                        .flat_map(|outcome| outcome.writes.clone())
                        .collect();
                    assert_eq!(note.repair, repair);
                    assert!(!note.end.is_empty());
                    for (name, bytes) in &note.end {
                        assert_eq!(machine.read(*name).unwrap(), bytes.as_slice(), "{name:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_fault_landing_after_a_set_of_its_phase_s_entries_lands_after_exactly_those() {
        for at in Between::all() {
            let run = run(&nothing_at(Clean::One, at)).unwrap();
            let landed = run
                .order
                .iter()
                .position(|step| *step == Step::Landed)
                .unwrap();
            let in_phase =
                |step: &&Step| matches!(step, Step::Ran(entry) if entry.phase() == at.phase());
            let before: Vec<Step> = run.order[..landed]
                .iter()
                .filter(in_phase)
                .copied()
                .collect();
            let after: Vec<Step> = run.order[landed + 1..]
                .iter()
                .filter(in_phase)
                .copied()
                .collect();
            let ran: Vec<Step> = at.ran().into_iter().map(Step::Ran).collect();
            let rest: Vec<Step> = entries_of(at.phase())
                .into_iter()
                .filter(|entry| !at.has_run(*entry))
                .map(Step::Ran)
                .collect();
            assert_eq!(before, ran, "{at:?}");
            assert_eq!(after, rest, "{at:?}");
            let mut entries: Vec<_> = run
                .order
                .iter()
                .filter_map(|step| match step {
                    Step::Ran(entry) => Some(*entry),
                    Step::Landed | Step::DidWrong(_) => None,
                })
                .collect();
            entries.sort_by_key(|entry| crate::schedule().iter().position(|one| one == entry));
            assert_eq!(entries, crate::schedule(), "every entry runs once: {at:?}");
            let phases: Vec<Phase> = run.order[..landed]
                .iter()
                .filter_map(|step| match step {
                    Step::Ran(entry) => Some(entry.phase()),
                    Step::Landed | Step::DidWrong(_) => None,
                })
                .collect();
            assert!(phases.iter().all(|phase| *phase <= at.phase()), "{at:?}");
        }
    }

    /// The observer doing wrong in `look`, in seat `me`, with `before` run first.
    fn wrong_observer(me: Seat, look: crate::one::Look, before: crate::one::Before) -> OneFault {
        use crate::one::{Answers, Code, Lie, MemberEntry, Spoils, WrongLook};
        use core::num::NonZeroU8;
        use sos_parts::fixed::Kind;
        let code = Code::new(Kind::Code, 0, NonZeroU8::new(1).unwrap()).unwrap();
        let look = WrongLook {
            look,
            answers: Answers {
                each: [Lie::Clear; 4],
            },
            before,
        };
        let what = match me {
            Seat::Coordinator => What::WrongCoordinator { code, look },
            Seat::Member(member) => What::WrongMember {
                member,
                code,
                spoils: Spoils::all().next().unwrap(),
                wrong_in: MemberEntry::Look(look),
            },
        };
        OneFault {
            clean: Clean::None,
            what,
        }
    }

    // A step's four results (`records/briefs/95`): what it is told to leave, and the bytes
    // its stage holds once the entry its change lands in has run, written out from
    // `simulator.md`, "The faults": one clean period first, so in the fault's
    // period, period 2, H0 holds round 1, and the step on side A works out round 2's value,
    // the counter's 2, into a stage the fill laid with the pattern.

    fn side_a() -> Doing {
        Doing::new(Row::all().next().unwrap(), sos_types::Side::A)
    }

    /// The counter's value `n`, as its bytes.
    fn counter(n: u64) -> Vec<u8> {
        KernelPart::untyped(Counter::new(n)).encode().to_vec()
    }

    /// What side A's step doing wrong with `leave` is told to leave, and the bytes its stage
    /// holds once the entry its change lands in has run.
    fn left_by(leave: Leave) -> (Leaves, Vec<u8>) {
        use core::num::NonZeroU8;
        let doing = side_a();
        let code = crate::one::Code::new(Kind::Code, 4, NonZeroU8::new(1).unwrap()).unwrap();
        let fault = OneFault {
            clean: Clean::One,
            what: What::WrongStep { doing, code, leave },
        };
        let mut machine = crate::testing::tests::at(1, Phase::Work);
        let told = leaves(&machine, doing, leave).unwrap();
        wrong_entry(&mut machine, &fault, Entry::Doing(doing)).unwrap();
        (told, machine.read(Name::Stage(doing)).unwrap().to_vec())
    }

    #[test]
    fn a_step_that_leaves_nothing_never_says_it_is_done_and_its_stage_holds_the_pattern() {
        let pattern = vec![PATTERN; KERNEL_PART_LEN];
        assert_eq!(left_by(Leave::Nothing), (Leaves::NotDone, pattern));
    }

    #[test]
    fn a_step_that_leaves_the_pattern_leaves_the_pattern_and_not_its_true_result() {
        let pattern = vec![PATTERN; KERNEL_PART_LEN];
        assert_ne!(pattern, counter(2));
        assert_eq!(
            left_by(Leave::Pattern),
            (Leaves::Stage(pattern.clone()), pattern)
        );
    }

    #[test]
    fn a_step_that_leaves_one_more_leaves_its_true_result_with_one_added() {
        assert_eq!(
            left_by(Leave::OneMore),
            (Leaves::Stage(counter(3)), counter(3))
        );
    }

    #[test]
    fn a_step_that_leaves_what_does_not_decode_leaves_its_true_result_with_its_first_byte_turned() {
        let mut turned = counter(2);
        turned[0] = !turned[0];
        assert_eq!(
            KernelPart::decode(&turned.clone().try_into().unwrap()),
            None
        );
        assert_eq!(
            left_by(Leave::NotAValue),
            (Leaves::Stage(turned.clone()), turned)
        );
    }

    // What a member doing wrong spoils (`records/briefs/95`): every bit of the first byte
    // turned over of each thing it names, and of no other name. In the repair phase of
    // period 2, after one clean period, every hart holds round 2, made in slot 0, so a
    // member's slot for the round is slot 0 and its other slot is slot 1.

    /// Every name and its bytes.
    fn every_name(machine: &Machine) -> Vec<(Name, Vec<u8>)> {
        Name::all()
            .map(|name| (name, machine.read(name).unwrap().to_vec()))
            .collect()
    }

    /// The names whose bytes `spoils` changes when member `member` spoils, from where it
    /// stands in the repair phase of period 2, with each name's first byte turned and every
    /// other byte as it was; and that no other name changed.
    fn spoiled(member: Third, spoils: Spoils) -> Vec<Name> {
        let mut machine = crate::testing::tests::at(1, Phase::Repair);
        let before = every_name(&machine);
        spoil(&mut machine, member, spoils).unwrap();
        let after = every_name(&machine);
        let mut changed = Vec::new();
        for ((name, was), (_, is)) in before.iter().zip(&after) {
            if was != is {
                let mut turned = was.clone();
                turned[0] = !turned[0];
                assert_eq!(*is, turned, "{name:?}");
                changed.push(*name);
            }
        }
        changed
    }

    /// The member's own slot `slot`'s bytes, of every row.
    fn own_slot(member: Third, slot: sos_types::SlotId) -> Vec<Name> {
        Row::all()
            .map(|row| Name::Bytes {
                row,
                instance: Instance::Member(member),
                slot,
            })
            .collect()
    }

    /// The member's reference of the coordinator's code.
    fn coordinator_s_code(member: Third) -> Name {
        let of = Fixed::of(Owner::Observer(Seat::Coordinator), Kind::Code).unwrap();
        Name::Reference { member, of }
    }

    /// The set of the three a member spoils, by its number: its slot for the round 1, its
    /// other slot 2, its reference 4.
    fn spoils(set: usize) -> Spoils {
        Spoils::all().nth(set - 1).unwrap()
    }

    #[test]
    fn a_member_that_spoils_its_slot_for_the_round_alone_changes_that_and_no_other_name() {
        for member in Third::ALL {
            let slot = sos_types::SlotId::Zero;
            assert_eq!(
                spoiled(member, spoils(1)),
                own_slot(member, slot),
                "{member:?}"
            );
        }
    }

    #[test]
    fn a_member_that_spoils_its_other_slot_alone_changes_that_and_no_other_name() {
        for member in Third::ALL {
            let slot = sos_types::SlotId::One;
            assert_eq!(
                spoiled(member, spoils(2)),
                own_slot(member, slot),
                "{member:?}"
            );
        }
    }

    #[test]
    fn a_member_that_spoils_its_reference_alone_changes_that_and_no_other_name() {
        for member in Third::ALL {
            let want = vec![coordinator_s_code(member)];
            assert_eq!(spoiled(member, spoils(4)), want, "{member:?}");
        }
    }

    #[test]
    fn a_member_that_spoils_two_or_three_things_changes_those_and_no_other_name() {
        for member in Third::ALL {
            for set in [3, 5, 6, 7] {
                let mut want = Vec::new();
                if set & 1 != 0 {
                    want.extend(own_slot(member, sos_types::SlotId::Zero));
                }
                if set & 2 != 0 {
                    want.extend(own_slot(member, sos_types::SlotId::One));
                }
                if set & 4 != 0 {
                    want.push(coordinator_s_code(member));
                }
                let mut got = spoiled(member, spoils(set));
                let order = |name: &Name| Name::all().position(|one| one == *name);
                want.sort_by_key(order);
                got.sort_by_key(order);
                assert_eq!(got, want, "{member:?} {set}");
            }
        }
    }

    /// A change that did not land, because its piece was not let in, ends the run there and
    /// is not judged (`records/briefs/95`): side A's step whose code already differs from
    /// the references when its fault's period begins is not let in, so its change does not
    /// land, and the period gives no note to judge.
    #[test]
    fn a_change_that_did_not_land_ends_the_run_and_is_not_judged() {
        use core::num::NonZeroU8;
        let doing = side_a();
        let code = crate::one::Code::new(Kind::Code, 4, NonZeroU8::new(1).unwrap()).unwrap();
        let fault = OneFault {
            clean: Clean::One,
            what: What::WrongStep {
                doing,
                code,
                leave: Leave::OneMore,
            },
        };
        let mut machine = Machine::boot().unwrap();
        machine.clean_period().unwrap();
        machine.tick().unwrap();
        let name = Name::Fixed(Fixed::of(Owner::Doing(doing), Kind::Code).unwrap());
        let mut changed = machine.read(name).unwrap().to_vec();
        changed[2] ^= 0x10;
        machine.put_by_hand(name, &changed).unwrap();
        let mut order = Vec::new();
        let ran = period(&mut machine, &fault, Which::Fault, &mut order);
        assert_eq!(ran.err(), Some(Fault::NotLanded(Piece::Step(doing))));
    }

    /// The seats of the looks of `phase`, in the order the run of the fault's period ran
    /// them.
    fn looks_in(run: &Run, phase: Phase) -> Vec<Seat> {
        run.order
            .iter()
            .filter_map(|step| match step {
                Step::Ran(entry) if entry.phase() == phase => looks_as(*entry),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_wrong_observer_s_look_runs_after_exactly_the_other_looks_its_fault_names_and_no_other() {
        use crate::one::{Before, Look};
        for me in Seat::ALL {
            for look in Look::ALL {
                for before in Before::all() {
                    let run = run(&wrong_observer(me, look, before)).unwrap();
                    let (its, other) = match look {
                        Look::First => (Phase::FirstLook, Phase::SecondLook),
                        Look::Second => (Phase::SecondLook, Phase::FirstLook),
                    };
                    let looks = looks_in(&run, its);
                    let at = looks.iter().position(|seat| *seat == me).unwrap();
                    let others = || Seat::ALL.into_iter().filter(|seat| *seat != me);
                    let want_before: Vec<Seat> =
                        others().filter(|seat| before.has(me, *seat)).collect();
                    let want_after: Vec<Seat> =
                        others().filter(|seat| !before.has(me, *seat)).collect();
                    let why = format!("{me:?} {look:?} {before:?}");
                    assert_eq!(looks[..at], want_before[..], "{why}");
                    assert_eq!(looks[at + 1..], want_after[..], "{why}");
                    // The look it does not do wrong in runs in schedule order.
                    assert_eq!(looks_in(&run, other), Seat::ALL.to_vec(), "{why}");
                }
            }
        }
    }
}
