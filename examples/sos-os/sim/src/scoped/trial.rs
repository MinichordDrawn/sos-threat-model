//! The run of one fault of a system with a program: the one function that knows how such a
//! run goes. `records/briefs/132`, decided 3 to 6; `simulator.md`, "A run", said for the
//! system with the counter.
//!
//! As the run without a program: from boot, no clean period, one or two; the fault's period,
//! with the fault; eight periods more with no other fault; and three more, the end key typed
//! in the first of them, the run ending at the last or right after a send that asks the end.
//! Every period runs the period with a program phase by phase, the kernel's entries as the
//! run without a program runs them for a fault of the kernel's scope, by its own function,
//! and each program's entry right after the kernel's entry it follows in the period with a
//! program. A fault of the program's things lands between entries of both scopes, after
//! every subset of its phase's entries; a piece of the program's doing wrong does so in its
//! one entry of the fault's period, the ring's other looks its fault names run first.
//!
//! [`twin`] makes the run claim 2 holds the kernel's scope of the run with the fault to,
//! typed alike: [`without`], the same run with no fault, for a fault of the program's
//! things; [`alone`], the same run in the system alone, for a fault of the kernel's scope and
//! a hart slow or stopped (`records/briefs/136`, item 3).

use super::note::{GateRead, ProgramNote, ScopedRun, ShownRead, VoteRead};
use super::one::{ProgramWhat, ScopedFault, ScopedStopAt, Twin};
use super::place::{entries_of, phase_of, ScopedPlace};
use crate::note::{Drains, Note, Run, Step};
use crate::one::{Cut, Lie, Look};
use crate::outcome::{Limit, Outcome};
use crate::program::{
    with_a_program, Call, ProgramDid, ProgramEntry, ProgramHand, ProgramHow, ProgramOutcome,
    ProgramTold, Scoped, StepEnds,
};
use crate::trial::{self as kernel, Which, GIVEN};
use crate::{Entry, Fault, Machine, Phase, Typed};
use core::cmp::Ordering;
use sos_parts::map::Name as KernelName;
use sos_parts::program::{Name, System, ALONE, STEP_HART, WITH_A_COUNTER};
use sos_parts::tables::{Row, KERNEL_PART};
use sos_types::program::{Finding, FixedId, Round, Verdict};
use sos_types::{Hart, Instance, Seat, SlotId, Third, Tick, HARTS};

/// One step of a period with a program: an entry of either scope run, or the fault landing
/// between entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScopedStep {
    /// An entry was run, whole or not.
    Ran(Scoped),
    /// The fault landed between entries.
    Landed,
}

/// Whether a run goes on after a period, or ended in it, right after a send that asked the
/// end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Going {
    /// The next period may follow.
    On,
    /// A send asked the end, and nothing ran after it.
    Ended,
}

/// Runs `fault` from boot in a system with the counter, with what `typed` gives for each
/// period put in the device before that period's in slice, and gives back what happened.
pub fn run_typed(fault: &ScopedFault, typed: &Typed) -> Result<ScopedRun, Fault> {
    run_typed_in(WITH_A_COUNTER, fault, typed)
}

/// The run [`run_typed`] makes of `fault`, typed alike, in `system`: the tool beside the
/// machine holds its runs to the machine's system's, which has Bonk (`records/briefs/141`,
/// decided 8).
pub fn run_typed_in(
    system: System,
    fault: &ScopedFault,
    typed: &Typed,
) -> Result<ScopedRun, Fault> {
    runs(fault, typed, true, system)
}

/// The same run as [`run_typed`] of `fault`, typed alike, with no fault put in: its clean
/// periods, its fault's period and the periods after it all run clean.
pub fn without(fault: &ScopedFault, typed: &Typed) -> Result<ScopedRun, Fault> {
    runs(fault, typed, false, WITH_A_COUNTER)
}

