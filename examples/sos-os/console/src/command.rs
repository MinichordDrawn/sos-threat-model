//! A command: a typed value read from one line. The commands are the console's README's,
//! and each runs entries of `protocol.md`'s "One period", reads memory, or changes it by
//! hand.
//!
//! Reading a line takes no state, so a line that is not a command cannot change anything:
//! it is refused with one line that says why. Every value a command carries is checked as
//! it is read, so a command that is made can be carried out: a name exists, a byte is
//! inside its name, a count of periods is no larger than [`MOST_PERIODS`].

use crate::byte::Byte;
use crate::forms;
use crate::text::Text;
use sos_parts::map::Name;
use sos_sim::Limit;
use sos_types::Hart;

/// The most periods one `run` may run.
pub const MOST_PERIODS: u32 = 1000;

/// What one line asks for: to end, or a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    /// `quit`: the console ends. So does the end of input.
    Quit,
    /// Anything else the console does.
    Command(Command),
}

/// A command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// `help`: the commands, one line each.
    Help,
    /// `show`: the state.
    Show,
    /// `next`, or `next N`: runs the next entry, whole or ended after `N` writes.
    Next(Limit),
    /// `phase`: runs to the end of the phase.
    Phase,
    /// `period`: runs to the end of the period, and shows it in brief.
    Period,
    /// `run N`: runs `N` periods, one line each.
    Run(Periods),
    /// `names TEXT`: every name whose form holds the text.
    Names(String),
    /// `peek NAME`: the bytes at a name, and what they decode to.
    Peek(Name),
    /// `poke NAME I VALUE` or `poke OFFSET VALUE`: one byte set by hand.
    Poke(Byte, u8),
    /// `stop HART`: that hart's entries are not run from now on.
    Stop(Hart),
    /// `reset`: boots again, with nothing stopped.
    Reset,
    /// `program`: boots again, with the counter, a program, beside the kernel's scope.
    Program,
}

/// A count of periods for `run`: at least one, and at most [`MOST_PERIODS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Periods(u32);

impl Periods {
    /// `count` periods, or `None` if it is none or more than [`MOST_PERIODS`].
    pub fn new(count: u32) -> Option<Periods> {
        (1..=MOST_PERIODS)
            .contains(&count)
            .then_some(Periods(count))
    }

    /// How many.
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// Why a line is not a command: one line, for the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused(pub String);

/// One command's row of [`COMMANDS`]: the words that name it, what follows them, what it
/// does, and how what follows is read.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    /// The words that name it, the full word first.
    pub words: &'static [&'static str],
    /// What follows the word, as the help shows it.
    pub takes: &'static str,
    /// What it does, in a few words.
    pub does: &'static str,
    /// Reads what follows the word.
    read: fn(&[&str]) -> Result<Input, Refused>,
}

/// Every command, in the order the help lists them. Reading a line and the help both go
/// through this one table, so a command cannot be read and missing from the help.
pub static COMMANDS: [Row; 14] = [
    Row {
        words: &["help", "h"],
        takes: "",
        does: "the commands, one line each",
        read: |args| alone(args, Input::Command(Command::Help)),
    },
    Row {
        words: &["show", "s"],
        takes: "",
        does: "the state: rounds, slots, answers, votes, what differs from boot",
        read: |args| alone(args, Input::Command(Command::Show)),
    },
    Row {
        words: &["next", "n"],
        takes: "[N]",
        does: "runs the next entry, whole or ended after N writes",
        read: next,
    },
    Row {
        words: &["phase"],
        takes: "",
        does: "runs to the end of the phase, one line for each entry",
        read: |args| alone(args, Input::Command(Command::Phase)),
    },
    Row {
        words: &["period", "p"],
        takes: "",
        does: "runs to the end of the period and shows it in brief",
        read: |args| alone(args, Input::Command(Command::Period)),
    },
    Row {
        words: &["run"],
        takes: "N",
        does: "runs N periods, one line each",
        read: run,
    },
    Row {
        words: &["names"],
        takes: "[TEXT]",
        does: "every name whose form holds TEXT: where it lies, its length, its writer",
        read: names,
    },
    Row {
        words: &["peek"],
        takes: "NAME",
        does: "the bytes at a name, and what they decode to",
        read: peek,
    },
    Row {
        words: &["poke"],
        takes: "NAME I VALUE",
        does: "sets byte I of NAME to VALUE, in hex, by hand",
        read: poke,
    },
    Row {
        words: &["poke"],
        takes: "OFFSET VALUE",
        does: "sets the byte at OFFSET in the whole map to VALUE, in hex, by hand",
        read: poke,
    },
    Row {
        words: &["stop"],
        takes: "HART",
        does: "that hart's entries are not run from now on",
        read: stop,
    },
    Row {
        words: &["reset"],
        takes: "",
        does: "boots again, with nothing stopped",
        read: |args| alone(args, Input::Command(Command::Reset)),
    },
    Row {
        words: &["program"],
        takes: "",
        does: "boots again, with the counter, a program, beside the kernel's scope",
        read: |args| alone(args, Input::Command(Command::Program)),
    },
    Row {
        words: &["quit", "q"],
        takes: "",
        does: "ends, as the end of input does",
        read: |args| alone(args, Input::Quit),
    },
];

