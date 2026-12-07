//! The kernel against the simulator, from the top of the repository:
//!
//! ```text
//! cargo run --release -p sos-against -- BUILD PERIODS [SEED [FAULTS [input]]]
//! cargo run --release -p sos-against -- BUILD PERIODS typed N=HEX...
//! cargo run --release -p sos-against -- measure BUILD PERIODS [RUNS]
//! ```
//!
//! With `measure`, it runs the build's kernel `RUNS` times, one if not said, each for the
//! measure's script of `PERIODS` periods, eight at least, held at the kernel's places and
//! let go, and prints each run's table of every slice's entries and then all runs'
//! together; it holds nothing to the simulator (`measure`, `records/briefs/144`). Otherwise:
//!
//! `BUILD` is `kernel` or `kernel-dev`, the alias whose build is held. The program builds it
//! by the alias's own words, reads the clock the built file carries and refuses to go on
//! unless it is the clock the program holds that build by, says the period's length in
//! counts, starts the emulator as the runner does, and holds `PERIODS`
//! periods from the machine's first, three at least: it types the end key so that the last
//! period's send asks the end, twice where a program is shown (`records/briefs/138`, decided
//! 6), or a script's own keys choose `exit` and the run ends in the period whose send asks
//! it, holds what the machine's input copies held to what it typed,
//! and holds the machine's end to the simulator's, the leaving after the rows and the
//! emulator ending by itself. Where the simulator asks no end it ends the emulator itself
//! and says so: with nothing put in, that is a failure, said with the period and how many
//! bytes typed were never held. With a `SEED` alone, the run with nothing wrong is typed
//! with bytes the seed draws; with `typed` and words `N=HEX`, by a script: after each period
//! `N` the bytes `HEX` says. With a `SEED` and a count of `FAULTS`, it draws that many
//! faults of a stored thing changed from the simulator's list, or with `input` only faults
//! of an input copy between a period's drain and its step, and runs each in an emulator of
//! its own, put in at its place, every period held, typing in each run bytes drawn by the
//! seed in the periods before the end key. The faults are of the kernel's scope's stored
//! things and, one kind in twelve, of the program's (`records/briefs/135`, decided 9). It
//! says of every period whether every name of both scopes was held, and each scope's
//! rounds, prints every difference whole, ends every emulator it started, and exits with
//! failure if any period was not held.
//!
//! Everything but the starting and the printing is in the library, tested with a double.

use sos_against::draw::{draw_among, Among, Lists};
use sos_against::emulator::Emulator;
use sos_against::failure::Failure;
use sos_against::measure::stub::{self, Measured};
use sos_against::measure::{table, Entry, Script};
use sos_against::qemu::Qemu;
use sos_against::report;
use sos_against::run::{run, Plan, Ran};
use sos_against::runner::{held, kernel, Build, CONFIG};
use sos_against::simulated::Simulated;
use sos_against::typing::Typing;
use sos_clock::{Clock, Lengths};
use sos_kernel::elf::Elf;
use sos_sim::kinds::{FaultKind, List};
use sos_sim::scoped::kinds::{ScopedKind, ScopedList};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    if let ["measure", rest @ ..] = words.as_slice() {
        return match measured(rest) {
            Some((build, script, runs)) => measure(build, script, runs),
            None => usage(),
        };
    }
    let Some((build, periods, asked)) = asked(&words) else {
        return usage();
    };
    let outcome = built(build).and_then(|file| {
        let lengths = clock_of(build, &file)?;
        println!(
            "the clock: a period of {} counts, the kernel's and this program's, lengths \
             {lengths:?}",
            build.clock().period_len()
        );
        match asked {
            Asked::Clean(typing) => clean(build, &file, periods, typing),
            Asked::Faults { seed, count, among } => {
                with_faults(build, &file, periods, seed, count, among)
            }
        }
    });
    match outcome {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(failure) => {
            println!("FAILED: {failure}");
            ExitCode::FAILURE
        }
    }
}

