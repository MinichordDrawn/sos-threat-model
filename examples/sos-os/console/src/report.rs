//! What a run of entries did, in words: one entry whole, one line for each entry, a period
//! in brief, and a period in one line, for `next`, `phase`, `period` and `run`.
//! `protocol.md`, "One period", steps 1 to 7, read from the outcomes the machine gives
//! back; and `simulator.md`, "How a run is judged", for when a round is recorded.

use crate::console::{Halt, Ran, Run, Stretch};
use crate::text::Text;
use crate::{forms, said};
use sos_parts::map::{Name, Writer};
use sos_rules::numbers::held_by_most;
use sos_sim::{
    schedule, Did, Done, Drained, Ended, Fault, Looked, LookedAsTold, Outcome, Phase, Recorded,
    Repaired, Sending, Voted, Write,
};
use sos_types::{Hart, Round, Verdict};

/// One entry whole, for `next`: the entry and its hart, how it ended, what the rule said,
/// and each write with who wrote, where, and the bytes before and after.
pub fn entry(ran: &Ran) -> Text {
    let mut text = Text::new();
    let head = format!(
        "period {}, {} on {}",
        ran.period.get(),
        forms::entry(ran.entry),
        forms::hart(ran.entry.hart())
    );
    match &ran.run {
        Run::NotRun => text.line(format!("{head}: {}", not_run(ran))),
        Run::Ran(outcome) => {
            text.line(format!("{head}: {}", ended(outcome)));
            text.line(format!("  {}", rule(outcome)));
            if outcome.writes.is_empty() {
                text.line("  wrote nothing");
            }
            for one in &outcome.writes {
                text.line(format!("  {}", write(one)));
            }
        }
    }
    for after in &ran.program {
        text.line(crate::program::outcome(after));
    }
    text
}

/// One line for each entry, for `phase`, under a line naming the period and the phase.
pub fn phase(stretch: &Stretch) -> Text {
    let mut text = Text::new();
    if let Some(first) = stretch.ran.first() {
        let phase = forms::phase(first.entry.phase());
        text.line(format!("period {}, {phase}:", first.period.get()));
    }
    for ran in &stretch.ran {
        let what = match &ran.run {
            Run::NotRun => not_run(ran),
            Run::Ran(outcome) => match outcome.did {
                // A repair slice's brief already counts its writes.
                Did::Repair(_) | Did::Send(_) | Did::Drain(_) => brief(outcome),
                Did::Look(_)
                | Did::LookAsTold(_)
                | Did::Doing(_)
                | Did::Vote(_)
                | Did::Record(_) => {
                    format!("{}; {}", brief(outcome), writes(outcome.writes.len()))
                }
            },
        };
        let entry = forms::entry(ran.entry);
        text.line(format!(
            "  {entry} on {}: {what}",
            forms::hart(ran.entry.hart())
        ));
    }
    halted(&mut text, stretch.halt);
    text
}

/// A period in brief, for `period`: whether a round was recorded and by which harts, then
/// a row for each phase: what each look found, what each doing did, each vote, each
/// record, and what each repair slice wrote, where and what it holds now. Rows that say
/// the same are one row, so a clean period is a few lines.
pub fn period(stretch: &Stretch) -> Text {
    let mut text = Text::new();
    text.line(header(stretch));
    let mut rows: Vec<(Phase, String, String)> = Vec::new();
    for ran in &stretch.ran {
        let phase = ran.entry.phase();
        let who = who(ran);
        match &ran.run {
            Run::NotRun => rows.push((phase, who, not_run(ran))),
            Run::Ran(outcome) if phase == Phase::Repair => {
                for one in &outcome.writes {
                    rows.push((phase, who.clone(), repaired(ran.entry.hart(), one)));
                }
                if outcome.writes.is_empty() || outcome.ended != Ended::Whole {
                    rows.push((phase, who, brief(outcome)));
                }
            }
            Run::Ran(outcome) => rows.push((phase, who, brief(outcome))),
        }
    }
    for phase in Phase::ALL {
        let mut first = true;
        for (whos, what) in grouped(rows.iter().filter(|row| row.0 == phase)) {
            let section = if first {
                forms::phase(phase)
            } else {
                String::new()
            };
            text.line(format!("  {section:<12} {whos}: {what}"));
            first = false;
        }
    }
    for line in crate::program::period(&stretch.ran) {
        text.line(line);
    }
    halted(&mut text, stretch.halt);
    text
}