/// The commands, one line each, for `help`, from [`COMMANDS`].
pub fn help() -> Text {
    let mut text = Text::new();
    text.line("commands (an empty line is next):");
    for row in &COMMANDS {
        let head = format!("{} {}", row.words.join(", "), row.takes);
        text.line(format!("  {:<HELP$} {}", head.trim_end(), row.does));
    }
    text
}

/// The width the words of a command and what follows them are padded to, in the help.
const HELP: usize = 20;

/// Reads `line` as a command. An empty line is `next`.
pub fn parse(line: &str) -> Result<Input, Refused> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let Some((first, args)) = words.split_first() else {
        return Ok(Input::Command(Command::Next(Limit::Whole)));
    };
    let row = COMMANDS
        .iter()
        .find(|row| row.words.contains(first))
        .ok_or_else(|| refused(format!("{} is not a command", quoted(first))))?;
    (row.read)(args)
}

/// `input`, if nothing follows the word.
fn alone(args: &[&str], input: Input) -> Result<Input, Refused> {
    match args {
        [] => Ok(input),
        [extra, ..] => Err(refused(format!("{} was not looked for", quoted(extra)))),
    }
}

/// `next` or `next N`.
fn next(args: &[&str]) -> Result<Input, Refused> {
    let limit = match args {
        [] => Limit::Whole,
        [count] => Limit::Writes(
            decimal(count).ok_or_else(|| refused("next takes a count of writes".to_string()))?,
        ),
        [_, extra, ..] => return Err(refused(format!("{} was not looked for", quoted(extra)))),
    };
    Ok(Input::Command(Command::Next(limit)))
}

/// `run N`.
fn run(args: &[&str]) -> Result<Input, Refused> {
    let [count] = args else {
        return Err(refused("run takes one count of periods".to_string()));
    };
    decimal(count)
        .and_then(Periods::new)
        .map(|periods| Input::Command(Command::Run(periods)))
        .ok_or_else(|| refused(format!("run takes a count from 1 to {MOST_PERIODS}")))
}

/// `names` or `names TEXT`.
fn names(args: &[&str]) -> Result<Input, Refused> {
    match args {
        [] => Ok(Input::Command(Command::Names(String::new()))),
        [text] => Ok(Input::Command(Command::Names((*text).to_string()))),
        [_, extra, ..] => Err(refused(format!("{} was not looked for", quoted(extra)))),
    }
}

/// `peek NAME`.
fn peek(args: &[&str]) -> Result<Input, Refused> {
    let [form] = args else {
        return Err(refused("peek takes one name".to_string()));
    };
    Ok(Input::Command(Command::Peek(name(form)?)))
}

/// `poke NAME I VALUE` or `poke OFFSET VALUE`.
fn poke(args: &[&str]) -> Result<Input, Refused> {
    let (byte, value) = match args {
        [form, index, value] => {
            let name = name(form)?;
            let byte = decimal(index)
                .and_then(|index| Byte::of(name, index))
                .ok_or_else(|| {
                    refused(format!(
                        "{form} has bytes 0 to {}",
                        name.place().length().saturating_sub(1)
                    ))
                })?;
            (byte, value)
        }
        [offset, value] => {
            let byte = decimal(offset)
                .and_then(Byte::at)
                .ok_or_else(|| refused("no byte of the map is at that offset".to_string()))?;
            (byte, value)
        }
        _ => {
            return Err(refused(
                "poke takes a name, an index and a value, or an offset and a value".to_string(),
            ))
        }
    };
    let value = hex(value).ok_or_else(|| refused("a value is one byte, in hex".to_string()))?;
    Ok(Input::Command(Command::Poke(byte, value)))
}

/// `stop HART`.
fn stop(args: &[&str]) -> Result<Input, Refused> {
    let [form] = args else {
        return Err(refused("stop takes one hart".to_string()));
    };
    forms::read_hart(form)
        .map(|hart| Input::Command(Command::Stop(hart)))
        .ok_or_else(|| refused(format!("{} is not a hart: h0 to h3", quoted(form))))
}

/// The name whose form is `form`.
fn name(form: &str) -> Result<Name, Refused> {
    forms::read_name(form)
        .ok_or_else(|| refused(format!("{} is no name; names lists them", quoted(form))))
}

/// A number in decimal digits, and nothing else: no sign, no space.
fn decimal<T: core::str::FromStr>(word: &str) -> Option<T> {
    let digits = !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_digit());
    digits.then(|| word.parse().ok()).flatten()
}

/// One byte in hex: one or two hex digits, after `0x` or not.
fn hex(word: &str) -> Option<u8> {
    let digits = word
        .strip_prefix("0x")
        .or_else(|| word.strip_prefix("0X"))
        .unwrap_or(word);
    let hex = (1..=2).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_hexdigit());
    hex.then(|| u8::from_str_radix(digits, 16).ok()).flatten()
}