/// What was asked beside the build and the periods.
enum Asked {
    /// A run with nothing wrong, typed so.
    Clean(Typing),
    /// Runs with one fault each, drawn by `seed`, `count` of them, among those `among` says.
    Faults {
        /// The seed.
        seed: u64,
        /// How many.
        count: usize,
        /// Among which faults.
        among: Among,
    },
}

/// The build, the periods and what else was asked, from the words the program was called
/// with; none where they are not as `usage` says.
fn asked(words: &[&str]) -> Option<(Build, u64, Asked)> {
    let (build, periods, rest) = match words {
        [build, periods, rest @ ..] => (Build::named(build)?, periods.parse().ok()?, rest),
        _ => return None,
    };
    let asked = match rest {
        [] => Asked::Clean(Typing::END_ALONE),
        ["typed", words @ ..] => Asked::Clean(Typing::script_of(words, periods)?),
        [seed] => Asked::Clean(Typing::drawn(seed.parse().ok()?, 0)),
        [seed, count, among @ ..] => Asked::Faults {
            seed: seed.parse().ok()?,
            count: count.parse().ok()?,
            among: match among {
                [] => Among::All,
                ["input"] => Among::TypedInput,
                _ => return None,
            },
        },
    };
    Some((build, periods, asked))
}

/// How the program is called.
fn usage() -> ExitCode {
    println!("sos-against BUILD PERIODS              hold PERIODS periods with nothing wrong,");
    println!("                                       three at least, ended by the end key");
    println!("sos-against BUILD PERIODS SEED         the same, typed with bytes SEED draws");
    println!("sos-against BUILD PERIODS typed N=HEX...");
    println!("                                       the same, typed after each period N the");
    println!("                                       bytes HEX says, at most sixteen, all before");
    println!("                                       the period three before the last");
    println!("sos-against BUILD PERIODS SEED FAULTS  and FAULTS faults drawn by SEED, each run");
    println!("                                       typed with bytes SEED draws");
    println!("sos-against BUILD PERIODS SEED FAULTS input");
    println!("                                       the faults drawn among those of an input");
    println!("                                       copy between its period's drain and step");
    println!("sos-against measure BUILD PERIODS [RUNS]");
    println!("                                       measure PERIODS periods, eight at least, of");
    println!("                                       RUNS runs, one if not said: each slice's");
    println!("                                       entries, typed by the measure's script");
    println!("BUILD: kernel or kernel-dev");
    ExitCode::FAILURE
}

/// The build, the script and how many runs the measure is asked for, from the words after
/// `measure`; none where they are not as `usage` says.
fn measured(words: &[&str]) -> Option<(Build, Script, u64)> {
    let (build, periods, runs) = match words {
        [build, periods] => (build, periods, "1"),
        [build, periods, runs] => (build, periods, *runs),
        _ => return None,
    };
    let runs: u64 = runs.parse().ok()?;
    Some((
        Build::named(build)?,
        Script::of(periods.parse().ok()?)?,
        (runs > 0).then_some(runs)?,
    ))
}