/// The same run as [`run_typed`] of `fault`, typed alike, in the system alone: the kernel's
/// entries run as the fault has them, by the run without a program's own functions for a
/// fault of the kernel's scope, and no program's entry, since the system alone has none.
/// For a hart slow or stopped, its kernel's entries are cut or not run as in the run with
/// the counter, where a cut or a stop inside a program's entry leaves the hart's kernel's
/// entries before it whole and those after it not run. Its program's notes hold every byte
/// of the kernel's scope at each period's end, and nothing of a program's.
pub fn alone(fault: &ScopedFault, typed: &Typed) -> Result<ScopedRun, Fault> {
    runs(fault, typed, true, ALONE)
}

/// The run claim 2 holds `fault`'s run to, typed alike, or `None` where it is held to none:
/// as [`ScopedFault::claims`] says.
pub fn twin(fault: &ScopedFault, typed: &Typed) -> Result<Option<ScopedRun>, Fault> {
    match fault.claims().alike {
        None => Ok(None),
        Some(Twin::Clean) => without(fault, typed).map(Some),
        Some(Twin::Alone) => alone(fault, typed).map(Some),
    }
}

/// The run of `fault` in `system`, or, where `with` is false, of no fault in its place.
fn runs(
    fault: &ScopedFault,
    typed: &Typed,
    with: bool,
    system: System,
) -> Result<ScopedRun, Fault> {
    let clean = fault.clean();
    let fault_period = Tick::new(clean.periods().checked_add(1).ok_or(Fault::Count)?);
    let last = Tick::new(fault_period.get().checked_add(GIVEN).ok_or(Fault::Count)?);
    let periods = (0..clean.periods())
        .map(|_| Which::Clean)
        .chain([Which::Fault])
        .chain((0..GIVEN).map(|_| Which::After))
        .map(|which| if with { which } else { Which::Clean });
    let mut machine = Machine::boot_system(system)?;
    let mut notes = Vec::new();
    let mut program = Vec::new();
    let mut order = Vec::new();
    for which in periods {
        let now = machine.tick()?;
        machine.type_in(typed.in_period(now));
        let (note, ours, going) = period(&mut machine, fault, which, &mut order)?;
        notes.push(note);
        program.push(ours);
        if going == Going::Ended {
            break;
        }
    }
    Ok(ScopedRun {
        kernel: Run {
            fault_period,
            lands_in: fault.lands_in(),
            periods: notes,
            last,
            order,
        },
        program,
    })
}