/// A period in one line, for `run`: whether a round was recorded, who found anything, the
/// observers and steps not entered, the harts whose entries were not run, and how much
/// repair wrote.
pub fn period_line(stretch: &Stretch) -> String {
    let mut parts = vec![header(stretch)];
    let mut found: Vec<String> = Vec::new();
    let mut not_entered: Vec<String> = Vec::new();
    let mut not_run: Vec<String> = Vec::new();
    let mut early: Vec<String> = Vec::new();
    let mut repaired = 0_usize;
    for ran in &stretch.ran {
        match &ran.run {
            Run::NotRun => push_once(&mut not_run, forms::hart(ran.entry.hart())),
            Run::Ran(outcome) => {
                if let Did::Look(Looked {
                    verdict: Some(Verdict::Found(_)),
                }) = outcome.did
                {
                    push_once(&mut found, who(ran));
                }
                if outcome.not_entered.is_some() {
                    push_once(&mut not_entered, who(ran));
                }
                if outcome.ended != Ended::Whole {
                    early.push(forms::entry(ran.entry));
                }
                if ran.entry.phase() == Phase::Repair {
                    repaired = repaired.saturating_add(outcome.writes.len());
                }
            }
        }
    }
    parts.push(if found.is_empty() {
        "nothing found".to_string()
    } else {
        format!("found by {}", found.join(" "))
    });
    if !not_entered.is_empty() {
        parts.push(format!("not entered: {}", not_entered.join(" ")));
    }
    if !not_run.is_empty() {
        parts.push(format!("not run: {}", not_run.join(" ")));
    }
    if !early.is_empty() {
        parts.push(format!("ended early: {}", early.join(", ")));
    }
    parts.push(if repaired == 0 {
        "repair wrote nothing".to_string()
    } else {
        format!("repair made {}", writes(repaired))
    });
    parts.extend(crate::program::period_word(&stretch.ran));
    let mut line = parts.join("; ");
    if let Some(halt) = stretch.halt {
        line = format!("{line}; then {}", stopped(halt));
    }
    line
}

/// Why a run of entries stopped short.
pub fn halt(halt: Halt) -> Text {
    let mut text = Text::new();
    text.line(format!("Nothing more was run: {}.", stopped(halt)));
    text
}

/// Adds why the run stopped short, if it did.
fn halted(text: &mut Text, halt: Option<Halt>) {
    if let Some(halt) = halt {
        text.line(format!("Nothing more was run: {}.", stopped(halt)));
    }
}

/// Why a run of entries stopped short, in words.
fn stopped(halt: Halt) -> String {
    match halt {
        Halt::Machine(one) => fault(one),
        Halt::NoEntry(at) => format!("the place in the period, {at}, is past the schedule"),
    }
}

/// The first line of a period in brief: the period, where the run began if not at its
/// start, and whether a round was recorded.
fn header(stretch: &Stretch) -> String {
    let Some(first) = stretch.ran.first() else {
        return "nothing was run".to_string();
    };
    let mut head = format!("period {}", first.period.get());
    if schedule().first() != Some(&first.entry) {
        head = format!("{head}, from {}", forms::entry(first.entry));
    }
    match record(stretch) {
        Record::NotInRun => head,
        Record::Unread => format!("{head}: the round numbers could not be read"),
        Record::NotRecorded => format!("{head}: no round recorded"),
        Record::Recorded(round, by) => {
            let by: Vec<String> = by.into_iter().map(forms::hart).collect();
            format!("{head}: round {} recorded by {}", round.get(), by.join(" "))
        }
    }
}

/// Whether a round was recorded in a run of entries.
enum Record {
    /// The period's last record entry was not in the run.
    NotInRun,
    /// The round numbers could not be read.
    Unread,
    /// No round was recorded.
    NotRecorded,
    /// This round was recorded, and these harts' records set it this period.
    Recorded(Round, Vec<Hart>),
}

/// Whether a round was recorded in the period, by `simulator.md`'s own words, "How a run
/// is judged": at the end of the record phase three or more harts hold it, and at its
/// start fewer than three did. The numbers at the start and the end are those the console
/// kept for the period's record phase, whichever command ran its entries, and which number
/// three or more harts hold is the rules' `held_by_most`, the one repair takes. The harts
/// named are every hart whose record, as the machine gave it back, set that round this
/// period. The judgement is made only by a run that holds the period's last record entry.
fn record(stretch: &Stretch) -> Record {
    let Some(kept) = stretch.ran.iter().find_map(|ran| ran.record) else {
        return Record::NotInRun;
    };
    let (Some(before), Some(after)) = (kept.before, kept.after) else {
        return Record::Unread;
    };
    match held_by_most(&after) {
        Some(round) if held_by_most(&before) != Some(round) => {
            let by = Hart::ALL
                .into_iter()
                .filter(|hart| *hart.pick(&kept.set) == Some(round))
                .collect();
            Record::Recorded(round, by)
        }
        Some(_) | None => Record::NotRecorded,
    }
}

