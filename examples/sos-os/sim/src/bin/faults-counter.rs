//! The run of every single fault of the system with the counter, a program beside the
//! kernel's scope: `cargo run --release -p sos-sim --bin faults-counter`.
//! `records/briefs/132`, item 5; `simulator.md`, "The system with a program".
//!
//! As `faults`, the run of the system without a program, which is as it is:
//!
//! - With no argument it prints every kind with its exact count, and runs nothing.
//! - With a kind's name, and a seed or none, it prints the seed, measures how many of the
//!   kind's faults run in a second, runs the kind whole if that takes about [`DRAW`] or less,
//!   or if the kind is always run whole (`ScopedKind::always_whole`), and otherwise draws
//!   from it by index for about that long; then it prints what the run of the kind gives
//!   back, with the counts of what is not judged.
//! - With a kind's name, `index` and a number, and a seed or none, it runs that one fault and
//!   prints it whole, period by period.
//! - It exits with failure where a fault run did not pass or stopped at a fault of the
//!   machine.
//!
//! As `faults`, one run in eight is typed so that the menu's mark is on `exit` when its
//! fault lands (`trial::on_exit_of`): here with no choosing key first, so the counter is not
//! chosen and the menu stays shown; so never a run of a fault that lands in a step, which
//! lands only where the counter is shown. A run of that share that `exit` ends short of the
//! eight whole periods rule 3 and claim 6 need, every other rule and claim judged and passed,
//! passes with
//! those not judged, and is counted (`scoped::sweep::judged`, `records/briefs/144`, "What to
//! build", 3).
//!
//! Sixteen kinds, of about [`DRAW`] each but the three always run whole, and the measure
//! before each, are to end in one sitting, as the run without a program's eight kinds of
//! about a minute each do.

use sos_sim::scoped::kinds::{ScopedKind, ScopedList};
use sos_sim::scoped::sweep::{judged, sweep, ScopedReport};
use sos_sim::scoped::{count, trial, words};
use sos_sim::sweep::Plan;
use sos_sim::Typed;

use std::io::Write as _;
use std::process::ExitCode;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// About how long a kind may run: whole if it fits, drawn for this long if not.
const DRAW: Duration = Duration::from_secs(42);

/// How long the measure runs before the plan is chosen.
const MEASURE: Duration = Duration::from_secs(3);

/// How many failed runs are shown period by period; every one is listed whole.
const SHOWN: usize = 5;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] => counts(),
        [kind] => run_kind(kind, None),
        [kind, "index", index] => one(kind, index, None),
        [kind, "index", index, seed] => match seed.parse::<u64>() {
            Ok(seed) => one(kind, index, Some(seed)),
            Err(_) => usage(),
        },
        [kind, seed] => match seed.parse::<u64>() {
            Ok(seed) => run_kind(kind, Some(seed)),
            Err(_) => usage(),
        },
        _ => usage(),
    }
}

/// How the program is called.
fn usage() -> ExitCode {
    println!("faults-counter                 every kind with its count");
    println!("faults-counter KIND [SEED]     run a kind: whole, or drawn from SEED or the clock");
    println!("faults-counter KIND index N [SEED]  run the fault at index N of a kind, alone");
    let names: Vec<&str> = ScopedKind::ALL.into_iter().map(ScopedKind::name).collect();
    println!("kinds: {}", names.join(" "));
    ExitCode::FAILURE
}

/// The list of the kind named `name`, or the usage.
fn list(name: &str) -> Result<ScopedList, ExitCode> {
    let kind = ScopedKind::named(name).ok_or_else(usage)?;
    ScopedList::new(kind).map_err(|fault| {
        println!("the list of {name} could not be made: {fault:?}");
        ExitCode::FAILURE
    })
}