/// One period of the run, phase by phase, noting what the judge reads of both scopes. The
/// kernel's steps of the fault's period go into `order`, as the run without a program puts
/// them.
fn period(
    machine: &mut Machine,
    fault: &ScopedFault,
    which: Which,
    order: &mut Vec<Step>,
) -> Result<(Note, ProgramNote, Going), Fault> {
    let now = machine.now();
    let mut note = Note {
        period: now,
        record_start: [sos_types::Round::ZERO; HARTS],
        record_end: [sos_types::Round::ZERO; HARTS],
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
    let mut ours = ProgramNote {
        period: now,
        record_start: [Round::ZERO; HARTS],
        record_end: [Round::ZERO; HARTS],
        ran: Vec::new(),
        landed_after: None,
        gates: Vec::new(),
        votes: Vec::new(),
        kernel: Vec::new(),
        end: Vec::new(),
    };
    let mut going = Going::On;
    let has_a_program = machine.has_a_program();
    'phases: for phase in Phase::ALL {
        if phase == Phase::Record {
            note.record_start = kernel::rounds(machine)?;
            ours.record_start = program_rounds(machine)?;
        }
        for step in steps(fault, which, phase) {
            match step {
                ScopedStep::Landed => {
                    if which == Which::Fault {
                        order.push(Step::Landed);
                    }
                    land(machine, fault)?;
                    ours.landed_after = Some(ours.ran.len());
                }
                ScopedStep::Ran(Scoped::Kernel(entry)) => {
                    if which == Which::Fault {
                        order.push(Step::Ran(entry));
                    }
                    match kernel_entry(machine, fault, which, entry)? {
                        Some(outcome) => {
                            note.ran.push(entry);
                            if let (Which::Fault, ScopedFault::Kernel(one)) = (which, fault) {
                                if kernel::landed(&outcome) {
                                    order.extend(one.wrong_in().map(Step::DidWrong));
                                }
                            }
                            let asks = outcome.asks_the_end();
                            kernel::keep(&mut note, outcome);
                            if asks {
                                going = Going::Ended;
                                break 'phases;
                            }
                        }
                        None if entry == Entry::Drain => note.drains.push(if is_slow(fault) {
                            Drains::NotBegun
                        } else {
                            Drains::NotRun
                        }),
                        None => {}
                    }
                }
                // The system alone has no program's entry.
                ScopedStep::Ran(Scoped::Program(_)) if !has_a_program => {}
                ScopedStep::Ran(Scoped::Program(entry)) => {
                    if let Some(outcome) = program_entry(machine, fault, which, entry, &mut ours)? {
                        // A change landing inside the doing landed in this entry: the note
                        // says how many came before the entry it landed in.
                        if outcome.hand.is_landed() {
                            ours.landed_after = Some(ours.ran.len());
                        }
                        ours.ran.push(outcome);
                    }
                }
            }
        }
        if phase == Phase::Record {
            note.record_end = kernel::rounds(machine)?;
            ours.record_end = program_rounds(machine)?;
        }
    }
    if going == Going::Ended {
        note.record_start = kernel::rounds(machine)?;
        note.record_end = note.record_start;
        ours.record_start = program_rounds(machine)?;
        ours.record_end = ours.record_start;
    }
    note.end = KernelName::all()
        .filter(|name| {
            matches!(
                name,
                KernelName::Round(_)
                    | KernelName::Label { .. }
                    | KernelName::Bytes { .. }
                    | KernelName::Reference { .. }
                    | KernelName::Fixed(_)
                    | KernelName::Input(_)
            )
        })
        .map(|name| {
            Ok((
                name,
                machine.read(name).ok_or(Fault::Unmapped(name))?.to_vec(),
            ))
        })
        .collect::<Result<_, Fault>>()?;
    ours.kernel = machine.kernel_bytes();
    ours.end = machine.program_bytes();
    Ok((note, ours, going))
}

/// Whether the fault is a slow hart's, whose drain not begun leaves what was typed.
const fn is_slow(fault: &ScopedFault) -> bool {
    matches!(
        fault,
        ScopedFault::Kernel(crate::one::OneFault {
            what: crate::one::What::Slow { .. },
            ..
        }) | ScopedFault::Program {
            what: ProgramWhat::Slow { .. },
            ..
        }
    )
}

/// The program's entries that follow `entry` of the kernel's in the period with a program,
/// up to the next of the kernel's.
fn attached(entry: Entry) -> Vec<ProgramEntry> {
    let mut after = None;
    let mut all = Vec::new();
    for scoped in with_a_program() {
        match scoped {
            Scoped::Kernel(one) => after = Some(one),
            Scoped::Program(one) if after == Some(entry) => all.push(one),
            Scoped::Program(_) => {}
        }
    }
    all
}

