//! What the program prints: a run with nothing wrong, period by period; a fault, where it
//! was put, what the simulator says follows, what the machine did, and whether every name
//! was held after every period; a table of the faults; and how long each run took and how
//! long the machine was stopped in it. `records/briefs/79`, Show. How many bytes were typed
//! and how many the copies held; and as read, only the periods whose stored names were held,
//! the last period heard to the emulator's end said apart (`records/briefs/123`, decided 5).
//! Of the simulator's own run of a fault, what the judge says as far as the run is long
//! enough for each rule: a rule it is too short for is said not judged, never failed
//! (`records/briefs/131`, item 1).
//!
//! Every difference is printed whole, as [`crate::difference`] says it. Which round a
//! period recorded is worked out as `simulator.md`, "How a run is judged", has it: three or
//! more harts hold it at the end of the record phase, and fewer did at its start.

use crate::difference::Difference;
use crate::draw::Drawn;
use crate::heard;
use crate::run::{Ending, Held, Ran};
use sos_clock::SLICES;
use sos_console::{forms, said};
use sos_parts::input::{InputCopy, INPUT_LEN};
use sos_parts::screen::row::Row;
use sos_parts::screen::shown::{STATUS, VALUE};
use sos_sim::judge::{judge_as_far, AsFar};
use sos_sim::note::Note;
use sos_sim::scoped::words as scoped_words;
use sos_sim::words;
use sos_types::Round;

/// How many harts holding a round make it recorded.
const MOST: usize = 3;

/// The round `note`'s period recorded, if any.
pub fn recorded(note: &Note) -> Option<u64> {
    let holding =
        |rounds: &[Round], round: Round| rounds.iter().filter(|one| **one == round).count();
    note.record_end
        .iter()
        .copied()
        .find(|round| {
            holding(&note.record_end, *round) >= MOST && holding(&note.record_start, *round) < MOST
        })
        .map(Round::get)
}

/// Every reading of a run, in words: each period held, and every difference whole.
pub fn readings(ran: &Ran) -> String {
    let mut lines: Vec<String> = Vec::new();
    for read in &ran.read {
        lines.push(match read.held {
            Held::ToTheEnd => format!(
                "  period {} heard to the emulator's end, its memory not read, the machine \
                 sent:",
                read.period
            ),
            Held::Names {
                counter,
                slices_before,
            } => format!(
                "  period {} read at counter {counter} (slice {} of period {}), the machine \
                 sent:",
                read.period,
                slices_before.checked_rem(SLICES).unwrap_or(0),
                slices_before.checked_div(SLICES).unwrap_or(0)
            ),
        });
        if let Some(rounds) = read.rounds {
            lines.push(format!("    {}", rounds_said(rounds)));
        }
        if read.sent.is_empty() {
            lines.push("    nothing".to_string());
        }
        for row in &read.sent {
            lines.push(format!("    {}", said::row(row)));
        }
        if !read.input.is_empty() {
            lines.push(format!(
                "    and its copies held, as typed: {}",
                hex(&read.input)
            ));
        }
    }
    if let Some(put) = &ran.put {
        lines.push(format!(
            "  put {}, at counter {}: at {:#x}, {} to {}",
            put.at,
            put.counter,
            put.address,
            hex(&put.before),
            hex(&put.after)
        ));
        let copies: Vec<String> = put.copies.iter().map(|copy| input_copy(copy)).collect();
        lines.push(format!(
            "  the input copies there, before it was put: {}",
            copies.join("; ")
        ));
    }
    for difference in &ran.differences {
        lines.push(format!("  DIFFERENCE {difference}"));
    }
    lines.push(held(ran));
    for (period, typed) in ran.keys.typings() {
        lines.push(format!(
            "  typed after period {period}: {}",
            heard::shown(typed)
        ));
    }
    let typed = ran.keys.typed().len();
    lines.push(format!(
        "  typed {typed} {} in all, and the copies held {} of them",
        if typed == 1 { "byte" } else { "bytes" },
        ran.keys.held()
    ));
    lines.push(match ran.end {
        Some(Ending::ByTheKey { period }) => format!(
            "  ended by a key typed: period {period}'s send asked the end, the leaving came \
             after its rows, and the emulator ended by itself with success"
        ),
        Some(Ending::ByTheProgram { period }) => format!(
            "  the run did not end by itself: period {period}'s send asked no end, and the \
             program ends the emulator"
        ),
        None => "  the run did not come to its last period".to_string(),
    });
    lines.join("\n")
}