/// The measure of `build`'s kernel (`records/briefs/144`): `runs` runs of the script's
/// periods, each on an emulator of its own, each run's table and then all runs' together.
/// Whether every run ended by `exit`: the program stops at the first that did not.
fn measure(build: Build, script: Script, runs: u64) -> ExitCode {
    let outcome = built(build).and_then(|file| {
        let lengths = clock_of(build, &file)?;
        let clock = build.clock();
        println!(
            "the measure of {}: {} periods, runs: {runs}; the clock: a period of {} counts, the \
             kernel's and this program's, lengths {lengths:?}",
            build.alias(),
            script.periods(),
            clock.period_len()
        );
        let mut all: Vec<Vec<Entry>> = Vec::new();
        for number in 1..=runs {
            let begun = Instant::now();
            let mut qemu = Qemu::start(&file)?;
            let measured = stub::measure(&mut qemu, &clock, script);
            let ended = qemu.end();
            let measured = measured?;
            ended?;
            let entries = measured.reader.entries().to_vec();
            println!(
                "\nrun {number} of {runs}, {:.1} s",
                begun.elapsed().as_secs_f64()
            );
            print_run(&clock, &measured, &entries);
            let well = measured.ended_well && measured.reader.ended().is_some();
            all.push(entries);
            if !well {
                println!("run {number} did not end by exit: the measure stops here");
                return Ok(false);
            }
        }
        let every: Vec<&[Entry]> = all.iter().map(Vec::as_slice).collect();
        println!("\nall runs together, {runs} of them");
        print_tables(&clock, &every);
        Ok(true)
    });
    match outcome {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(failure) => {
            println!("FAILED: {failure}");
            ExitCode::FAILURE
        }
    }
}

/// What one run of the measure gave: how it went, and its tables.
fn print_run(clock: &Clock, measured: &Measured, entries: &[Entry]) {
    println!(
        "the machine's first period {}; {} stops; the steps past them added {} counts in \
         all; the send of period {} asked the end; the emulator ended by itself with \
         success: {}",
        measured
            .first
            .map_or_else(|| "none".to_string(), |first| first.to_string()),
        measured.stops,
        table::counts(measured.stepped),
        measured
            .reader
            .ended()
            .map_or_else(|| "none".to_string(), |period| period.to_string()),
        measured.ended_well
    );
    let typed: Vec<String> = measured
        .keys
        .typings()
        .iter()
        .map(|(period, bytes)| format!("after {period}: {bytes:02x?}"))
        .collect();
    println!("typed: {}", typed.join("; "));
    print_tables(clock, &[entries]);
}

/// The table of `runs`, and the out slice's.
fn print_tables(clock: &Clock, runs: &[&[Entry]]) {
    println!("{}", table::text(&table::lines(clock, runs)));
    let sends = table::sends(runs);
    println!("\nthe out slice, by the rows a send wrote:");
    println!("{}", table::sends_text(&sends));
    if let Some(longest) = sends.iter().max_by_key(|one| one.longest) {
        println!(
            "the longest send: {} counts, {} rows",
            table::counts(longest.longest),
            longest.rows
        );
    }
}

/// Builds the kernel of `build` by its alias's words, and gives its file.
fn built(build: Build) -> Result<PathBuf, Failure> {
    let kernel = kernel(CONFIG, build)
        .ok_or_else(|| Failure::Start(format!("no alias {} as expected", build.alias())))?;
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let status = Command::new(cargo)
        .args(&kernel.build)
        .status()
        .map_err(|error| Failure::Start(format!("cargo: {error}")))?;
    if !status.success() {
        return Err(Failure::Start(format!("the kernel's build: {status}")));
    }
    // The program is `<target folder>/<profile>/sos-against`; the kernel is in the same
    // target folder, under its own target.
    let exe = std::env::current_exe().map_err(|error| Failure::Host(error.to_string()))?;
    let target = exe
        .parent()
        .and_then(|profile| profile.parent())
        .ok_or_else(|| Failure::Host("no target folder above the program".to_string()))?;
    let file = kernel.file(target);
    if file.is_file() {
        Ok(file)
    } else {
        Err(Failure::Start(format!("no kernel at {}", file.display())))
    }
}

/// The lengths of the clock the kernel's file `file` was built with, which it carries,
/// held to the clock this program holds `build` by: read before any emulator starts, and
/// the program refuses to run a kernel whose clock is not its own, saying both
/// (`records/briefs/103`, decided 5).
fn clock_of(build: Build, file: &Path) -> Result<Lengths, Failure> {
    let bytes = std::fs::read(file).map_err(|error| Failure::Host(error.to_string()))?;
    let carried = Elf::read(&bytes).and_then(|elf| Lengths::carried(|name| elf.symbol(name)));
    held(build, carried)
}