/// Rows of one section, those that say the same joined, in the order each was first
/// said: the whos of each, and what they said.
fn grouped<'a>(rows: impl Iterator<Item = &'a (Phase, String, String)>) -> Vec<(String, String)> {
    let mut groups: Vec<(Vec<&'a str>, &'a str)> = Vec::new();
    for (_, who, what) in rows {
        match groups.iter_mut().find(|group| group.1 == what) {
            Some(group) => group.0.push(who),
            None => groups.push((vec![who], what)),
        }
    }
    groups
        .into_iter()
        .map(|(whos, what)| (whos.join(" "), what.to_string()))
        .collect()
}

/// Adds `word` to `words` unless it is there.
fn push_once(words: &mut Vec<String>, word: String) {
    if !words.contains(&word) {
        words.push(word);
    }
}

/// Whose an entry is, in a period in brief: an observer for a look, the doing's part and
/// side for a doing, the hart for the rest.
fn who(ran: &Ran) -> String {
    let entry = forms::entry(ran.entry);
    entry
        .rsplit_once(' ')
        .map_or(entry.clone(), |(_, whose)| whose.to_string())
}

/// That an entry was not run.
fn not_run(ran: &Ran) -> String {
    format!("not run, {} is stopped", forms::hart(ran.entry.hart()))
}

/// How an entry ended.
fn ended(outcome: &Outcome) -> String {
    match outcome.ended {
        Ended::Whole => "ran whole".to_string(),
        Ended::AtLimit => format!("ended at its limit, after {}", writes(outcome.writes.len())),
        Ended::Fault(one) => format!("stopped at a fault of the machine: {}", fault(one)),
    }
}

/// Why a user piece was not entered: the kernel's comparison just before it, `protocol.md`,
/// "One period", as the machine gave it back.
const NOT_ENTERED: &str =
    "not entered: its code or page table is not what two of the references hold";

/// What the rule said, or what the entry was told, for `next`.
fn rule(outcome: &Outcome) -> String {
    match outcome.did {
        Did::Look(_) if outcome.not_entered.is_some() => NOT_ENTERED.to_string(),
        Did::Look(Looked { verdict }) => verdict.map_or_else(not_reached, |verdict| {
            format!("the rule said: {}", said::verdict(verdict))
        }),
        Did::LookAsTold(LookedAsTold { answers }) => {
            let told: Vec<String> = Hart::ALL
                .into_iter()
                .zip(answers)
                .map(|(copy, answer)| {
                    let what = answer.map_or("nothing".to_string(), said::verdict);
                    format!("{} {what}", forms::hart(copy))
                })
                .collect();
            format!("it was told to answer: {}", told.join(", "))
        }
        Did::Doing(done) => format!("the gate and the step: {}", doing(outcome, done)),
        Did::Vote(Voted { vote, .. }) => vote.map_or_else(not_reached, |vote| {
            format!("the rule said: {}", said::say(vote.say()))
        }),
        Did::Record(Recorded { votes, set }) => match (votes, set) {
            (None, _) => not_reached(),
            (Some(_), Some(round)) => format!("the rule said: set round {}", round.get()),
            (Some(_), None) => "the rule said: set nothing".to_string(),
        },
        Did::Repair(_) if outcome.not_entered.is_some() => format!("step 4 {NOT_ENTERED}"),
        Did::Repair(repaired) => observer(repaired),
        Did::Send(Sending { read: false, .. }) => not_reached(),
        Did::Send(Sending { read: true, .. }) => sent(outcome),
        Did::Drain(_) => brief(outcome),
    }
}

/// What a send handed out, row by row as it was kept, each by its place, and the leaving
/// where it handed that out; or that it sent nothing.
fn sent(outcome: &Outcome) -> String {
    if outcome.sent.is_empty() && outcome.leaving.is_empty() {
        return "it sent nothing".to_string();
    }
    let mut said: Vec<String> = outcome.sent.iter().map(said::row).collect();
    for before in outcome.leaving.iter().rev() {
        said.insert((*before).min(said.len()), "the leaving".to_string());
    }
    format!("it sent: {}", said.join(" / "))
}

/// That an entry stopped before its rule.
fn not_reached() -> String {
    "the rule was not reached".to_string()
}