/// Each scope's rounds at a period's end, the program's state, and what the kernel's value
/// says is shown, in words (`records/briefs/135`, decided 9; `records/briefs/138`; `141`).
pub fn rounds_said(rounds: crate::run::Rounds) -> String {
    let said = |rounds: [u64; 4]| {
        let each: Vec<String> = rounds.iter().map(u64::to_string).collect();
        each.join(" ")
    };
    let state = rounds.state.map_or("no round held".to_string(), |state| {
        state.iter().map(|byte| format!("{byte:02x}")).collect()
    });
    format!(
        "rounds: the kernel's scope [{}], the program [{}]; its state: {state}; shown: {}",
        said(rounds.kernel),
        said(rounds.program),
        shown_said(rounds.shown)
    )
}

/// What the kernel's value says is shown, in words: the menu with its mark on the machine's
/// program, by its name, or on `exit`, or that program; or that the value does not say.
fn shown_said(shown: Option<sos_parts::kernel_part::KernelShown>) -> String {
    use sos_parts::menu::{Choice, Shown};
    let name = String::from_utf8_lossy(sos_parts::program::MACHINE_PROGRAM.name);
    match shown {
        Some(Shown::Menu(Choice::Program(_))) => format!("the menu, its mark on {name}"),
        Some(Shown::Menu(Choice::Exit)) => "the menu, its mark on exit".to_string(),
        Some(Shown::Program(_)) => name.into_owned(),
        None => "not said: no round held, or the sides' slots unlabelled, no value or unlike"
            .to_string(),
    }
}

/// What was held of a run, in a line (`records/briefs/123`, decided 5): as read, only the
/// periods whose stored names were held, and apart from them the last period heard to the
/// emulator's end, of which its copies, its rows and its end were held; or how many
/// differences there were.
fn held(ran: &Ran) -> String {
    if !ran.differences.is_empty() {
        return format!(
            "  NOT HELD: {} difference(s); the run ended there",
            ran.differences.len()
        );
    }
    let names: Vec<u64> = ran
        .read
        .iter()
        .filter(|read| matches!(read.held, Held::Names { .. }))
        .map(|read| read.period)
        .collect();
    let to_the_end = ran
        .read
        .iter()
        .find(|read| read.held == Held::ToTheEnd)
        .map(|read| {
            format!(
                "; of period {}, heard to the emulator's end, its copies held to what was \
                 typed, its rows and its end",
                read.period
            )
        })
        .unwrap_or_default();
    match names.last() {
        Some(last) => format!(
            "  every name held after every period read, {} of them, the last {last}{to_the_end}",
            names.len()
        ),
        None if to_the_end.is_empty() => "  no period read".to_string(),
        None => format!("  no period's names read{to_the_end}"),
    }
}

/// The fault drawn, put in and held, in words: the fault, what the simulator says follows,
/// what the machine did, and every reading.
pub fn fault(number: usize, drawn: &Drawn, ran: &Ran) -> String {
    let mut lines = vec![format!(
        "fault {number}, index {}: {}",
        drawn.index,
        scoped_words::fault(&drawn.fault)
    )];
    let last = ran.read.last().map_or(0, |read| read.period);
    if let Some(run) = &ran.trial {
        let periods: Vec<String> = run
            .periods
            .iter()
            .filter(|note| note.period.get() <= last)
            .map(|note| {
                let rounds: Vec<String> = note
                    .record_end
                    .iter()
                    .map(|one| one.get().to_string())
                    .collect();
                match recorded(note) {
                    Some(round) => format!(
                        "{}: records {round} [{}]",
                        note.period.get(),
                        rounds.join(" ")
                    ),
                    None => format!(
                        "{}: records nothing [{}]",
                        note.period.get(),
                        rounds.join(" ")
                    ),
                }
            })
            .collect();
        lines.push(format!(
            "  the simulator: {}; {}; {}",
            periods.join(", "),
            judged(judge_as_far(run, drawn.fault.judging())),
            words::course(run)
        ));
    }
    let printed: Vec<String> = ran.read.iter().map(gist).collect();
    lines.push(format!("  the machine sent: {}", printed.join("; ")));
    lines.push(readings(ran));
    lines.join("\n")
}