/// The steps of `phase` in a period of the run, in order. For a fault of the kernel's
/// scope, its kernel's steps as the run without a program takes them, each kernel's entry
/// followed by the program's entries it is followed by in the period with a program. For a
/// fault of the program's things, the phase's entries of both scopes in the period's order;
/// in the fault's period, where the fault lands between entries, those its place names, the
/// landing, and the rest; and around a wrong piece's look, the others its fault names first.
fn steps(fault: &ScopedFault, which: Which, phase: Phase) -> Vec<ScopedStep> {
    let ScopedFault::Program { .. } = fault else {
        let ScopedFault::Kernel(one) = fault else {
            return Vec::new();
        };
        return kernel::steps(one, which, phase)
            .into_iter()
            .flat_map(|step| match step {
                Step::Ran(entry) => core::iter::once(ScopedStep::Ran(Scoped::Kernel(entry)))
                    .chain(
                        attached(entry)
                            .into_iter()
                            .map(|one| ScopedStep::Ran(Scoped::Program(one))),
                    )
                    .collect::<Vec<_>>(),
                Step::Landed => vec![ScopedStep::Landed],
                Step::DidWrong(_) => Vec::new(),
            })
            .collect();
    };
    let entries = around_wrong(fault, which, entries_of(phase));
    let landing = match (which, fault.between()) {
        (Which::Fault, Some(at)) if at.phase() == phase => Some(at),
        _ => None,
    };
    let Some(at) = landing else {
        return entries.into_iter().map(ScopedStep::Ran).collect();
    };
    let (ran, rest): (Vec<Scoped>, Vec<Scoped>) =
        entries.into_iter().partition(|entry| at.has_run(*entry));
    ran.into_iter()
        .map(ScopedStep::Ran)
        .chain([ScopedStep::Landed])
        .chain(rest.into_iter().map(ScopedStep::Ran))
        .collect()
}

/// `entries`, of a phase, put in order around the look a wrong piece of the program does
/// wrong in, in the fault's period: the others of its kind its fault names first, then its
/// own, then the rest of its kind, each after every entry not of its kind. An observer of the
/// program's ring is held to its ring's other looks of the phase, an OS member to the other
/// two members' entries for the program.
fn around_wrong(fault: &ScopedFault, which: Which, entries: Vec<Scoped>) -> Vec<Scoped> {
    let ScopedFault::Program { what, .. } = fault else {
        return entries;
    };
    let (mine, before): (Scoped, Box<dyn Fn(Scoped) -> Option<bool>>) = match what {
        ProgramWhat::WrongObserver {
            seat, look, before, ..
        } => {
            let (me, before, seat, look) = (*seat, *before, *seat, *look);
            let of = move |entry: Scoped| match (entry, look) {
                (Scoped::Program(ProgramEntry::FirstLook(one)), Look::First)
                | (Scoped::Program(ProgramEntry::SecondLook(one)), Look::Second) => {
                    Some(before.has(me, one))
                }
                _ => None,
            };
            let mine = match look {
                Look::First => ProgramEntry::FirstLook(seat),
                Look::Second => ProgramEntry::SecondLook(seat),
            };
            (Scoped::Program(mine), Box::new(of))
        }
        ProgramWhat::WrongAbout { member, before, .. } => {
            let (me, before) = (*member, *before);
            let of = move |entry: Scoped| match entry {
                Scoped::Program(ProgramEntry::About(one)) => Some(before.has(me, one)),
                _ => None,
            };
            (Scoped::Program(ProgramEntry::About(me)), Box::new(of))
        }
        _ => return entries,
    };
    if which != Which::Fault || !entries.contains(&mine) {
        return entries;
    }
    let others: Vec<Scoped> = entries
        .iter()
        .copied()
        .filter(|one| before(*one).is_none())
        .collect();
    let first: Vec<Scoped> = entries
        .iter()
        .copied()
        .filter(|one| *one != mine && before(*one) == Some(true))
        .collect();
    let last: Vec<Scoped> = entries
        .iter()
        .copied()
        .filter(|one| *one != mine && before(*one) == Some(false))
        .collect();
    others
        .into_iter()
        .chain(first)
        .chain([mine])
        .chain(last)
        .collect()
}

/// The fault's change, put in by hand where it lands between entries.
fn land(machine: &mut Machine, fault: &ScopedFault) -> Result<(), Fault> {
    match fault {
        ScopedFault::Kernel(one) => kernel::land(machine, one),
        ScopedFault::Program {
            what: ProgramWhat::Stored { change, .. },
            ..
        } => {
            let name = change.name();
            let bytes = change.applied(machine.read_program(name).ok_or(Fault::NoProgram)?);
            machine.put_by_hand_program(name, &bytes)
        }
        ScopedFault::Program { .. } => Ok(()),
    }
}