/// Every kind with its exact count.
fn counts() -> ExitCode {
    for kind in ScopedKind::ALL {
        match ScopedList::new(kind) {
            Ok(list) => println!("{:<24} {}", kind.name(), list.count()),
            Err(fault) => {
                println!("{:<24} the list could not be made: {fault:?}", kind.name());
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}

/// How many threads to run on: one for each the host offers.
fn threads() -> usize {
    std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get)
}

/// A seed from the clock: the nanoseconds since the epoch, cut to a word.
fn clock_seed() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    u64::try_from(nanos & u128::from(u64::MAX)).unwrap_or(0)
}

/// A count as a float, for a rate.
fn f64_of(count: u64) -> f64 {
    let low = u32::try_from(count & u64::from(u32::MAX)).unwrap_or(0);
    let high = u32::try_from(count >> 32).unwrap_or(0);
    f64::from(high) * 4_294_967_296.0 + f64::from(low)
}

/// Runs the kind named `name`.
fn run_kind(name: &str, seed: Option<u64>) -> ExitCode {
    let seed = seed.unwrap_or_else(clock_seed);
    println!("seed {seed}");
    let list = match list(name) {
        Ok(list) => list,
        Err(code) => return code,
    };
    let threads = threads();
    println!("kind {name}: {} faults, {threads} threads", list.count());
    let start = Instant::now();
    let Some(until) = start.checked_add(MEASURE) else {
        return ExitCode::FAILURE;
    };
    let measure = sweep(
        &list,
        Plan::Drawn { seed, until },
        seed,
        threads,
        &mut |_| {},
    );
    let took = start.elapsed().as_secs_f64();
    let rate = f64_of(measure.run) / took.max(f64::MIN_POSITIVE);
    println!(
        "measure: {} runs in {took:.2} s, {rate:.0} runs a second",
        measure.run
    );
    let plan = if list.kind().always_whole() || f64_of(list.count()) <= rate * DRAW.as_secs_f64() {
        Plan::Whole
    } else {
        let Some(until) = Instant::now().checked_add(DRAW) else {
            return ExitCode::FAILURE;
        };
        Plan::Drawn { seed, until }
    };
    let begun = Instant::now();
    let count = list.count();
    let report = sweep(&list, plan, seed, threads, &mut |done| {
        eprint!(
            "\r{name}: {done} of {count}, {:.0} s   ",
            begun.elapsed().as_secs_f64()
        );
        let _ = std::io::stderr().flush();
    });
    eprintln!();
    print_report(name, seed, &report, &list, begun.elapsed());
    if report.all_passed() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Prints what the run of a kind gives back.
fn print_report(name: &str, seed: u64, report: &ScopedReport, list: &ScopedList, took: Duration) {
    let how = match report.plan {
        Plan::Whole => "run whole".to_string(),
        Plan::Drawn { .. } => format!("drawn from seed {seed}"),
    };
    println!(
        "{name}: {how}; ran {} of {}; passed {}; did not pass {}; stopped at a fault of \
         the machine {}; took {:.1} s",
        report.run,
        report.count,
        report.passed,
        report.failed.len(),
        report.stopped.len(),
        took.as_secs_f64()
    );
    println!(
        "runs ended at a send that asked the end: {} of {}",
        report.ended, report.run
    );
    println!(
        "runs with a program shown at the fault's period: {} of {}",
        report.shown_at_fault, report.run
    );
    println!(
        "runs typed so the menu's mark is on exit when the fault lands, one in {}: {} of {}; \
         the mark on exit at the fault's period: {}; ended by exit short of the eight, rule \
         3 and claim 6 not judged: {}",
        sos_sim::trial::ON_EXIT_ONE_IN,
        report.on_exit.drawn,
        report.run,
        report.on_exit.at_fault,
        report.on_exit.ended_short
    );
    for (whose, slowest) in [
        ("the kernel's scope", report.kernel_slowest),
        ("the program", report.program_slowest),
    ] {
        match slowest {
            Some((back, index)) => println!(
                "most periods for {whose} to come back: {back}, by index {index}: {}",
                list.get(index)
                    .map_or_else(String::new, |fault| words::fault(&fault))
            ),
            None => println!("most periods for {whose} to come back: none was held to it"),
        }
    }
    println!("counted, not judged: the program's value at the end");
    for tally in &report.value {
        println!(
            "  {} | {} | first by index {}: {}",
            tally.count,
            tally.said,
            tally.first,
            list.get(tally.first)
                .map_or_else(String::new, |fault| words::fault(&fault))
        );
    }
    println!("counted, not judged: its round in the last two of the eight periods");
    for tally in &report.lately {
        println!(
            "  {} | {} | first by index {}: {}",
            tally.count,
            tally.said,
            tally.first,
            list.get(tally.first)
                .map_or_else(String::new, |fault| words::fault(&fault))
        );
    }
    println!("courses, by place: count | place | what the looks found and repair wrote");
    for (place, course, count) in &report.courses {
        println!("  {count} | {place} | {course}");
    }
    println!("did not pass: {}", report.failed.len());
    for failed in &report.failed {
        println!(
            "  index {} seed {seed}: {}; {}",
            failed.index,
            words::fault(&failed.fault),
            words::judged(failed.judged)
        );
    }
    for failed in report.failed.iter().take(SHOWN) {
        println!("  index {}, period by period:", failed.index);
        let typed = sos_sim::trial::typing_choosing(seed, failed.index, &failed.fault);
        if let Ok(run) = trial::run_typed(&failed.fault, &typed) {
            for (note, ours) in run.kernel.periods.iter().zip(&run.program) {
                println!("    {}", sos_sim::words::period(note));
                println!(
                    "      program: rounds [{}] -> [{}]",
                    rounds(&ours.record_start),
                    rounds(&ours.record_end)
                );
            }
            println!("    program's course: {}", words::program_course(&run));
        }
    }
    for (index, fault, stop) in &report.stopped {
        println!(
            "  stopped: index {index} seed {seed}: {}; {stop:?}",
            words::fault(fault)
        );
    }
}

/// Four round numbers, in words.
fn rounds(rounds: &[sos_types::program::Round; 4]) -> String {
    let each: Vec<String> = rounds.iter().map(|one| one.get().to_string()).collect();
    each.join(" ")
}

/// Runs the fault at `index` of the kind named `name` alone, typed as `seed` draws for it
/// or with nothing typed, and prints it whole.
fn one(name: &str, index: &str, seed: Option<u64>) -> ExitCode {
    let list = match list(name) {
        Ok(list) => list,
        Err(code) => return code,
    };
    let Ok(index) = index.parse::<u64>() else {
        return usage();
    };
    let Some(fault) = list.get(index) else {
        println!(
            "{name} has {} faults; there is no index {index}",
            list.count()
        );
        return ExitCode::FAILURE;
    };
    println!("{name} index {index}: {}", words::fault(&fault));
    let typed = seed.map_or_else(
        || Typed::none().choosing_first(),
        |seed| sos_sim::trial::typing_choosing(seed, index, &fault),
    );
    let run = match trial::run_typed(&fault, &typed) {
        Ok(run) => run,
        Err(stop) => {
            println!("the run stopped at a fault of the machine: {stop:?}");
            return ExitCode::FAILURE;
        }
    };
    let without = match trial::twin(&fault, &typed) {
        Ok(twin) => twin,
        Err(stop) => {
            println!("the run claim 2 holds it to stopped at a fault of the machine: {stop:?}");
            return ExitCode::FAILURE;
        }
    };
    let on_exit = seed.is_some_and(|seed| sos_sim::trial::on_exit_of(seed, index, &fault));
    if on_exit {
        println!("typed so the menu's mark is on exit when the fault lands");
    }
    let (judged, short) = judged(&run, &fault, without.as_ref(), on_exit);
    if short {
        println!("ended by exit short of the eight periods rule 3 and claim 6 need: not judged");
    }
    println!("{}", words::judged(judged));
    let (value, lately) = words::counted(count::count(&run, &sos_parts::program::COUNTER));
    println!("counted: the value at the end: {value}; the last two periods: {lately}");
    println!("kernel's course: {}", sos_sim::words::course(&run.kernel));
    println!("program's course: {}", words::program_course(&run));
    for (note, ours) in run.kernel.periods.iter().zip(&run.program) {
        println!("  {}", sos_sim::words::period(note));
        println!(
            "    program: rounds [{}] -> [{}]",
            rounds(&ours.record_start),
            rounds(&ours.record_end)
        );
    }
    match judged {
        sos_sim::scoped::judge::ScopedJudged::Pass { .. } => ExitCode::SUCCESS,
        sos_sim::scoped::judge::ScopedJudged::Fail { .. } => ExitCode::FAILURE,
    }
}