/// What the judge says of the simulator's own run of a fault, in words: only what the run
/// is long enough for (`records/briefs/131`, item 1). A rule the run is too short for is said
/// not judged, with how many whole periods the run had after the fault's, the one it ended
/// in, cut at its send, not counted (`records/briefs/144`), and how many the rule needs, and
/// never as a failure.
fn judged(said: AsFar) -> String {
    match said {
        AsFar::Judged(judged) => format!("judged {judged:?}"),
        AsFar::NotJudged { rule, after, needs } => format!(
            "judged as far as the run goes: no other rule failed, and {rule:?} not judged, \
             since the run had {after} whole {} after the fault's and the rule needs {needs}",
            if after == 1 { "period" } else { "periods" }
        ),
    }
}

/// The head of the table of faults.
pub const TABLE_HEAD: &str = "| # | index | fault | put at | the simulator records | the machine \
    sends | every name held | typed, held | ended by |\n| --- | --- | --- | --- | --- | --- | --- \
    | --- | --- |";

/// A row's cells as text, without the spaces at their end.
fn cells(row: &Row) -> String {
    let cells: String = row
        .cells()
        .iter()
        .map(|cell| char::from(cell.get()))
        .collect();
    cells.trim_end().to_string()
}

/// What a period's rows say in a few words: the status's second row, its gate; the counter
/// of each value's first row; and of each value's second row, how many bytes were typed and
/// whether the end was (`records/briefs/121`, decided 1). Where there was no value's row,
/// its list is empty.
fn gist(read: &crate::run::Read) -> String {
    if read.sent.is_empty() {
        return format!("{}: nothing", read.period);
    }
    let gate = read
        .sent
        .iter()
        .find(|row| STATUS.get(1) == Some(&row.place()))
        .map_or(String::from("no gate's row"), cells);
    let words_at = |at: usize| -> Vec<Vec<String>> {
        read.sent
            .iter()
            .filter(|row| VALUE.get(at) == Some(&row.place()))
            .map(|row| cells(row).split(' ').map(str::to_string).collect())
            .collect()
    };
    let number = |digits: &str| {
        let digits = digits.trim_start_matches('0');
        if digits.is_empty() { "0" } else { digits }.to_string()
    };
    let counters: Vec<String> = words_at(0)
        .iter()
        .map(|words| number(words.last().map_or("", String::as_str)))
        .collect();
    let typed: Vec<String> = words_at(1)
        .iter()
        .map(|words| {
            let count = number(words.get(2).map_or("", String::as_str));
            let end = words.last().map_or("", String::as_str);
            format!("{count} end {end}")
        })
        .collect();
    format!(
        "{}: {gate}; value {}; typed {}",
        read.period,
        counters.join(" "),
        typed.join(" ")
    )
}

/// One row of the table of faults.
pub fn row(number: usize, drawn: &Drawn, ran: &Ran) -> String {
    let last = ran.read.last().map_or(0, |read| read.period);
    let records: Vec<String> = ran
        .trial
        .as_ref()
        .map(|run| {
            run.periods
                .iter()
                .filter(|note| note.period.get() <= last)
                .map(|note| recorded(note).map_or("-".to_string(), |round| round.to_string()))
                .collect()
        })
        .unwrap_or_default();
    let prints: Vec<String> = ran.read.iter().map(gist).collect();
    let put = ran
        .put
        .as_ref()
        .map_or("not put".to_string(), |put| put.at.to_string());
    let held = if ran.differences.is_empty() {
        let names = ran
            .read
            .iter()
            .filter(|read| matches!(read.held, Held::Names { .. }))
            .map(|read| read.period)
            .max()
            .unwrap_or(0);
        match ran.read.iter().find(|read| read.held == Held::ToTheEnd) {
            Some(read) => format!(
                "yes, periods 1 to {names}; period {}'s copies, rows and end",
                read.period
            ),
            None => format!("yes, periods 1 to {names}"),
        }
    } else {
        let names: Vec<String> = ran
            .differences
            .iter()
            .map(|difference| match difference {
                Difference::Bytes { at, name, .. }
                | Difference::Change { at, name, .. }
                | Difference::Reference { at, name, .. } => {
                    format!("{} {at}", forms::name(*name))
                }
                Difference::ProgramBytes { at, name, .. }
                | Difference::ProgramChange { at, name, .. }
                | Difference::ProgramReference { at, name, .. } => {
                    format!("the program's {name:?} {at}")
                }
                Difference::Row { due, .. } => format!("rows of period {due}"),
                Difference::AfterBoot { .. } => "bytes after boot's clear code".to_string(),
                Difference::AfterLast { period, .. } => {
                    format!("bytes after period {period}'s leaving")
                }
                Difference::End { period, .. } => format!("the end in period {period}"),
                Difference::Sent { period, .. } => format!("rows sent in period {period}"),
                Difference::Taken { period, .. } => {
                    format!("the copies of period {period} held to what was typed")
                }
                Difference::NotByTheKey { period, .. } => {
                    format!("no end by the key, in period {period}")
                }
                Difference::NeverHeld { period, .. } => {
                    format!("bytes never held, at the end in period {period}")
                }
                Difference::Stopped { at, hart, .. } => format!("{hart:?} stopped {at}"),
            })
            .collect();
        format!("NO: {}", names.join(", "))
    };
    let ended = match ran.end {
        Some(Ending::ByTheKey { period }) => format!("a key typed, in period {period}"),
        Some(Ending::ByTheProgram { period }) => format!("the program, after period {period}"),
        None => "not reached".to_string(),
    };
    format!(
        "| {number} | {} | {} | {put} | {} | {} | {held} | {}, {} | {ended} |",
        drawn.index,
        scoped_words::fault(&drawn.fault),
        records.join(" "),
        prints.join(" / "),
        ran.keys.typed().len(),
        ran.keys.held()
    )
}

