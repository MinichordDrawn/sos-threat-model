//! A program in the console, in words: what each of its entries did, what a period of it
//! recorded and what its ring answered, and what its memory holds. `programs.md`, "The
//! bare ring"; `records/briefs/130`, item 5. Shown only for a system with a program, which
//! `program` boots; a system alone shows nothing of one.

use crate::console::Ran;
use crate::forms;
use crate::report;
use crate::text::Text;
use sos_parts::program::value::state_of;
use sos_parts::program::{Counter, Name, VALUE_LEN};
use sos_sim::program::{ProgramDid, ProgramEntry, ProgramOutcome};
use sos_sim::{Ended, Machine};
use sos_types::program::{Label, Round, Say, Verdict, Vote};
use sos_types::{Hart, Seat, Third, ANSWER_LEN, HARTS, LABEL_LEN, ROUND_LEN};

/// A program's entry, in words.
pub fn entry(entry: ProgramEntry) -> String {
    match entry {
        ProgramEntry::About(member) => {
            format!(
                "the OS member {} about the program",
                forms::seat(Seat::Member(member))
            )
        }
        ProgramEntry::FirstLook(seat) => {
            format!("the program's first look by {}", forms::seat(seat))
        }
        ProgramEntry::Doing => "the program's doing".to_string(),
        ProgramEntry::SecondLook(seat) => {
            format!("the program's second look by {}", forms::seat(seat))
        }
        ProgramEntry::Vote(_) => "the program's vote".to_string(),
        ProgramEntry::Record(_) => "the program's record".to_string(),
        ProgramEntry::Repair(_) => "the program's repair".to_string(),
    }
}

/// What a verdict about a program says.
pub fn verdict(verdict: Verdict) -> String {
    match verdict {
        Verdict::Clear { round } => format!("clear for round {}", round.get()),
        Verdict::Found(finding) => format!("found {finding:?}"),
    }
}

/// One line for one of a program's entries run after a kernel's: `then`, the entry, its
/// hart, and what it did.
pub fn outcome(outcome: &ProgramOutcome) -> String {
    let mut said: Vec<String> = outcome.did.iter().filter_map(did).collect();
    if outcome.not_entered.is_some() {
        said.push("not entered: its code or page table is not the references'".to_string());
    }
    if let Ended::Fault(fault) = outcome.ended {
        said.push(format!("stopped: {}", report::fault(fault)));
    }
    if said.is_empty() {
        said.push("did nothing".to_string());
    }
    format!(
        "then {} on {}: {}",
        entry(outcome.entry),
        forms::hart(outcome.entry.hart()),
        said.join("; ")
    )
}

/// What one piece of a program's entry did, in words, or `None` where it says nothing.
fn did(did: &ProgramDid) -> Option<String> {
    Some(match *did {
        ProgramDid::Nothing => return None,
        ProgramDid::Look(Some(given)) => verdict(given),
        ProgramDid::Look(None) => "made already this period".to_string(),
        ProgramDid::Filled(filled) if !filled.kernel_permit => {
            "no permit of the kernel's: no step".to_string()
        }
        ProgramDid::Filled(filled) if !filled.shown => "not shown: no step".to_string(),
        ProgramDid::Filled(filled) if !filled.permit => "no permit for the program".to_string(),
        ProgramDid::Filled(filled) if !filled.filled => {
            "the check before the step refused".to_string()
        }
        ProgramDid::Filled(_) => "filled the stage".to_string(),
        ProgramDid::Stepped {
            labelled: false, ..
        } => "the step's slot is not labelled".to_string(),
        ProgramDid::Stepped { wrote, .. } => if wrote {
            "stepped"
        } else {
            "the step wrote nothing"
        }
        .to_string(),
        ProgramDid::Copied(true) => "copied the result into its slot".to_string(),
        ProgramDid::Copied(false) => "copied nothing".to_string(),
        ProgramDid::Voted(said) => vote(said),
        ProgramDid::Recorded(Some(round)) => format!("set round {}", round.get()),
        ProgramDid::Recorded(None) => "set nothing".to_string(),
        ProgramDid::Repaired(repaired) => match (repaired.took, repaired.copied) {
            (None, 0) => "nothing to put right".to_string(),
            (took, copied) => {
                let took = took.map_or(String::new(), |r| format!("took round {}; ", r.get()));
                format!("{took}copied back {copied} of its pieces' code and page tables")
            }
        },
    })
}