/// What an entry did, in a few words, for a period in brief and for `phase`.
fn brief(outcome: &Outcome) -> String {
    let what = match outcome.did {
        Did::Look(_) if outcome.not_entered.is_some() => NOT_ENTERED.to_string(),
        Did::Look(Looked { verdict }) => verdict.map_or("no verdict".to_string(), said::verdict),
        Did::LookAsTold(_) => "answered as told".to_string(),
        Did::Doing(done) => doing(outcome, done),
        Did::Vote(Voted { vote, .. }) => {
            vote.map_or("no vote".to_string(), |vote| said::say(vote.say()))
        }
        Did::Record(Recorded { votes: None, .. }) => "did not read the votes".to_string(),
        Did::Record(Recorded { set, .. }) => set.map_or("set nothing".to_string(), |round| {
            format!("set round {}", round.get())
        }),
        Did::Send(_) if outcome.sent.is_empty() => "sent nothing".to_string(),
        Did::Send(_) => format!("sent {} rows", outcome.sent.len()),
        Did::Drain(Drained {
            made: Some(true), ..
        }) => "drained nothing: made already".to_string(),
        Did::Drain(Drained { answered, .. }) => answered
            .map_or("asked nothing".to_string(), |count| {
                format!("drained {count}, wrote {} copies", outcome.writes.len())
            }),
        Did::Repair(repaired) => {
            let wrote = if outcome.writes.is_empty() {
                "wrote nothing".to_string()
            } else {
                writes(outcome.writes.len())
            };
            match (repaired.entered, outcome.not_entered) {
                (_, Some(_)) => format!("{wrote}; step 4 {NOT_ENTERED}"),
                (Some(true), None) => wrote,
                (Some(false) | None, None) => format!("{wrote}; {}", observer(repaired)),
            }
        }
    };
    match outcome.ended {
        Ended::Whole => what,
        Ended::AtLimit | Ended::Fault(_) => format!("{what}; {}", ended(outcome)),
    }
}

/// How far a doing went. That it copied its result is said only when it ended whole and
/// its writes hold both the slot's bytes and its label. Otherwise it is said from the
/// writes it made: the stage filled, the step's result written, the bytes copied and not
/// the label. Where it made none, what the machine gave back says what stopped it first:
/// no permit, or the rule before a step saying not to enter it. A step the kernel's
/// comparison did not let in is said as that, after its fill. A stop at a fault of the
/// machine is said after this, by how the entry ended.
fn doing(outcome: &Outcome, done: Done) -> String {
    if outcome.not_entered.is_some() {
        return format!("stage filled; step {NOT_ENTERED}");
    }
    let stages = outcome
        .writes
        .iter()
        .filter(|one| matches!(one.name, Name::Stage(_)))
        .count();
    let bytes = outcome
        .writes
        .iter()
        .any(|one| matches!(one.name, Name::Bytes { .. }));
    let label = outcome
        .writes
        .iter()
        .any(|one| matches!(one.name, Name::Label { .. }));
    let whole = outcome.ended == Ended::Whole;
    match (bytes, label, stages) {
        (true, true, _) if whole => "copied its result",
        (true, true, _) => "bytes and label copied",
        (true, false, _) => "bytes copied and not the label",
        (false, _, 0) => match done {
            Done {
                permit_at_step: None,
                ..
            } => "did not reach its gate",
            Done {
                permit_at_step: Some(false),
                ..
            } => "no permit",
            Done { labelled: None, .. } => "did not reach the label check",
            Done {
                labelled: Some(false),
                ..
            } => "step not entered: a slot not labelled for the round, or no next round",
            Done {
                labelled: Some(true),
                ..
            } => "wrote nothing",
        },
        (false, _, 1) if whole && !done.said_done => "stage filled; step not done",
        (false, _, 1) => "stage filled",
        (false, _, _) if whole && done.permit_at_copy == Some(false) => {
            "step's result written; no permit at the copy"
        }
        (false, _, _) => "step's result written",
    }
    .to_string()
}

/// Whether a repair slice entered its hart's observer.
fn observer(repaired: Repaired) -> String {
    match repaired.entered {
        Some(true) => "its observer was entered",
        Some(false) => "its observer was not entered",
        None => "step 4 was not reached",
    }
    .to_string()
}

/// One write: who wrote, where, and what the bytes said before and after.
pub fn write(write: &Write) -> String {
    format!(
        "{} wrote {}: {} -> {}",
        forms::writer(write.by),
        forms::name(write.name),
        said::bytes(write.name, &write.before),
        said::bytes(write.name, &write.after)
    )
}