/// Bytes as hex.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// An input copy's bytes in words: how many bytes it holds, which, and of which period; or
/// its bytes, where they are no copy.
fn input_copy(bytes: &[u8]) -> String {
    <[u8; INPUT_LEN]>::try_from(bytes)
        .ok()
        .and_then(|bytes| InputCopy::decode(&bytes))
        .map_or_else(
            || format!("{} (no copy)", hex(bytes)),
            |copy| {
                let typed: Vec<u8> = copy.typed().copied().collect();
                format!(
                    "{} typed [{}] of period {}",
                    copy.count().get(),
                    hex(&typed),
                    copy.period().get()
                )
            },
        )
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use sos_types::Tick;

    fn note(start: [u64; 4], end: [u64; 4]) -> Note {
        Note {
            period: Tick::new(2),
            record_start: start.map(Round::new),
            record_end: end.map(Round::new),
            read: Vec::new(),
            looks: Vec::new(),
            not_entered: Vec::new(),
            repair: Vec::new(),
            sends: Vec::new(),
            drains: Vec::new(),
            ran: Vec::new(),
            end: Vec::new(),
        }
    }

    /// `records/briefs/121`, decided 1: a period's gist says the counter of the value's first
    /// row and, of its second, how many bytes were typed and whether the end was, whichever
    /// of the two the scan sent first.
    #[test]
    fn a_period_s_gist_says_the_counter_the_count_typed_and_the_end_in_either_order() {
        let mut machine = sos_sim::Machine::boot().unwrap();
        machine.type_in(b"hey");
        let mut sent = Vec::new();
        for _ in 0..3 {
            let rows: Vec<Row> = machine
                .clean_period()
                .unwrap()
                .iter()
                .flat_map(|outcome| outcome.sent.clone())
                .collect();
            sent.push(rows);
        }
        machine.type_in(&[sos_parts::input::END_KEY]);
        let rows: Vec<Row> = machine
            .clean_period()
            .unwrap()
            .iter()
            .flat_map(|outcome| outcome.sent.clone())
            .collect();
        sent.push(rows);
        let gists: Vec<String> = sent
            .into_iter()
            .zip(1..)
            .map(|(sent, period)| {
                gist(&crate::run::Read {
                    period,
                    sent,
                    input: Vec::new(),
                    held: Held::ToTheEnd,
                    rounds: None,
                })
            })
            .collect();
        let gate = |round: u64| format!("permit for {round:020}, sides agree");
        assert_eq!(gists[0], format!("1: {}; value 0; typed 0 end no", gate(0)));
        assert_eq!(gists[1], format!("2: {}; value 1; typed 3 end no", gate(1)));
        assert_eq!(gists[2], format!("3: {}; value 2; typed 3 end no", gate(2)));
        assert_eq!(gists[3], format!("4: {}; value 3; typed 3 end no", gate(3)));
        let none = crate::run::Read {
            period: 9,
            sent: Vec::new(),
            input: Vec::new(),
            held: Held::ToTheEnd,
            rounds: None,
        };
        assert_eq!(gist(&none), "9: nothing");
    }

    /// `records/briefs/123`, decided 5: the readings count as read only the periods whose
    /// stored names were held, and say apart what was held of the last, heard to the
    /// emulator's end; and they say how many bytes were typed and how many the copies held.
    #[test]
    fn the_readings_count_only_the_periods_whose_names_were_held_and_say_the_last_apart() {
        let mut double = crate::double::Double::new(1, None);
        let ran = crate::run::run(
            &mut double,
            crate::run::Plan::Clean,
            6,
            &sos_clock::THIS_BUILD,
            crate::typing::Typing::END_ALONE,
        )
        .unwrap();
        let said = readings(&ran);
        let lines: Vec<&str> = said.lines().collect();
        assert!(
            lines.contains(
                &"  every name held after every period read, 5 of them, the last 5; of period 6, \
                  heard to the emulator's end, its copies held to what was typed, its rows and \
                  its end"
            ),
            "{said}"
        );
        assert!(
            lines.contains(&"  typed 1 byte in all, and the copies held 1 of them"),
            "{said}"
        );
    }

    /// `records/briefs/131`, item 1: a fault run ended by the end key ends before the eight
    /// periods after the fault's that the judge's third rule needs, and the simulator's own
    /// run of it, typed as the machine was, ends at the same send. The report says that rule
    /// not judged, with how many whole periods the run had after the fault's, three and the
    /// fourth cut at its send, and how many the rule needs, and never that the run failed it.
    #[test]
    fn a_fault_run_too_short_for_the_third_rule_is_said_not_judged_by_it_and_never_failed() {
        use core::num::NonZeroU8;
        use sos_parts::map::Name;
        use sos_sim::change::{ByteChange, Change};
        use sos_sim::one::{Clean, OneFault, What};
        use sos_sim::place::{Between, Place};
        use sos_types::Hart;
        let between = Between::edge(sos_sim::Phase::FirstLook);
        let stop = crate::found::found(Place::Between(between), 2).unwrap();
        let change = Change::Byte(
            ByteChange::new(Name::Round(Hart::H3), 0, NonZeroU8::new(0x02).unwrap()).unwrap(),
        );
        let one = OneFault {
            clean: Clean::One,
            what: What::Stored {
                change,
                at: Place::Between(between),
            },
        };
        let one = sos_sim::scoped::one::ScopedFault::Kernel(one);
        let simulated = crate::simulated::Simulated::fault(&one, stop).unwrap();
        let mut double = crate::double::Double::new(1, None);
        let ran = crate::run::run(
            &mut double,
            crate::run::Plan::Fault(Box::new(simulated)),
            6,
            &sos_clock::THIS_BUILD,
            crate::typing::Typing::END_ALONE,
        )
        .unwrap();
        assert_eq!(ran.end, Some(Ending::ByTheKey { period: 6 }));
        let drawn = Drawn {
            index: 0,
            fault: one,
            stop,
        };
        let said = fault(1, &drawn, &ran);
        let simulator = said
            .lines()
            .find(|line| line.starts_with("  the simulator: "))
            .unwrap();
        assert!(
            simulator.contains(
                "; judged as far as the run goes: no other rule failed, and ComesBack not \
                 judged, since the run had 3 whole periods after the fault's and the rule \
                 needs 8; "
            ),
            "{simulator}"
        );
        assert!(!simulator.contains("Fail"), "{simulator}");
    }

    /// Of a run where the copies held fewer bytes than were typed, the readings say both
    /// counts, each its own.
    #[test]
    fn the_readings_say_how_many_bytes_were_typed_and_how_many_held_where_they_differ() {
        let mut keys = crate::keys::Keys::default();
        keys.type_after(&mut crate::double::Double::new(1, None), 1, b"abc")
            .unwrap();
        let ran = Ran {
            keys,
            ..Ran::default()
        };
        let said = readings(&ran);
        assert!(
            said.lines()
                .any(|line| line == "  typed 3 bytes in all, and the copies held 0 of them"),
            "{said}"
        );
    }

    #[test]
    fn a_round_is_recorded_when_three_or_more_harts_come_to_hold_it_in_the_record_phase() {
        assert_eq!(recorded(&note([1, 1, 1, 1], [2, 2, 2, 2])), Some(2));
        assert_eq!(recorded(&note([1, 1, 1, 1], [2, 2, 2, 1])), Some(2));
        assert_eq!(recorded(&note([1, 1, 1, 1], [2, 2, 1, 1])), None);
        assert_eq!(recorded(&note([1, 1, 1, 1], [1, 1, 1, 1])), None);
        assert_eq!(recorded(&note([2, 2, 2, 1], [2, 2, 2, 2])), None);
    }
}
