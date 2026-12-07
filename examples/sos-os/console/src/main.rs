//! The console's program, started from the top of the repository by `cargo console`. It
//! reads lines from standard input, hands each to the console, and prints what comes back.
//! Everything else is in the library, where it is tested without a terminal.
//!
//! When the input is not a terminal, each line read is printed after the prompt, so a
//! session piped in reads as it would have been typed.

use sos_console::console::{Console, Reply};
use sos_console::report;
use std::io::{self, BufRead, IsTerminal, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

/// Boots the console and runs it until `quit` or the end of input.
fn run() -> Result<(), String> {
    let mut console = Console::boot()
        .map_err(|fault| format!("the machine did not boot: {}", report::fault(fault)))?;
    let stdin = io::stdin();
    let echo = !stdin.is_terminal();
    let mut out = io::stdout().lock();
    writeln!(out, "{}", Console::opening()).map_err(said)?;
    let mut lines = stdin.lock().lines();
    loop {
        write!(out, "{}", console.prompt()).map_err(said)?;
        out.flush().map_err(said)?;
        let Some(line) = lines.next() else {
            return writeln!(out).map_err(said);
        };
        let line = line.map_err(said)?;
        if echo {
            writeln!(out, "{line}").map_err(said)?;
        }
        match console.enter(&line) {
            Reply::End => return Ok(()),
            Reply::Show(text) => writeln!(out, "{text}\n").map_err(said)?,
        }
    }
}

/// An error of input or output, in words.
fn said(error: io::Error) -> String {
    format!("input or output failed: {error}")
}