/// How a hart's entry runs where it stops: in the fault's period, whole before the stop, to
/// its count where it stops inside it, and not at all after; in every later period, not at
/// all. Before and after are in the period's order.
fn stopped(entry: Scoped, at: ScopedStopAt, in_fault: bool) -> Option<Limit> {
    if !in_fault {
        return None;
    }
    match at {
        ScopedStopAt::Edge(phase) => (phase_of(entry) < phase).then_some(Limit::Whole),
        ScopedStopAt::Inside { entry: stop, after } => {
            let place = |one: Scoped| with_a_program().position(|other| other == one);
            match place(entry).cmp(&place(stop)) {
                Ordering::Less => Some(Limit::Whole),
                Ordering::Equal => Some(Limit::Writes(after)),
                Ordering::Greater => None,
            }
        }
    }
}

/// How far a slow hart's entry runs, as its cuts say: `None` where it is not begun.
fn cut(cuts: &[(Scoped, Cut)], entry: Scoped) -> Option<Limit> {
    match cuts.iter().find(|(one, _)| *one == entry) {
        Some((_, Cut::NotBegun)) => None,
        Some((_, Cut::After(after))) => Some(Limit::Writes(*after)),
        Some((_, Cut::Whole)) | None => Some(Limit::Whole),
    }
}

/// Runs one of the kernel's entries as the fault has it, or not at all. For a fault of the
/// kernel's scope, by the run without a program's own function; for a fault of the
/// program's things, whole, but a slow or a stopped hart's.
fn kernel_entry(
    machine: &mut Machine,
    fault: &ScopedFault,
    which: Which,
    entry: Entry,
) -> Result<Option<Outcome>, Fault> {
    let what = match fault {
        ScopedFault::Kernel(one) => return kernel::entry_run(machine, one, which, entry),
        ScopedFault::Program { what, .. } => what,
    };
    let in_fault = which == Which::Fault;
    let limit = match what {
        _ if which == Which::Clean => Some(Limit::Whole),
        ProgramWhat::Stops { hart, at } if entry.hart() == *hart => {
            stopped(Scoped::Kernel(entry), *at, in_fault)
        }
        ProgramWhat::Slow { hart, cuts } if in_fault && entry.hart() == *hart => {
            cut(cuts, Scoped::Kernel(entry))
        }
        _ => Some(Limit::Whole),
    };
    Ok(limit.map(|limit| machine.run(entry, limit)))
}

/// Runs one of the program's entries as the fault has it, or not at all, noting what a
/// doing or a vote read before it ran.
fn program_entry(
    machine: &mut Machine,
    fault: &ScopedFault,
    which: Which,
    entry: ProgramEntry,
    ours: &mut ProgramNote,
) -> Result<Option<ProgramOutcome>, Fault> {
    let Some(how) = how(machine, fault, which, entry)? else {
        return Ok(None);
    };
    let gate = match entry {
        ProgramEntry::Doing => Some(gate_read(machine)?),
        _ => None,
    };
    let vote = match entry {
        ProgramEntry::Vote(hart) => Some(vote_read(machine, hart)?),
        _ => None,
    };
    let landing = how.landing;
    let outcome = machine.run_program_how(entry, how);
    if let Some(landing) = landing {
        if !outcome.landed.is_landed() {
            return Err(Fault::ProgramNotLanded(landing.piece()));
        }
    }
    if let Some(mut gate) = gate {
        gate.stepped = outcome
            .did
            .iter()
            .any(|did| matches!(did, ProgramDid::Stepped { .. }));
        gate.copied = outcome.did.contains(&ProgramDid::Copied(true));
        ours.gates.push(gate);
    }
    ours.votes.extend(vote);
    Ok(Some(outcome))
}