/// One run on a fresh emulator of `build`'s kernel: started, run and ended, however the run
/// went.
fn one(
    build: Build,
    file: &Path,
    plan: Plan,
    periods: u64,
    typing: Typing,
) -> Result<Ran, Failure> {
    let mut qemu = Qemu::start(file)?;
    let ran = run(&mut qemu, plan, periods, &build.clock(), typing);
    let ended = qemu.end();
    let ran = ran?;
    ended?;
    Ok(ran)
}

/// The run with nothing wrong, typed as `typing` says: whether every period was held.
fn clean(build: Build, file: &Path, periods: u64, typing: Typing) -> Result<bool, Failure> {
    println!(
        "the kernel against the simulator: {}, {periods} periods asked, typed {typing:?}",
        build.alias()
    );
    let begun = Instant::now();
    let ran = one(build, file, Plan::Clean, periods, typing)?;
    println!(
        "boot sent {} bytes before the first row; the first period it runs is {}",
        ran.boot.len(),
        ran.read.first().map_or(0, |read| read.period)
    );
    println!("{}", report::readings(&ran));
    println!(
        "took {:.1} s; the machine stopped {:.1} s of it",
        begun.elapsed().as_secs_f64(),
        ran.stopped.as_secs_f64()
    );
    Ok(ran.differences.is_empty())
}

/// The runs with one fault each: whether every period of every run was held.
fn with_faults(
    build: Build,
    file: &Path,
    periods: u64,
    seed: u64,
    count: usize,
    among: Among,
) -> Result<bool, Failure> {
    println!(
        "the kernel against the simulator with one fault: seed {seed}, {count} faults, among \
         {among:?}"
    );
    let list =
        List::new(FaultKind::Stored).map_err(|fault| Failure::Simulator(format!("{fault:?}")))?;
    let program = ScopedList::new(ScopedKind::ProgramStored)
        .map_err(|fault| Failure::Simulator(format!("{fault:?}")))?;
    let lists = Lists {
        kernel: &list,
        program: &program,
    };
    let draws = draw_among(lists, seed, count, among)?;
    println!(
        "drawn from {} faults of a stored thing of the kernel's scope's changed and {} of the \
         program's: {} indexes drawn; of those of the kind and phase wanted, {} left out as \
         inside an entry and {} as among one slice's entries; {} of the {} faults drawn are of \
         the program's things",
        list.count(),
        program.count(),
        draws.tried,
        draws.inside,
        draws.among,
        draws
            .drawn
            .iter()
            .filter(|drawn| drawn.is_program_s())
            .count(),
        draws.drawn.len()
    );
    let mut rows = Vec::new();
    let mut all_held = true;
    for (number, drawn) in draws.drawn.iter().enumerate() {
        let number = number.saturating_add(1);
        let begun = Instant::now();
        let simulated = Simulated::fault(&drawn.fault, drawn.stop)?;
        let typing = Typing::drawn(seed, u64::try_from(number).unwrap_or(u64::MAX));
        match one(
            build,
            file,
            Plan::Fault(Box::new(simulated)),
            periods,
            typing,
        ) {
            Ok(ran) => {
                println!("{}", report::fault(number, drawn, &ran));
                println!(
                    "  took {:.1} s; the machine stopped {:.1} s of it",
                    begun.elapsed().as_secs_f64(),
                    ran.stopped.as_secs_f64()
                );
                all_held &= ran.differences.is_empty();
                rows.push(report::row(number, drawn, &ran));
            }
            Err(failure) => {
                println!("fault {number}, index {}: FAILED: {failure}", drawn.index);
                all_held = false;
                rows.push(format!(
                    "| {number} | {} | FAILED: {failure} | | | | | | |",
                    drawn.index
                ));
            }
        }
    }
    println!("\n{}", report::TABLE_HEAD);
    for row in rows {
        println!("{row}");
    }
    Ok(all_held)
}