/// A vote for a program, in words.
fn vote(vote: Vote) -> String {
    match vote.say() {
        Say::Yes { round } => format!("yes for round {}", round.get()),
        Say::No => "no".to_string(),
    }
}

/// The lines a period in brief, or a run of entries, adds for a program: whether a round of
/// it was recorded, and what its ring and the OS members answered. Nothing for a run with
/// no program's entry.
pub fn period(ran: &[Ran]) -> Vec<String> {
    let outcomes: Vec<&ProgramOutcome> = ran.iter().flat_map(|one| one.program.iter()).collect();
    if outcomes.is_empty() {
        return Vec::new();
    }
    let said = match recorded(&outcomes) {
        Recorded::Round(round) => format!("round {} recorded", round.get()),
        Recorded::Nothing => "nothing recorded".to_string(),
        Recorded::NotReached => "its record not reached".to_string(),
    };
    let mut lines = vec![format!("the program: {said}")];
    let looks: [(&str, Whose); 3] = [
        ("its ring's first look", |entry| match entry {
            ProgramEntry::FirstLook(seat) => Some(forms::seat(seat)),
            _ => None,
        }),
        ("its ring's second look", |entry| match entry {
            ProgramEntry::SecondLook(seat) => Some(forms::seat(seat)),
            _ => None,
        }),
        ("the OS members about it", |entry| match entry {
            ProgramEntry::About(member) => Some(forms::seat(Seat::Member(member))),
            _ => None,
        }),
    ];
    for (what, whose) in looks {
        let mut said: Vec<(String, Vec<String>)> = Vec::new();
        for outcome in &outcomes {
            let Some(who) = whose(outcome.entry) else {
                continue;
            };
            let words = match (outcome.not_entered, outcome.did.first()) {
                (Some(_), _) => "not entered".to_string(),
                (None, Some(ProgramDid::Look(Some(given)))) => verdict(*given),
                (None, _) => "no answer".to_string(),
            };
            match said.iter_mut().find(|(said, _)| *said == words) {
                Some((_, whos)) => whos.push(who),
                None => said.push((words, vec![who])),
            }
        }
        let said: Vec<String> = said
            .into_iter()
            .map(|(words, whos)| format!("{words} ({})", whos.join(" ")))
            .collect();
        if !said.is_empty() {
            lines.push(format!("  {what}: {}", said.join(", ")));
        }
    }
    lines
}

/// Whose look a program's entry is, in the console's form, or `None` for another kind.
type Whose = fn(ProgramEntry) -> Option<String>;

/// What a run of a program's entries recorded.
enum Recorded {
    /// This round, set by three or more harts.
    Round(Round),
    /// Nothing: its record entries ran and no three set one round.
    Nothing,
    /// Its record entries were not run.
    NotReached,
}

/// Whether a round of the program was recorded, by its record entries: the round three or
/// more harts set, as the console judges the kernel's.
fn recorded(outcomes: &[&ProgramOutcome]) -> Recorded {
    let set: Vec<Round> = outcomes
        .iter()
        .filter_map(|outcome| match outcome.did.first() {
            Some(ProgramDid::Recorded(Some(round))) => Some(*round),
            _ => None,
        })
        .collect();
    let most = set
        .iter()
        .find(|round| set.iter().filter(|other| other == round).count() >= HARTS - 1);
    match most {
        Some(round) => Recorded::Round(*round),
        None if outcomes
            .iter()
            .any(|o| matches!(o.entry, ProgramEntry::Record(_))) =>
        {
            Recorded::Nothing
        }
        None => Recorded::NotReached,
    }
}