/// How a program's entry runs as the fault has it, or `None` where it does not run.
fn how(
    machine: &Machine,
    fault: &ScopedFault,
    which: Which,
    entry: ProgramEntry,
) -> Result<Option<ProgramHow>, Fault> {
    let limited = |limit| ProgramHow {
        limit,
        ..ProgramHow::WHOLE
    };
    let ScopedFault::Program { what, .. } = fault else {
        return Ok(Some(ProgramHow::WHOLE));
    };
    if which == Which::Clean {
        return Ok(Some(ProgramHow::WHOLE));
    }
    let in_fault = which == Which::Fault;
    let scoped = Scoped::Program(entry);
    Ok(match what {
        ProgramWhat::Stops { hart, at } if entry.hart() == *hart => {
            stopped(scoped, *at, in_fault).map(limited)
        }
        ProgramWhat::Slow { hart, cuts } if in_fault && entry.hart() == *hart => {
            cut(cuts, scoped).map(limited)
        }
        ProgramWhat::EndsEarly { entry: one, after } if in_fault && *one == entry => {
            Some(limited(Limit::Writes(*after)))
        }
        ProgramWhat::Stored {
            change,
            at: ScopedPlace::Within(within),
        } if in_fault && within.entry() == entry => {
            let mut probe = machine.clone();
            probe.run_program_how(entry, limited(Limit::Writes(within.after())));
            let name = change.name();
            let bytes = change.applied(probe.read_program(name).ok_or(Fault::NoProgram)?);
            Some(ProgramHow {
                hand: Some(ProgramHand::new(within.after(), name, bytes)?),
                ..ProgramHow::WHOLE
            })
        }
        ProgramWhat::WrongStep { leave, .. } if in_fault && entry == ProgramEntry::Doing => {
            Some(ProgramHow {
                landing: fault.landing(),
                told: leave.body().map_or(ProgramTold::Nothing, ProgramTold::Body),
                ends: match leave {
                    super::one::StepLeave::Nothing => StepEnds::Never,
                    super::one::StepLeave::Late => StepEnds::Calls(Call::Late),
                    super::one::StepLeave::Pattern | super::one::StepLeave::NotTheStep => {
                        StepEnds::Calls(Call::InFirstHalf)
                    }
                },
                ..ProgramHow::WHOLE
            })
        }
        ProgramWhat::WrongObserver {
            seat,
            look,
            answers,
            ..
        } if in_fault && entry == look_entry(*seat, *look) => Some(ProgramHow {
            landing: fault.landing(),
            told: ProgramTold::Answers {
                entry,
                answers: lies(machine, seat.hart(), *answers, Finding::RoundsDiffer)?,
            },
            ..ProgramHow::WHOLE
        }),
        ProgramWhat::WrongAbout {
            member, answers, ..
        } if in_fault && entry == ProgramEntry::About(*member) => {
            let finding = Finding::FixedDiffers(FixedId::new(0).ok_or(Fault::NoFixed)?);
            Some(ProgramHow {
                landing: fault.landing(),
                told: ProgramTold::Answers {
                    entry,
                    answers: lies(machine, Seat::Member(*member).hart(), *answers, finding)?,
                },
                ..ProgramHow::WHOLE
            })
        }
        _ => Some(ProgramHow::WHOLE),
    })
}

/// The program's look of the observer in `seat` that `look` names.
const fn look_entry(seat: Seat, look: Look) -> ProgramEntry {
    match look {
        Look::First => ProgramEntry::FirstLook(seat),
        Look::Second => ProgramEntry::SecondLook(seat),
    }
}

/// What a wrong piece answers each hart: clear for the round its own hart holds for the
/// program, clear for the round after, a finding, or nothing. At the largest round there is
/// no round after, and that hart is given nothing.
fn lies(
    machine: &Machine,
    hart: Hart,
    answers: [Lie; HARTS],
    finding: Finding,
) -> Result<[Option<Verdict>; HARTS], Fault> {
    let held = program_round(machine, hart)?;
    Ok(answers.map(|lie| match lie {
        Lie::Clear => Some(Verdict::Clear { round: held }),
        Lie::ClearNext => held.next().map(|round| Verdict::Clear { round }),
        Lie::Finding => Some(Verdict::Found(finding)),
        Lie::Nothing => None,
    }))
}

