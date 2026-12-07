//! Short words for what the run of a system with a program prints: a fault whole, where it
//! lands, and what the program's looks found and its repair wrote. A fault of the kernel's
//! scope is said in the run without a program's own words.

use super::count::{Counted, Lately, Value};
use super::judge::{Broke, ScopedJudged};
use super::note::ScopedRun;
use super::one::{ProgramWhat, ScopedCode, ScopedFault, ScopedStopAt};
use super::place::{ScopedBetween, ScopedPlace, ScopedWithin};
use crate::one::{Cut, Lie};
use crate::program::{ProgramChange, ProgramDid, ProgramEntry, Scoped};
use crate::words;
use sos_parts::program::Name;
use sos_types::program::Verdict;
use sos_types::{Hart, Seat, HARTS};

/// A program's name.
pub fn name(name: Name) -> String {
    let seat = words::seat;
    let hart = words::hart;
    match name {
        Name::Label(slot) => format!("p.{}.label", slot.index()),
        Name::Bytes(slot) => format!("p.{}.bytes", slot.index()),
        Name::Changed(slot) => format!("p.{}.changed", slot.index()),
        Name::Round(of) => format!("p.round.{}", hart(of)),
        Name::First { by, copy } => format!("p.first.{}.{}", seat(by), hart(copy)),
        Name::Second { by, copy } => format!("p.second.{}.{}", seat(by), hart(copy)),
        Name::About { by, copy } => format!("p.about.{}.{}", seat(Seat::Member(by)), hart(copy)),
        Name::Vote { by, copy } => format!("p.vote.{}.{}", hart(by), hart(copy)),
        Name::Reference { member, of } => {
            format!("p.ref.{}.{}", seat(Seat::Member(member)), of.id().index())
        }
        Name::Fixed(fixed) => format!("p.fixed.{}", fixed.id().index()),
        Name::StagePeriod => "p.stage.period".to_string(),
        Name::Head => "p.stage.head".to_string(),
        Name::Body => "p.stage.body".to_string(),
    }
}

/// A program's entry.
pub fn program_entry(entry: ProgramEntry) -> String {
    match entry {
        ProgramEntry::About(member) => format!("p.about.{}", words::seat(Seat::Member(member))),
        ProgramEntry::FirstLook(seat) => format!("p.first-look.{}", words::seat(seat)),
        ProgramEntry::Doing => "p.doing".to_string(),
        ProgramEntry::SecondLook(seat) => format!("p.second-look.{}", words::seat(seat)),
        ProgramEntry::Vote(hart) => format!("p.vote.{}", words::hart(hart)),
        ProgramEntry::Record(hart) => format!("p.record.{}", words::hart(hart)),
        ProgramEntry::Repair(hart) => format!("p.repair.{}", words::hart(hart)),
    }
}

/// An entry of either scope.
pub fn scoped(entry: Scoped) -> String {
    match entry {
        Scoped::Kernel(entry) => words::entry(entry),
        Scoped::Program(entry) => program_entry(entry),
    }
}

/// A place between entries of a period with a program.
fn between(at: ScopedBetween) -> String {
    let ran: Vec<String> = at.ran().into_iter().map(scoped).collect();
    if ran.is_empty() {
        format!("edge before {:?}", at.phase())
    } else {
        format!("in {:?} after {}", at.phase(), ran.join(" "))
    }
}

/// A place.
fn place(at: ScopedPlace) -> String {
    match at {
        ScopedPlace::Between(one) => between(one),
        ScopedPlace::Within(ScopedWithin::StageBeforeStep) => {
            "stage before the step, in p.doing after 3".to_string()
        }
        ScopedPlace::Within(ScopedWithin::StageBeforeCopy) => {
            "stage before the copy, in p.doing after 4".to_string()
        }
    }
}

/// A byte of a piece's code or page table, with whose it is.
fn code(code: ScopedCode, whose: &str) -> String {
    format!("{whose} {code:?}")
}

/// What a wrong piece gives each hart.
fn answers(answers: [Lie; HARTS]) -> String {
    let each: Vec<String> = answers
        .into_iter()
        .zip(Hart::ALL)
        .map(|(lie, to)| format!("{} {lie:?}", words::hart(to)))
        .collect();
    format!("[{}]", each.join(", "))
}

/// Where a fault lands, with the clean periods before it: the key its course is counted
/// under.
pub fn lands(fault: &ScopedFault) -> String {
    let what = match fault {
        ScopedFault::Kernel(one) => return words::lands(one),
        ScopedFault::Program { what, .. } => what,
    };
    let at = match what {
        ProgramWhat::Stored { at, .. } => place(*at),
        ProgramWhat::WrongStep { .. } => "inside p.doing's step".to_string(),
        ProgramWhat::WrongObserver { seat, look, .. } => {
            let look = match look {
                crate::one::Look::First => "first",
                crate::one::Look::Second => "second",
            };
            format!("inside p.{look}-look.{}", words::seat(*seat))
        }
        ProgramWhat::WrongAbout { member, .. } => {
            format!("inside p.about.{}", words::seat(Seat::Member(*member)))
        }
        ProgramWhat::EndsEarly { entry, after } => {
            format!("{} after {after}", program_entry(*entry))
        }
        ProgramWhat::Slow { hart, .. } => format!("{} slow", words::hart(*hart)),
        ProgramWhat::Stops { hart, at } => match at {
            ScopedStopAt::Edge(phase) => {
                format!("{} stops at the edge before {phase:?}", words::hart(*hart))
            }
            ScopedStopAt::Inside { entry, after } => format!(
                "{} stops in {} after {after}",
                words::hart(*hart),
                scoped(*entry)
            ),
        },
    };
    format!("clean {}, {at}", fault.clean().periods())
}