/// The program's part of a period in one line, for `run`, or `None` with no program.
pub fn period_word(ran: &[Ran]) -> Option<String> {
    let outcomes: Vec<&ProgramOutcome> = ran.iter().flat_map(|one| one.program.iter()).collect();
    if outcomes.is_empty() {
        return None;
    }
    Some(match recorded(&outcomes) {
        Recorded::Round(round) => format!("the program recorded round {}", round.get()),
        Recorded::Nothing => "the program recorded nothing".to_string(),
        Recorded::NotReached => "the program's record not reached".to_string(),
    })
}

/// What a program's memory holds, for `show`: its round numbers, its value in the slot for
/// H0's round, and each observer's answers and each vote, H0's copy.
pub fn state(text: &mut Text, machine: &Machine) {
    if !machine.has_a_program() {
        return;
    }
    let rounds: Vec<String> = Hart::ALL
        .into_iter()
        .map(|hart| {
            let held =
                word(machine, Name::Round(hart)).map_or("?".to_string(), |r| r.get().to_string());
            format!("{} {held}", forms::hart(hart))
        })
        .collect();
    text.line(format!(
        "the program's round numbers: {}",
        rounds.join(", ")
    ));
    if let Some(round) = word(machine, Name::Round(Hart::H0)) {
        text.line(value(machine, round));
    }
    let answer = |name: Name| -> String {
        let Some(bytes) = machine
            .read_program(name)
            .and_then(|bytes| <[u8; ANSWER_LEN]>::try_from(bytes).ok())
        else {
            return "?".to_string();
        };
        let decoded = match name {
            Name::First { .. } => {
                sos_types::program::First::decode(&bytes).map(|a| (a.tick(), a.verdict()))
            }
            Name::Second { .. } => {
                sos_types::program::Second::decode(&bytes).map(|a| (a.tick(), a.verdict()))
            }
            _ => sos_types::program::About::decode(&bytes).map(|a| (a.tick(), a.verdict())),
        };
        decoded.map_or("none".to_string(), |(tick, said)| {
            format!("{} in period {}", verdict(said), tick.get())
        })
    };
    for (what, look) in [("first", true), ("second", false)] {
        let said: Vec<String> = Seat::ALL
            .into_iter()
            .map(|by| {
                let name = if look {
                    Name::First { by, copy: Hart::H0 }
                } else {
                    Name::Second { by, copy: Hart::H0 }
                };
                format!("{} {}", forms::seat(by), answer(name))
            })
            .collect();
        text.line(format!(
            "its ring's {what} answers, h0's copies: {}",
            said.join("; ")
        ));
    }
    let about: Vec<String> = Third::ALL
        .into_iter()
        .map(|by| {
            let name = Name::About { by, copy: Hart::H0 };
            format!("{} {}", forms::seat(Seat::Member(by)), answer(name))
        })
        .collect();
    text.line(format!(
        "the OS members about it, h0's copies: {}",
        about.join("; ")
    ));
    let votes: Vec<String> = Hart::ALL
        .into_iter()
        .map(|by| {
            let said = machine
                .read_program(Name::Vote { by, copy: Hart::H0 })
                .and_then(|bytes| <[u8; sos_types::VOTE_LEN]>::try_from(bytes).ok())
                .and_then(|bytes| Vote::decode(&bytes))
                .map_or("none".to_string(), |said| {
                    format!("{} in period {}", vote(said), said.tick().get())
                });
            format!("{} {said}", forms::hart(by))
        })
        .collect();
    text.line(format!(
        "the votes for it, h0's copies: {}",
        votes.join("; ")
    ));
}

/// A program's round number at `name`, read.
fn word(machine: &Machine, name: Name) -> Option<Round> {
    let bytes = <[u8; ROUND_LEN]>::try_from(machine.read_program(name)?).ok()?;
    Some(Round::decode(&bytes))
}