/// One write of a repair slice, in brief: where, and what it holds now. The writer is
/// named where it is not the slice's own hart's kernel, as for a member's copy.
fn repaired(hart: Hart, write: &Write) -> String {
    let by = if write.by == Writer::Kernel(hart) {
        String::new()
    } else {
        format!("{} ", forms::writer(write.by))
    };
    format!(
        "{by}wrote {}, now {}",
        forms::name(write.name),
        said::bytes(write.name, &write.after)
    )
}

/// A count of writes, in words.
fn writes(count: usize) -> String {
    match count {
        0 => "wrote nothing".to_string(),
        1 => "1 write".to_string(),
        _ => format!("{count} writes"),
    }
}

/// A fault of the machine, in words.
pub fn fault(fault: Fault) -> String {
    match fault {
        Fault::Unmapped(name) => format!("{} is not inside memory", forms::name(name)),
        Fault::WrongLength { name, length } => {
            format!("{length} bytes are not the length of {}", forms::name(name))
        }
        Fault::Refused { by, name } => format!(
            "{} is not the one writer of {}",
            forms::writer(by),
            forms::name(name)
        ),
        Fault::NoView(part) => format!("part {}'s slots make no view", part.index()),
        Fault::NoFixed => "an observer has no code or no page table".to_string(),
        Fault::Count => "a run of things read by name did not come to its count".to_string(),
        Fault::AnsweredMore { answered } => {
            format!("the way in answered {answered}, more than was asked")
        }
        Fault::ClockAtEnd => "the clock is at its largest count".to_string(),
        Fault::Boot => "the clock is in period 0, boot: no piece is begun".to_string(),
        Fault::NotLanded(piece) => format!(
            "a change that was to land inside {} did not: it was not entered",
            sos_sim::words::piece(piece)
        ),
        Fault::ProgramNotLanded(piece) => format!(
            "a change that was to land inside the program's {piece:?} did not: it was not entered"
        ),
        Fault::Program(fault) => format!("in the program's things: {fault:?}"),
        Fault::NoProgram => "the system has no program".to_string(),
        Fault::OutOfScope => {
            "a program's piece asked for what is the kernel's scope's alone".to_string()
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
pub(crate) mod tests {
    use crate::command::Command;
    use crate::console::Console;
    use sos_sim::Limit;
    use sos_types::{First, Hart, Round, Seat, Tick, Verdict};

    /// The text's lines with every line broken for its width joined again to the one
    /// before it.
    pub(crate) fn joined(text: &str) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        for line in text.lines() {
            let goes_on = line.starts_with(crate::text::INDENT)
                && !line[crate::text::INDENT.len()..].starts_with(' ');
            match lines.last_mut() {
                Some(last) if goes_on => {
                    last.push(' ');
                    last.push_str(line.trim_start());
                }
                _ => lines.push(line.to_string()),
            }
        }
        lines
    }

    /// What a period in brief says in `section` of `who`: the words after the colon of
    /// the row of that section whose list of whos holds `who`.
    pub(crate) fn said(text: &str, section: &str, who: &str) -> Option<String> {
        let mut current = String::new();
        for line in joined(text) {
            let Some(head) = line.get(2..15) else {
                continue;
            };
            if !head.trim().is_empty() {
                current = head.trim().to_string();
            }
            let Some((whos, what)) = line[15..].split_once(": ") else {
                continue;
            };
            if current == section && whos.split(' ').any(|one| one == who) {
                return Some(what.to_string());
            }
        }
        None
    }

    #[test]
    fn next_2_on_a_first_look_writes_two_answers_and_says_it_was_ended_at_its_limit() {
        let mut console = Console::boot().unwrap();
        // The drain, first in the period.
        console.apply(Command::Next(Limit::Whole));
        let text = console.apply(Command::Next(Limit::Writes(2)));
        let clear = First::new(Tick::new(1), Verdict::Clear { round: Round::ZERO });
        let answer = |copy| {
            let name = sos_parts::map::Name::First {
                by: Seat::Coordinator,
                copy,
            };
            console.machine().read(name).unwrap().to_vec()
        };
        assert_eq!(answer(Hart::H0), clear.encode());
        assert_eq!(answer(Hart::H1), clear.encode());
        assert_eq!(answer(Hart::H2), vec![0; 18]);
        assert_eq!(answer(Hart::H3), vec![0; 18]);
        let lines = joined(&text);
        assert_eq!(
            lines[0],
            "period 1, first look c on h0: ended at its limit, after 2 writes"
        );
        assert_eq!(lines[1], "  the rule said: clear for round 0");
        let wrote = "00 x18 (does not decode) -> period 1, clear for round 0";
        assert_eq!(lines[2], format!("  c wrote first.c.h0: {wrote}"));
        assert_eq!(lines[3], format!("  c wrote first.c.h1: {wrote}"));
        assert_eq!(lines.len(), 4);
    }

    #[test]
    fn the_send_says_every_row_it_sent_by_its_place_on_the_screen() {
        let mut console = Console::boot().unwrap();
        console.apply(Command::Period);
        let send = sos_sim::schedule()
            .iter()
            .position(|entry| *entry == sos_sim::Entry::Send)
            .unwrap();
        for _ in 0..send {
            console.apply(Command::Next(Limit::Whole));
        }
        let text = console.apply(Command::Next(Limit::Whole));
        let lines = joined(&text);
        assert!(lines[0].starts_with("period 2, "), "{text}");
        // The status says the menu has the lower screen, and below the kernel's rows come
        // the menu's, the title's, the blank one and the choices', and the scan's group of
        // period 2, the lower screen's seventh to ninth rows, spaces (`records/briefs/141`,
        // decided 5; `records/briefs/150`, decided 6).
        let rows = [
            "row 01: status of period 00000000000000000002 lower: menu",
            "row 02: permit for 00000000000000000001, sides agree",
            "row 03: before: all yes for 00000000000000000000",
            "row 04:",
            "row 05: value: counter 00000000000000000001",
            "row 06: value: typed 00000000000000000000 last ................................ end no",
            "row 07: SOS OS",
            "row 08: ",
            "row 09: > bonk <",
            "row 10: > exit",
            "row 13: ",
            "row 14: ",
            "row 15: ",
        ];
        assert_eq!(lines[1], format!("  it sent: {}", rows.join(" / ")));
    }

    /// `records/briefs/115`, decided 3: a send that asks the end is said with the leaving,
    /// last, after its rows.
    #[test]
    fn a_send_that_asks_the_end_is_said_with_the_leaving_after_its_rows() {
        let mut machine = sos_sim::Machine::boot().unwrap();
        machine.type_in(&[sos_parts::input::END_KEY]);
        machine.clean_period().unwrap();
        let last = machine.clean_period().unwrap().pop().unwrap();
        assert!(last.asks_the_end());
        let said = super::sent(&last);
        assert!(said.contains("row 05: value: counter 00000000000000000001 / "));
        // The lower screen's rows, the menu's and period 2's group, between the value's
        // and the leaving (`records/briefs/141`, decided 5).
        assert!(said.contains(&format!(
            "row 06: value: typed 00000000000000000001 last {} end yes / row 07: SOS OS",
            ".".repeat(32)
        )));
        assert!(said.ends_with("row 15:  / the leaving"), "{said}");
        assert_eq!(said.matches("the leaving").count(), 1);
    }

    #[test]
    fn an_entry_that_wrote_nothing_says_so_in_a_word() {
        let mut console = Console::boot().unwrap();
        console.apply(Command::Period);
        for _ in 0..sos_sim::schedule().len() - 4 {
            console.apply(Command::Next(Limit::Whole));
        }
        let text = console.apply(Command::Next(Limit::Whole));
        assert_eq!(
            joined(&text),
            [
                "period 2, repair h0 on h0: ran whole",
                "  its observer was entered",
                "  wrote nothing",
            ]
        );
    }

    #[test]
    fn a_clean_period_in_brief_is_a_few_lines_and_says_the_round_was_recorded() {
        let mut console = Console::boot().unwrap();
        let text = console.apply(Command::Period);
        let lines = joined(&text);
        assert_eq!(lines[0], "period 1: round 1 recorded by h0 h1 h2 h3");
        // One line for each phase, the send's beside the doings in the work, and the
        // drain's before the looks in the first look's.
        assert_eq!(lines.len(), 9, "{text}");
        // The kernel's six, the menu's four and the two of period 1's group of the scan,
        // the lower rows 3 to 5, that are not the menu's last.
        assert_eq!(said(&text, "work", "h0").unwrap(), "sent 12 rows");
        assert_eq!(
            said(&text, "first look", "h0").unwrap(),
            "drained 0, wrote 3 copies"
        );
        let all = "c m0 m1 m2";
        assert_eq!(said(&text, "first look", "c").unwrap(), "clear for round 0");
        assert!(lines[2].ends_with(&format!("{all}: clear for round 0")));
        assert_eq!(
            said(&text, "work", "counter.A").unwrap(),
            "copied its result"
        );
        assert_eq!(
            said(&text, "second look", "m2").unwrap(),
            "clear for round 0"
        );
        assert_eq!(said(&text, "vote", "h3").unwrap(), "yes for round 0");
        assert_eq!(said(&text, "record", "h1").unwrap(), "set round 1");
        assert_eq!(said(&text, "repair", "h2").unwrap(), "wrote nothing");
    }

    #[test]
    fn a_stopped_hart_s_periods_record_no_round_in_a_run_of_several() {
        let mut console = Console::boot().unwrap();
        console.apply(Command::Period);
        console.apply(Command::Stop(Hart::H2));
        let text = console.apply(Command::Run(crate::command::Periods::new(4).unwrap()));
        let lines = joined(&text);
        assert_eq!(lines.len(), 4, "{text}");
        for (line, period) in lines.iter().zip(2..) {
            assert!(
                line.starts_with(&format!("period {period}: no round recorded;")),
                "{line}"
            );
            assert!(line.contains("not run: h2"), "{line}");
        }
        for hart in Hart::ALL {
            let name = sos_parts::map::Name::Round(hart);
            assert_eq!(
                console.machine().read(name).unwrap(),
                Round::new(1).encode()
            );
        }
        let text = console.apply(Command::Period);
        assert_eq!(
            said(&text, "first look", "m1").unwrap(),
            "not run, h2 is stopped"
        );
        assert_eq!(said(&text, "record", "h0").unwrap(), "set nothing");
    }

    #[test]
    fn phase_shows_one_line_for_each_entry_and_counts_each_one_s_writes_once() {
        let mut console = Console::boot().unwrap();
        let text = console.apply(Command::Phase);
        assert_eq!(
            joined(&text),
            [
                "period 1, first look:",
                "  drain h0 on h0: drained 0, wrote 3 copies",
                "  first look c on h0: clear for round 0; 4 writes",
                "  first look m0 on h1: clear for round 0; 4 writes",
                "  first look m1 on h2: clear for round 0; 4 writes",
                "  first look m2 on h3: clear for round 0; 4 writes",
            ]
        );
        for _ in 0..4 {
            console.apply(Command::Phase);
        }
        let text = console.apply(Command::Phase);
        assert_eq!(
            joined(&text),
            [
                "period 1, repair:",
                "  repair h0 on h0: wrote nothing",
                "  repair h1 on h1: wrote nothing",
                "  repair h2 on h2: wrote nothing",
                "  repair h3 on h3: wrote nothing",
            ]
        );
    }

    /// What a header judged: the words after the period and where the run began.
    fn judged(header: &str) -> String {
        header.split_once(": ").unwrap().1.to_string()
    }

    /// A console run whole through `periods` periods, then on through the phases before
    /// the record phase and `records` record entries, one `next` each.
    fn inside_the_record_phase(periods: usize, records: usize) -> Console {
        let mut console = Console::boot().unwrap();
        for _ in 0..periods {
            console.apply(Command::Period);
        }
        for _ in 0..4 {
            console.apply(Command::Phase);
        }
        for _ in 0..records {
            console.apply(Command::Next(Limit::Whole));
        }
        console
    }

    #[test]
    fn a_period_finished_from_inside_its_record_phase_says_what_the_period_run_whole_says() {
        for periods in 0..2 {
            let mut whole = inside_the_record_phase(periods, 0);
            let mut whole_run = whole.clone();
            let want = judged(&joined(&whole.apply(Command::Period))[0]);
            let round = periods + 1;
            assert_eq!(want, format!("round {round} recorded by h0 h1 h2 h3"));
            let one = Command::Run(crate::command::Periods::new(1).unwrap());
            let line = whole_run.apply(one.clone());
            let want_run = judged(line.split_once(';').unwrap().0);
            assert_eq!(want_run, want);
            for records in 1..4 {
                let mut console = inside_the_record_phase(periods, records);
                let mut by_run = console.clone();
                let text = console.apply(Command::Period);
                let got = judged(&joined(&text)[0]);
                assert_eq!(got, want, "{periods} {records}: {text}");
                let line = by_run.apply(one.clone());
                let got = judged(line.split_once(';').unwrap().0);
                assert_eq!(got, want, "{periods} {records}: {line}");
            }
        }
    }

    /// The bytes at the name whose form is `form`.
    fn held(console: &Console, form: &str) -> Vec<u8> {
        let name = crate::forms::read_name(form).unwrap();
        console.machine().read(name).unwrap().to_vec()
    }

    #[test]
    fn a_doing_ended_after_each_count_of_its_writes_says_how_far_it_went() {
        let empty = sos_types::Label::Empty.encode().to_vec();
        let made = sos_types::Label::For {
            round: Round::new(1),
            made: Tick::new(1),
        }
        .encode()
        .to_vec();
        let pattern = vec![sos_types::PATTERN; sos_parts::kernel_part::KERNEL_PART_LEN];
        let one = sos_types::Part::encode(&sos_parts::kernel_part::KernelPart::untyped(
            sos_parts::counter::Counter::new(1),
        ))
        .to_vec();
        let zero = vec![0; sos_parts::kernel_part::KERNEL_PART_LEN];
        let want = [
            ("wrote nothing", &zero, &zero, &empty),
            ("stage filled", &pattern, &zero, &empty),
            ("stage filled", &pattern, &zero, &empty),
            ("step's result written", &one, &zero, &empty),
            ("bytes copied and not the label", &one, &one, &empty),
            ("copied its result", &one, &one, &made),
        ];
        for (count, (words, stage, bytes, label)) in want.into_iter().enumerate() {
            let mut console = Console::boot().unwrap();
            console.apply(Command::Phase);
            let text = console.apply(Command::Next(Limit::Writes(count)));
            let lines = joined(&text);
            assert_eq!(
                lines[1],
                format!("  the gate and the step: {words}"),
                "{count}"
            );
            assert_eq!(lines.len(), 2 + count.max(1), "{text}");
            assert_eq!(&held(&console, "stage.counter.A"), stage, "{count}");
            assert_eq!(&held(&console, "counter.A.1.bytes"), bytes, "{count}");
            assert_eq!(&held(&console, "counter.A.1.label"), label, "{count}");
        }
    }

    /// What the console says of a user piece not entered.
    const NOT_ENTERED: &str =
        "not entered: its code or page table is not what two of the references hold";

    #[test]
    fn a_look_not_entered_says_so_and_why_and_that_it_wrote_nothing() {
        let mut console = Console::boot().unwrap();
        console.apply(Command::Period);
        console.enter("poke fixed.0 0 5a");
        // The drain, first in the period.
        console.apply(Command::Next(Limit::Whole));
        let text = console.apply(Command::Next(Limit::Whole));
        assert_eq!(
            joined(&text),
            [
                "period 2, first look c on h0: ran whole",
                &format!("  {NOT_ENTERED}"),
                "  wrote nothing",
            ]
        );
        let text = console.apply(Command::Period);
        assert_eq!(said(&text, "second look", "c").unwrap(), NOT_ENTERED);
    }

    #[test]
    fn a_step_not_entered_says_its_stage_was_filled_and_its_step_not_entered() {
        let mut console = Console::boot().unwrap();
        console.apply(Command::Period);
        console.apply(Command::Phase);
        console.enter("poke fixed.8 0 5a");
        let text = console.apply(Command::Next(Limit::Whole));
        let lines = joined(&text);
        assert_eq!(
            lines[1],
            format!("  the gate and the step: stage filled; step {NOT_ENTERED}"),
            "{text}"
        );
        assert_eq!(lines.len(), 4, "{text}");
    }

    #[test]
    fn a_period_in_one_line_names_the_observers_and_steps_not_entered() {
        // The coordinator's code before the first look, and side A's step's after it: each
        // alone, since a look that finds anything or is not entered leaves no permit, and
        // so no step to enter.
        for (fixed, who, looks) in [("fixed.0", "c", 0), ("fixed.8", "counter.A", 1)] {
            let mut console = Console::boot().unwrap();
            console.apply(Command::Period);
            for _ in 0..looks {
                console.apply(Command::Phase);
            }
            console.enter(&format!("poke {fixed} 0 5a"));
            let line = console.apply(Command::Run(crate::command::Periods::new(1).unwrap()));
            assert!(line.contains(&format!("; not entered: {who};")), "{line}");
        }
    }

    #[test]
    fn a_doing_with_no_permit_or_stopped_at_the_copy_is_not_said_to_have_copied() {
        let mut console = Console::boot().unwrap();
        console.apply(Command::Phase);
        console.enter("poke first.c.h0 0 00");
        let text = console.apply(Command::Period);
        assert_eq!(
            said(&text, "work", "counter.A").unwrap(),
            "no permit",
            "{text}"
        );

        let mut console = Console::boot().unwrap();
        console.apply(Command::Period);
        for hart in 0..4 {
            for byte in 0..8 {
                console.enter(&format!("poke round.h{hart} {byte} ff"));
            }
        }
        for instance in ["A", "B", "m0", "m1", "m2"] {
            for byte in 1..9 {
                console.enter(&format!("poke counter.{instance}.1.label {byte} ff"));
            }
        }
        let text = console.apply(Command::Period);
        let stopped = "step not entered: a slot not labelled for the round, or no next round";
        assert_eq!(said(&text, "work", "counter.A").unwrap(), stopped, "{text}");
        assert_eq!(said(&text, "work", "counter.B").unwrap(), stopped, "{text}");
    }
}
