//! Short words for what the fault runs print: names, entries, what a look found, where a
//! fault lands, and a fault whole. The forms of names and harts are the console's, so a
//! fault printed here can be put in again by hand there; the console depends on this crate
//! and not the other way, so the few forms needed are written again here.

use crate::change::Change;
use crate::note::{Drains, Found, Note, Run};
use crate::one::{Answers, Before, Code, Cut, MemberEntry, OneFault, Spoils, StopAt, What};
use crate::place::{Between, Place, Within};
use crate::{Ended, Entry, Piece};
use sos_parts::fixed::{Fixed, Kind, Owner};
use sos_parts::map::Name;
use sos_types::{Hart, Instance, Seat, Side, SlotId, Verdict};

/// A hart: `h` and its number.
pub fn hart(hart: Hart) -> String {
    format!("h{}", hart.index())
}

/// An observer: `c`, or `m` and the member's number.
pub fn seat(seat: Seat) -> String {
    match seat {
        Seat::Coordinator => "c".to_string(),
        Seat::Member(member) => format!("m{}", member.index()),
    }
}

/// An instance: its side, or its member.
fn instance(instance: Instance) -> String {
    match instance {
        Instance::Side(side) => side_word(side).to_string(),
        Instance::Member(member) => seat(Seat::Member(member)),
    }
}

/// A side.
const fn side_word(side: Side) -> &'static str {
    match side {
        Side::A => "A",
        Side::B => "B",
    }
}

/// A slot: its number.
const fn slot(slot: SlotId) -> usize {
    slot.index()
}

/// A part, by its row: the one part of this scope is the counter.
fn part(row: sos_parts::tables::Row) -> String {
    match row.number() {
        0 => "counter".to_string(),
        number => format!("part{number}"),
    }
}

/// A name, in the console's form.
pub fn name(name: Name) -> String {
    match name {
        Name::Label {
            row,
            instance: whose,
            slot: which,
        } => format!("{}.{}.{}.label", part(row), instance(whose), slot(which)),
        Name::Bytes {
            row,
            instance: whose,
            slot: which,
        } => format!("{}.{}.{}.bytes", part(row), instance(whose), slot(which)),
        Name::Round(of) => format!("round.{}", hart(of)),
        Name::First { by, copy } => format!("first.{}.{}", seat(by), hart(copy)),
        Name::Second { by, copy } => format!("second.{}.{}", seat(by), hart(copy)),
        Name::Vote { by, copy } => format!("vote.{}.{}", hart(by), hart(copy)),
        Name::Reference { member, of } => {
            format!("ref.{}.{}", seat(Seat::Member(member)), of.id().index())
        }
        Name::Fixed(fixed) => format!("fixed.{}", fixed.id().index()),
        Name::StagePeriod(doing) => {
            format!(
                "stage.{}.{}.period",
                part(doing.row()),
                side_word(doing.side())
            )
        }
        Name::Stage(doing) => format!("stage.{}.{}", part(doing.row()), side_word(doing.side())),
        Name::Input(copy) => format!("input.{}", copy.index()),
    }
}

/// A fixed thing, by its owner and kind, with its id.
fn fixed(fixed: Fixed) -> String {
    let owner = match fixed.owner() {
        Owner::Observer(one) => seat(one),
        Owner::Doing(doing) => format!("step.{}.{}", part(doing.row()), side_word(doing.side())),
        Owner::Kernel(one) => format!("kernel.{}", hart(one)),
    };
    let kind = match fixed.kind() {
        Kind::Code => "code",
        Kind::PageTable => "table",
    };
    format!("{owner} {kind} (fixed.{})", fixed.id().index())
}