/// The program's value in the slot for `round`, in words: its label and its two numbers.
fn value(machine: &Machine, round: Round) -> String {
    let slot = round.slot();
    let label = machine
        .read_program(Name::Label(slot))
        .and_then(|bytes| <[u8; LABEL_LEN]>::try_from(bytes).ok())
        .and_then(|bytes| Label::decode(&bytes));
    let bytes = machine
        .read_program(Name::Bytes(slot))
        .and_then(|bytes| <[u8; VALUE_LEN]>::try_from(bytes).ok());
    let label = match label {
        Some(Label::For { round, made }) => {
            format!("round {}, made in period {}", round.get(), made.get())
        }
        Some(Label::Empty) => "empty".to_string(),
        None => "not a label".to_string(),
    };
    let numbers = bytes.map_or("?".to_string(), |bytes| {
        let counter = Counter::read(&state_of(&bytes));
        let steps = if counter.steps() == 1 {
            "step"
        } else {
            "steps"
        };
        format!("{} {steps}, {} keys", counter.steps(), counter.keys())
    });
    format!(
        "the program's value, slot {}: {label}: {numbers}",
        forms::slot(slot)
    )
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::command::{Command, Periods};
    use crate::console::Console;

    #[test]
    fn with_a_program_a_period_and_show_say_its_round_and_what_its_ring_answered() {
        let mut console = Console::boot().unwrap();
        let booted = console.apply(Command::Program);
        assert!(
            booted.contains("the counter beside the kernel's scope"),
            "{booted}"
        );
        assert!(booted.contains("chooses it from the menu"), "{booted}");
        // Period 1 takes the space and chooses the counter, which is not yet shown: it
        // records nothing. From period 2 it is shown.
        let first = console.apply(Command::Period);
        assert!(!first.contains("the program: round 1 recorded"), "{first}");
        let period = console.apply(Command::Period);
        assert!(period.contains("the program: round 1 recorded"), "{period}");
        assert!(
            period.contains("its ring's first look: clear for round 0 (c m0 m1 m2)"),
            "{period}"
        );
        assert!(
            period.contains("its ring's second look: clear for round 0 (c m0 m1 m2)"),
            "{period}"
        );
        assert!(
            period.contains("the OS members about it: clear for round 0 (m0 m1 m2)"),
            "{period}"
        );
        let shown = console.apply(Command::Show);
        assert!(
            shown.contains("the program's round numbers: h0 1, h1 1, h2 1, h3 1"),
            "{shown}"
        );
        assert!(
            shown
                .contains("the program's value, slot 1: round 1, made in period 2: 1 step, 0 keys"),
            "{shown}"
        );
        assert!(shown.contains("its ring's first answers"), "{shown}");
        let line = console.apply(Command::Run(Periods::new(1).unwrap()));
        let words = line.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(words.contains("the program recorded round 2"), "{line}");
    }

    #[test]
    fn next_runs_after_a_kernel_s_entry_the_program_s_entries_that_follow_it() {
        let mut console = Console::boot().unwrap();
        console.apply(Command::Program);
        let mut said = Vec::new();
        for _ in 0..5 {
            said.push(console.apply(Command::Next(sos_sim::Limit::Whole)));
        }
        let last = said.last().unwrap();
        assert!(
            last.contains("then the OS member m0 about the program on h1: clear for round 0"),
            "{last}"
        );
        assert!(
            last.contains("then the program's first look by m2 on h3: clear for round 0"),
            "{last}"
        );
    }

    #[test]
    fn a_console_alone_says_nothing_of_a_program_and_reset_keeps_the_system() {
        let mut console = Console::boot().unwrap();
        let shown = console.apply(Command::Show);
        assert!(!shown.contains("program"), "{shown}");
        console.apply(Command::Program);
        console.apply(Command::Reset);
        assert!(console.machine().has_a_program());
        let shown = console.apply(Command::Show);
        assert!(shown.contains("the program's round numbers"), "{shown}");
    }
}