/// The most of a person's word that a refusal shows, so a refusal stays one line.
const QUOTED: usize = 24;

/// A person's word, quoted, cut short if it is long.
fn quoted(word: &str) -> String {
    let mut chars = word.chars();
    let head: String = chars.by_ref().take(QUOTED).collect();
    let more = if chars.next().is_some() { "..." } else { "" };
    format!("'{head}{more}'")
}

/// A refusal that ends with where to look.
fn refused(why: String) -> Refused {
    Refused(format!("{why}. help lists the commands."))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
pub(crate) mod tests {
    use super::*;
    use sos_parts::map::MAP_LEN;

    fn command(command: Command) -> Result<Input, Refused> {
        Ok(Input::Command(command))
    }

    fn name(form: &str) -> Name {
        forms::read_name(form).unwrap()
    }

    #[test]
    fn every_command_parses_from_each_of_its_forms() {
        let bytes = name("counter.A.1.bytes");
        let poked = Byte::of(bytes, 3).unwrap();
        let offset = poked.offset().to_string();
        let want = [
            ("help", command(Command::Help)),
            ("h", command(Command::Help)),
            ("show", command(Command::Show)),
            ("s", command(Command::Show)),
            ("", command(Command::Next(Limit::Whole))),
            ("   ", command(Command::Next(Limit::Whole))),
            ("next", command(Command::Next(Limit::Whole))),
            ("n", command(Command::Next(Limit::Whole))),
            ("next 2", command(Command::Next(Limit::Writes(2)))),
            ("n 0", command(Command::Next(Limit::Writes(0)))),
            ("phase", command(Command::Phase)),
            ("period", command(Command::Period)),
            ("p", command(Command::Period)),
            ("run 3", command(Command::Run(Periods::new(3).unwrap()))),
            (
                "run 1000",
                command(Command::Run(Periods::new(1000).unwrap())),
            ),
            (
                "names counter",
                command(Command::Names("counter".to_string())),
            ),
            ("names", command(Command::Names(String::new()))),
            ("peek round.h2", command(Command::Peek(name("round.h2")))),
            (
                "poke counter.A.1.bytes 3 ff",
                command(Command::Poke(poked, 0xFF)),
            ),
            (
                "poke counter.A.1.bytes 3 0x0F",
                command(Command::Poke(poked, 0x0F)),
            ),
            (
                &format!("poke {offset} ff"),
                command(Command::Poke(poked, 0xFF)),
            ),
            ("stop h2", command(Command::Stop(Hart::H2))),
            ("reset", command(Command::Reset)),
            ("quit", Ok(Input::Quit)),
            ("q", Ok(Input::Quit)),
            ("  next   2  ", command(Command::Next(Limit::Writes(2)))),
        ];
        for (line, input) in want {
            assert_eq!(parse(line), input, "{line:?}");
        }
    }

    /// Lines that are not commands: unknown words, missing and extra words, numbers too
    /// large, a name that does not exist, an index past the end.
    pub fn odd_lines() -> Vec<String> {
        let mut lines: Vec<String> = [
            "nonsense",
            "NEXT",
            "help me",
            "show all",
            "next two",
            "next -1",
            "next +2",
            "next 99999999999999999999999999",
            "next 1 2",
            "phase 1",
            "period now",
            "run",
            "run 0",
            "run 1001",
            "run 99999999999999999999",
            "run -3",
            "names a b",
            "peek",
            "peek nothing.here",
            "peek counter.A.2.bytes",
            "peek counter.A.0.bytes extra",
            "poke",
            "poke counter.A.0.bytes",
            "poke counter.A.0.bytes 72 00",
            "poke counter.A.0.bytes 99999999999999999999999 00",
            "poke counter.A.0.bytes 0 100",
            "poke counter.A.0.bytes 0 -1",
            "poke counter.A.0.bytes 0 +1",
            "poke counter.A.0.bytes 0 g",
            "poke counter.A.0.bytes 0 0x",
            "poke counter.A.0.bytes 0 ff 1",
            "poke nothing 0 00",
            "poke 0",
            "poke 99999999 00",
            "poke 0 ff ff ff",
            "stop",
            "stop h4",
            "stop h1 h2",
            "stop H1",
            "reset now",
            "quit now",
            "\u{00e9}",
        ]
        .map(str::to_string)
        .to_vec();
        lines.push(format!("poke {MAP_LEN} 00"));
        lines.push(format!("poke {} 00", usize::MAX));
        lines
    }

    #[test]
    fn each_odd_line_is_refused_with_one_line() {
        for line in odd_lines() {
            let parsed = parse(&line);
            assert!(parsed.is_err(), "{line:?} was read as {parsed:?}");
            if let Err(Refused(why)) = parsed {
                assert!(!why.is_empty(), "{line:?}");
                assert_eq!(why.lines().count(), 1, "{line:?}");
            }
        }
    }
}