/// An entry.
pub fn entry(entry: Entry) -> String {
    match entry {
        Entry::Drain => "drain.h0".to_string(),
        Entry::FirstLook(one) => format!("first-look.{}", seat(one)),
        Entry::Doing(doing) => format!("doing.{}.{}", part(doing.row()), side_word(doing.side())),
        Entry::Send => "send.h0".to_string(),
        Entry::SecondLook(one) => format!("second-look.{}", seat(one)),
        Entry::Vote(one) => format!("vote.{}", hart(one)),
        Entry::Record(one) => format!("record.{}", hart(one)),
        Entry::Repair(one) => format!("repair.{}", hart(one)),
    }
}

/// A verdict.
fn verdict(verdict: Option<Verdict>) -> String {
    match verdict {
        None => "-".to_string(),
        Some(Verdict::Clear { round }) => format!("clear {}", round.get()),
        Some(Verdict::Found(finding)) => format!("{finding:?}"),
    }
}

/// What a look found.
pub fn found(found: Found) -> String {
    match found {
        Found::Verdict(None) => "stopped".to_string(),
        Found::Verdict(one) => verdict(one),
        Found::Told(answers) => {
            let each: Vec<String> = answers.into_iter().map(verdict).collect();
            format!("told [{}]", each.join(", "))
        }
        Found::NotEntered => "not entered".to_string(),
    }
}

/// A place between entries: its phase and the entries that have run.
fn between(at: Between) -> String {
    let ran: Vec<String> = at.ran().into_iter().map(entry).collect();
    if ran.is_empty() {
        format!("edge before {:?}", at.phase())
    } else {
        format!("in {:?} after {}", at.phase(), ran.join(" "))
    }
}

/// A place inside an entry.
fn within(at: Within) -> String {
    let what = match at {
        Within::StageBeforeStep(_) => "stage before the step",
        Within::StageBeforeCopy(_) => "stage before the copy",
        Within::MemberCopied(_) => "own other slot after the copy",
    };
    format!("{what}, in {} after {}", entry(at.entry()), at.after())
}

/// A place.
fn place(at: Place) -> String {
    match at {
        Place::Between(one) => between(one),
        Place::Within(one) => within(one),
    }
}

/// A piece: its entry, and which piece of it where the entry has more than one.
pub fn piece(piece: Piece) -> String {
    match piece {
        Piece::Drain
        | Piece::FirstLook(_)
        | Piece::SecondLook(_)
        | Piece::Vote(_)
        | Piece::Record(_)
        | Piece::Send => entry(piece.entry()),
        Piece::CheckAndFill(_) => format!("{}'s check and fill", entry(piece.entry())),
        Piece::Step(_) => format!("{}'s step", entry(piece.entry())),
        Piece::Copy(_) => format!("{}'s copy", entry(piece.entry())),
        Piece::Repair(_) => format!("{}'s steps 1 to 3", entry(piece.entry())),
        Piece::MemberRepair(_) => format!("{}'s step 4", entry(piece.entry())),
    }
}

/// Where an owner doing wrong does wrong: the piece its change lands in, and the other
/// looks run before a wrong look.
fn wrong_in(fault: &OneFault) -> String {
    let Some(inside) = fault.wrong_in() else {
        return "no piece".to_string();
    };
    match fault.wrong_look() {
        Some((me, look)) => format!(
            "inside {}, after {}",
            piece(inside),
            before(me, look.before)
        ),
        None => format!("inside {}", piece(inside)),
    }
}

/// Where a fault lands, with the clean periods before it: the key its course is counted
/// under.
pub fn lands(fault: &OneFault) -> String {
    let clean = fault.clean.periods();
    let at = match &fault.what {
        What::Stored { at, .. } => place(*at),
        What::WrongStep { .. } | What::WrongCoordinator { .. } | What::WrongMember { .. } => {
            wrong_in(fault)
        }
        What::Kernel { at, .. } => between(*at),
        What::EndsEarly { entry: one, after } => format!("{} after {after}", entry(*one)),
        What::Slow { hart: one, .. } => format!("{} slow", hart(*one)),
        What::Stops { hart: one, at } => format!("{} stops {}", hart(*one), stop(*at)),
    };
    format!("clean {clean}, {at}")
}