/// The bytes at a kernel's name, as an array.
fn kernel_array<const N: usize>(machine: &Machine, name: KernelName) -> Result<[u8; N], Fault> {
    let bytes = machine.read(name).ok_or(Fault::Unmapped(name))?;
    <[u8; N]>::try_from(bytes).map_err(|_| Fault::WrongLength { name, length: N })
}

/// The bytes at a program's name, as an array.
fn program_array<const N: usize>(machine: &Machine, name: Name) -> Result<[u8; N], Fault> {
    let bytes = machine.read_program(name).ok_or(Fault::NoProgram)?;
    <[u8; N]>::try_from(bytes).map_err(|_| {
        Fault::Program(sos_period::program::ProgramFault::WrongLength { name, length: N })
    })
}

/// `hart`'s round number for the program.
fn program_round(machine: &Machine, hart: Hart) -> Result<Round, Fault> {
    Ok(Round::decode(&program_array(machine, Name::Round(hart))?))
}

/// The program's four round numbers, in hart order: round 0 throughout in the system alone,
/// which has none.
fn program_rounds(machine: &Machine) -> Result<[Round; HARTS], Fault> {
    let mut rounds = [Round::ZERO; HARTS];
    if !machine.has_a_program() {
        return Ok(rounds);
    }
    for (hart, round) in Hart::ALL.into_iter().zip(rounds.iter_mut()) {
        *round = program_round(machine, hart)?;
    }
    Ok(rounds)
}

/// What the program's doing reads at its gate, by the simulator's own reading: the step's
/// hart's own copies, and its two round numbers.
fn gate_read(machine: &Machine) -> Result<GateRead, Fault> {
    let hart = STEP_HART;
    let mut read = GateRead {
        kernel_held: kernel_array(machine, KernelName::Round(hart))?,
        kernel_first: [[0; sos_types::ANSWER_LEN]; sos_types::OBSERVERS],
        held: program_array(machine, Name::Round(hart))?,
        first: [[0; sos_types::ANSWER_LEN]; sos_types::OBSERVERS],
        about: [[0; sos_types::ANSWER_LEN]; sos_types::MEMBERS],
        stepped: false,
        copied: false,
    };
    for (by, to) in Seat::ALL.into_iter().zip(read.kernel_first.iter_mut()) {
        *to = kernel_array(machine, KernelName::First { by, copy: hart })?;
    }
    for (by, to) in Seat::ALL.into_iter().zip(read.first.iter_mut()) {
        *to = program_array(machine, Name::First { by, copy: hart })?;
    }
    for (by, to) in Third::ALL.into_iter().zip(read.about.iter_mut()) {
        *to = program_array(machine, Name::About { by, copy: hart })?;
    }
    Ok(read)
}

/// What `hart`'s vote for the program reads, by the simulator's own reading.
fn vote_read(machine: &Machine, hart: Hart) -> Result<VoteRead, Fault> {
    let answers = [[0; sos_types::ANSWER_LEN]; sos_types::OBSERVERS];
    let row = Row::of(KERNEL_PART).ok_or(Fault::Count)?;
    let instance = Instance::Side(hart.side());
    let slot = |slot: SlotId| -> Result<ShownRead, Fault> {
        Ok(ShownRead {
            label: kernel_array(
                machine,
                KernelName::Label {
                    row,
                    instance,
                    slot,
                },
            )?,
            bytes: kernel_array(
                machine,
                KernelName::Bytes {
                    row,
                    instance,
                    slot,
                },
            )?,
        })
    };
    let mut read = VoteRead {
        hart,
        kernel_first: answers,
        kernel_second: answers,
        first: answers,
        about: [[0; sos_types::ANSWER_LEN]; sos_types::MEMBERS],
        second: answers,
        slots: [slot(SlotId::Zero)?, slot(SlotId::One)?],
    };
    for (index, by) in Seat::ALL.into_iter().enumerate() {
        let copy = hart;
        if let Some(to) = read.kernel_first.get_mut(index) {
            *to = kernel_array(machine, KernelName::First { by, copy })?;
        }
        if let Some(to) = read.kernel_second.get_mut(index) {
            *to = kernel_array(machine, KernelName::Second { by, copy })?;
        }
        if let Some(to) = read.first.get_mut(index) {
            *to = program_array(machine, Name::First { by, copy })?;
        }
        if let Some(to) = read.second.get_mut(index) {
            *to = program_array(machine, Name::Second { by, copy })?;
        }
    }
    for (by, to) in Third::ALL.into_iter().zip(read.about.iter_mut()) {
        *to = program_array(machine, Name::About { by, copy: hart })?;
    }
    Ok(read)
}