/// A fault, whole: enough to put it in again by hand.
pub fn fault(fault: &ScopedFault) -> String {
    let what = match fault {
        ScopedFault::Kernel(one) => return format!("kernel's: {}", words::fault(one)),
        ScopedFault::Program { what, .. } => what,
    };
    let said = match what {
        ProgramWhat::Stored { change, .. } => match change {
            ProgramChange::Byte(byte) => format!(
                "stored: {} byte {} turned {:#04x}",
                name(byte.name()),
                byte.at(),
                byte.turn()
            ),
            ProgramChange::Label(label) => {
                format!("stored: {} set to {:?}", name(label.name()), label.label())
            }
        },
        ProgramWhat::WrongStep { code: one, leave } => {
            format!("wrong step: {}, leaves {leave:?}", code(*one, "step"))
        }
        ProgramWhat::WrongObserver {
            seat,
            code: one,
            look,
            answers: told,
            before,
        } => format!(
            "wrong observer: {}, at its {look:?} look gives {}, after {before:?}",
            code(*one, &words::seat(*seat)),
            answers(*told)
        ),
        ProgramWhat::WrongAbout {
            member,
            code: one,
            answers: told,
            before,
        } => format!(
            "wrong member about the program: {}, gives {}, after {before:?}",
            code(*one, &words::seat(Seat::Member(*member))),
            answers(*told)
        ),
        ProgramWhat::EndsEarly { .. } => "ends early".to_string(),
        ProgramWhat::Slow { cuts, .. } => {
            let each: Vec<String> = cuts
                .iter()
                .map(|(one, cut)| match cut {
                    Cut::Whole => format!("{} whole", scoped(*one)),
                    Cut::After(after) => format!("{} after {after}", scoped(*one)),
                    Cut::NotBegun => format!("{} not begun", scoped(*one)),
                })
                .collect();
            format!("slow: {}", each.join(", "))
        }
        ProgramWhat::Stops { .. } => "stops".to_string(),
    };
    format!("{said}; {}", lands(fault))
}

/// What the program's looks found and its repair wrote from the fault's period on: for
/// each period with a look about the program that was not clear, an entry of it not
/// entered or cut, or a repair write, how many periods after the fault's it is.
pub fn program_course(run: &ScopedRun) -> String {
    let from = run
        .program
        .iter()
        .skip_while(|note| note.period != run.kernel.fault_period);
    let mut parts = Vec::new();
    for (after, note) in from.enumerate() {
        let mut said = Vec::new();
        for outcome in &note.ran {
            for did in &outcome.did {
                match did {
                    ProgramDid::Look(Some(Verdict::Found(finding))) => {
                        said.push(format!("{}={finding:?}", program_entry(outcome.entry)));
                    }
                    ProgramDid::Look(Some(Verdict::Clear { .. }) | None) => {}
                    _ => {}
                }
            }
            if outcome.not_entered.is_some() {
                said.push(format!("{} not entered", program_entry(outcome.entry)));
            }
            if outcome.entry.phase() == crate::Phase::Repair {
                said.extend(
                    outcome
                        .writes
                        .iter()
                        .map(|write| format!("repair {}", name(write.name))),
                );
            }
        }
        if !said.is_empty() {
            parts.push(format!("+{after}: {}", said.join(" ")));
        }
    }
    if parts.is_empty() {
        "nothing found, nothing repaired".to_string()
    } else {
        parts.join("; ")
    }
}

/// What is counted of a run, in words.
pub fn counted(counted: Counted) -> (String, String) {
    let value = match counted.value {
        Value::Right => "the counter's own function of its rounds and keys",
        Value::Wrong => "not the counter's function",
        Value::NoState => "a round the function gives no value",
        Value::NotLabelled => "its slot not labelled for its round",
        Value::NoRound => "no round held by three harts",
    };
    let lately = match counted.lately {
        Lately::Both => "recorded in both",
        Lately::SeventhAlone => "recorded in the seventh alone",
        Lately::EighthAlone => "recorded in the eighth alone",
        Lately::Neither => "recorded in neither",
        Lately::NotRun => "the run ended before the eighth",
    };
    (value.to_string(), lately.to_string())
}

/// A judgement in words.
pub fn judged(judged: ScopedJudged) -> String {
    match judged {
        ScopedJudged::Pass { kernel, program } => {
            let kernel = kernel.map_or("no work as the page says".to_string(), |back| {
                format!("the kernel's scope back in {back}")
            });
            let program = program.map_or(String::new(), |back| {
                format!(", the program back in {back}")
            });
            format!("passes, {kernel}{program}")
        }
        ScopedJudged::Fail { broke, period } => match broke {
            Broke::Kernel(rule) => {
                format!("fails the kernel's {rule:?} in period {}", period.get())
            }
            Broke::Program(rule) => format!("fails {rule:?} in period {}", period.get()),
        },
    }
}