/// Where a hart stops.
fn stop(at: StopAt) -> String {
    match at {
        StopAt::Edge(phase) => format!("at the edge before {phase:?}"),
        StopAt::Inside { entry: one, after } => format!("in {} after {after}", entry(one)),
    }
}

/// A byte of an owner's code or page table.
fn code(code: Code, owner: Owner) -> String {
    match code.change(owner) {
        Some(change) => {
            let thing = change.fixed().map_or_else(|| name(change.name()), fixed);
            format!("{thing} byte {} turned {:#04x}", change.at(), change.turn())
        }
        None => "no such thing".to_string(),
    }
}

/// What a wrong member spoils.
fn spoils(spoils: Spoils) -> String {
    let mut all = Vec::new();
    if spoils.round_slot() {
        all.push("own slot for the round");
    }
    if spoils.other_slot() {
        all.push("own other slot");
    }
    if spoils.reference() {
        all.push("ref of c's code");
    }
    all.join(" + ")
}

/// The other looks that run before a wrong observer's, of the seat `me`.
fn before(me: Seat, before: Before) -> String {
    let seats: Vec<String> = Seat::ALL
        .into_iter()
        .filter(|one| *one != me && before.has(me, *one))
        .map(seat)
        .collect();
    format!("[{}]", seats.join(" "))
}

/// What a wrong observer gives each hart, in hart order.
fn answers(answers: Answers) -> String {
    let each: Vec<String> = answers
        .each
        .into_iter()
        .zip(Hart::ALL)
        .map(|(lie, to)| format!("{} {lie:?}", hart(to)))
        .collect();
    format!("[{}]", each.join(", "))
}

/// A fault, whole: enough to put it in again by hand.
pub fn fault(fault: &OneFault) -> String {
    let what = match &fault.what {
        What::Stored { change, .. } => match change {
            Change::Byte(byte) => format!(
                "stored: {} byte {} turned {:#04x}",
                name(byte.name()),
                byte.at(),
                byte.turn()
            ),
            Change::Label(label) => {
                format!("stored: {} set to {:?}", name(label.name()), label.label())
            }
        },
        What::WrongStep {
            doing,
            code: one,
            leave,
        } => format!(
            "wrong step: {}, leaves {leave:?}",
            code(*one, Owner::Doing(*doing))
        ),
        What::WrongCoordinator { code: one, look } => format!(
            "wrong coordinator: {}, at its {:?} look gives {}",
            code(*one, Owner::Observer(Seat::Coordinator)),
            look.look,
            answers(look.answers)
        ),
        What::WrongMember {
            member,
            code: one,
            spoils: spoilt,
            wrong_in: inside,
        } => {
            let changed = code(*one, Owner::Observer(Seat::Member(*member)));
            match inside {
                MemberEntry::Look(look) => format!(
                    "wrong member: {changed}, at its {:?} look gives {} and spoils {}",
                    look.look,
                    answers(look.answers),
                    spoils(*spoilt)
                ),
                MemberEntry::StepFour => format!(
                    "wrong member: {changed}, at its step 4 spoils {}",
                    spoils(*spoilt)
                ),
            }
        }
        What::EndsEarly { .. } => "ends early".to_string(),
        What::Slow { cuts, .. } => {
            let each: Vec<String> = cuts
                .iter()
                .map(|(one, cut)| match cut {
                    Cut::Whole => format!("{} whole", entry(*one)),
                    Cut::After(after) => format!("{} after {after}", entry(*one)),
                    Cut::NotBegun => format!("{} not begun", entry(*one)),
                })
                .collect();
            format!("slow: {}", each.join(", "))
        }
        What::Stops { .. } => "stops".to_string(),
        What::Kernel {
            hart: one,
            code: byte,
            ..
        } => {
            format!("kernel: {}", code(*byte, Owner::Kernel(*one)))
        }
    };
    format!("{what}; {}", lands(fault))
}