/// The machine of a system with the counter as a fault of the program's things landing at
/// `place` after `clean` clean periods finds it: the clean run brought to that place in the
/// fault's period.
pub fn state_at(clean: crate::one::Clean, place: ScopedPlace) -> Result<Machine, Fault> {
    state_at_in(WITH_A_COUNTER, clean, place)
}

/// The machine [`state_at`] gives, of `system`: the tool beside the machine holds its runs
/// to the machine's system's, which has Bonk (`records/briefs/141`, decided 8).
pub fn state_at_in(
    system: System,
    clean: crate::one::Clean,
    place: ScopedPlace,
) -> Result<Machine, Fault> {
    let mut machine = chosen(system)?;
    for _ in 0..clean.periods() {
        machine.clean_scopes()?;
    }
    machine.tick()?;
    let whole = |machine: &mut Machine, entry: Scoped| match entry {
        Scoped::Kernel(entry) => {
            machine.run(entry, Limit::Whole);
        }
        Scoped::Program(entry) => {
            machine.run_program_how(entry, ProgramHow::WHOLE);
        }
    };
    match place {
        ScopedPlace::Between(at) => {
            for entry in with_a_program() {
                if phase_of(entry) < at.phase() || at.has_run(entry) {
                    whole(&mut machine, entry);
                }
            }
        }
        ScopedPlace::Within(within) => {
            let entry = Scoped::Program(within.entry());
            for one in with_a_program().take_while(|one| *one != entry) {
                whole(&mut machine, one);
            }
            let how = ProgramHow {
                limit: Limit::Writes(within.after()),
                ..ProgramHow::WHOLE
            };
            machine.run_program_how(within.entry(), how);
        }
    }
    Ok(machine)
}

/// `system` at boot, with a choosing key typed for period 1, as the counter's runs type it
/// first (`trial::typing_choosing`): its program is chosen in period 1 and shown from round
/// 1 (`records/briefs/138`, decided 8).
fn chosen(system: System) -> Result<Machine, Fault> {
    let mut machine = Machine::boot_system(system)?;
    machine.type_in(Typed::none().choosing_first().in_period(Tick::new(1)));
    Ok(machine)
}

/// How many writes each entry of both scopes makes in the fault's period when nothing is
/// wrong, after `clean` clean periods, in the period's order: a send's rows among its
/// writes.
pub fn clean_writes(clean: crate::one::Clean) -> Result<Vec<(Scoped, usize)>, Fault> {
    let mut machine = chosen(WITH_A_COUNTER)?;
    for _ in 0..clean.periods() {
        machine.clean_scopes()?;
    }
    machine.tick()?;
    Ok(with_a_program()
        .map(|entry| {
            let writes = match entry {
                Scoped::Kernel(one) => {
                    let outcome = machine.run(one, Limit::Whole);
                    outcome.writes.len().saturating_add(outcome.sent.len())
                }
                Scoped::Program(one) => {
                    machine.run_program_how(one, ProgramHow::WHOLE).writes.len()
                }
            };
            (entry, writes)
        })
        .collect())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