/// A period's line: its number, its round numbers at the start and end of the record
/// phase, and what each look found.
pub fn period(note: &Note) -> String {
    let rounds = |rounds: &[sos_types::Round; 4]| -> String {
        let each: Vec<String> = rounds.iter().map(|one| one.get().to_string()).collect();
        each.join(" ")
    };
    let looks: Vec<String> = note
        .looks
        .iter()
        .map(|(one, seen)| format!("{}={}", entry(*one), found(*seen)))
        .collect();
    let repair: Vec<String> = note.repair.iter().map(|write| name(write.name)).collect();
    let refused: Vec<String> = note.not_entered.iter().map(|one| piece(*one)).collect();
    let refused = if refused.is_empty() {
        String::new()
    } else {
        format!("; not entered [{}]", refused.join(", "))
    };
    let drains: Vec<String> = note.drains.iter().map(drain).collect();
    let ended = if note.ran.last() == Some(&crate::Entry::Send) {
        "; ended at its send: no entry ran after it"
    } else {
        ""
    };
    format!(
        "period {}: {}; rounds [{}] -> [{}]; {}; repair [{}]{refused}{ended}",
        note.period.get(),
        drains.join(" "),
        rounds(&note.record_start),
        rounds(&note.record_end),
        looks.join(" "),
        repair.join(" ")
    )
}

/// What a drain did, in words: not made and why, or what it was answered and how many
/// copies it wrote (`records/briefs/104`, decided 7).
pub fn drain(drains: &Drains) -> String {
    let (drained, wrote, ended) = match drains {
        Drains::NotRun => return "drain not made: H0 had stopped".to_string(),
        Drains::NotBegun => return "drain not begun: H0 was slow".to_string(),
        Drains::Ran {
            drained,
            wrote,
            ended,
        } => (drained, wrote, ended),
    };
    let ended = match ended {
        Ended::Whole => String::new(),
        Ended::AtLimit => ", ended early".to_string(),
        Ended::Fault(fault) => format!(", stopped: {fault:?}"),
    };
    match (drained.made, drained.answered) {
        (Some(true), _) => format!("drain not made: the third copy is of this period{ended}"),
        (None, _) => format!("drain not made: it stopped before it read the third copy{ended}"),
        (Some(false), None) => format!("drain not made: it stopped before it asked{ended}"),
        (Some(false), Some(answered)) => {
            format!(
                "drain answered {answered}, wrote {} of 3 copies{ended}",
                wrote.len()
            )
        }
    }
}

/// What the looks found and repair wrote from the fault's period on, in words: for each
/// period with a look that was not clear, or a repair write, how many periods after the
/// fault's it is, those looks, and the names repair wrote.
pub fn course(run: &Run) -> String {
    let from = run
        .periods
        .iter()
        .skip_while(|note| note.period != run.fault_period);
    let mut parts = Vec::new();
    for (after, note) in from.enumerate() {
        let looks: Vec<String> = note
            .looks
            .iter()
            .filter(|(_, seen)| !matches!(seen, Found::Verdict(Some(Verdict::Clear { .. }))))
            .map(|(one, seen)| format!("{}={}", entry(*one), found(*seen)))
            .collect();
        let missing = crate::schedule()
            .into_iter()
            .filter(|one| matches!(one, Entry::FirstLook(_) | Entry::SecondLook(_)))
            .filter(|one| note.looks.iter().all(|(seen, _)| seen != one))
            .count();
        let repair: Vec<String> = note.repair.iter().map(|write| name(write.name)).collect();
        if looks.is_empty() && repair.is_empty() && missing == 0 {
            continue;
        }
        let mut line = format!("+{after}:");
        if !looks.is_empty() {
            line.push_str(&format!(" {}", looks.join(" ")));
        }
        if missing > 0 {
            line.push_str(&format!(" {missing} looks not run"));
        }
        if !repair.is_empty() {
            line.push_str(&format!(" repair {}", repair.join(" ")));
        }
        parts.push(line);
    }
    if parts.is_empty() {
        "nothing found, nothing repaired".to_string()
    } else {
        parts.join("; ")
    }
}
