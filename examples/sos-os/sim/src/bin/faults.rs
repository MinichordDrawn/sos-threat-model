//! The run of every single fault: `cargo run --release -p sos-sim --bin faults`.
//! `simulator.md`, "What is run" and "How a run is judged".
//!
//! - With no argument it prints every kind with its exact count, and runs nothing.
//! - With a kind's name, and a seed or none, it prints the seed first, measures how many
//!   of the kind's faults run in a second, runs the kind whole if that takes about a
//!   minute or less, and otherwise draws from it by index for about a minute; then it
//!   prints what the run of the kind gives back. With no seed it takes one from the clock.
//!   The seed also draws what is typed in each period of each fault's run
//!   (`records/briefs/104`, decided 5), by the fault's index.
//! - With a kind's name, `index` and a number, and a seed or none, it runs that one fault
//!   and prints it whole, period by period, typed as that seed draws for it, or with
//!   nothing typed where no seed is given.
//! - It exits with failure where a fault run did not pass or stopped at a fault of the
//!   machine, and with success only where every fault run passed
//!   (`records/briefs/108-handback.md`, part 2).
//!
//! What the seed draws for a fault's run has no end key, and never the key that moves the
//! menu's mark down; the end key is typed alone in every period from the one after the
//! eight that follow the fault's (`trial::typing`): a run that the end ends, ends after
//! those eight. It prints how many runs a program was shown in at the fault's period, by
//! what `S(r)` says is shown (`records/briefs/138`).
//!
//! But one run in eight, drawn by the seed and the fault's index (`trial::on_exit`), is
//! typed so that the menu's mark is on `exit` when its fault lands: the key down first in
//! period 1, and through the fault's period no key up and no choosing key. After it a
//! choosing key drawn may choose `exit` and end the run before the eight; such a run of the
//! share, every other rule judged and passed, passes with rule 3 not judged, and is counted
//! (`sweep::judged`, `records/briefs/144`, "What to build", 3). It prints the share, how
//! many of it `S(r)` says the mark is on `exit` in at the fault's period, and how many ended
//! short.

use sos_sim::judge::Judged;
use sos_sim::kinds::{FaultKind, List};
use sos_sim::sweep::{self, sweep, Plan, Report};
use sos_sim::{trial, words, Typed};

use std::io::Write as _;
use std::process::ExitCode;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// About how long a kind may run: whole if it fits, drawn for this long if not.
const MINUTE: Duration = Duration::from_secs(60);

/// How long the measure runs before the plan is chosen.
const MEASURE: Duration = Duration::from_secs(3);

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
    println!("faults                 every kind with its count");
    println!("faults KIND [SEED]     run a kind: whole, or drawn from SEED or the clock");
    println!("faults KIND index N [SEED]  run the fault at index N of a kind, alone, typed as");
    println!("                       SEED draws for it, or with nothing typed");
    let names: Vec<&str> = FaultKind::ALL.into_iter().map(FaultKind::name).collect();
    println!("kinds: {}", names.join(" "));
    ExitCode::FAILURE
}

/// The list of the kind named `name`, or the usage.
fn list(name: &str) -> Result<List, ExitCode> {
    let kind = FaultKind::named(name).ok_or_else(usage)?;
    List::new(kind).map_err(|fault| {
        println!("the list of {name} could not be made: {fault:?}");
        ExitCode::FAILURE
    })
}

/// Every kind with its exact count.
fn counts() -> ExitCode {
    for kind in FaultKind::ALL {
        match List::new(kind) {
            Ok(list) => println!("{:<18} {}", kind.name(), list.count()),
            Err(fault) => {
                println!("{:<18} the list could not be made: {fault:?}", kind.name());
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
        println!("the clock cannot count to the end of the measure");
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
    let whole = f64_of(list.count()) <= rate * MINUTE.as_secs_f64();
    let plan = if whole {
        Plan::Whole
    } else {
        let Some(until) = Instant::now().checked_add(MINUTE) else {
            println!("the clock cannot count to the end of the draw");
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

/// A count as a float, for a rate.
fn f64_of(count: u64) -> f64 {
    let low = u32::try_from(count & u64::from(u32::MAX)).unwrap_or(0);
    let high = u32::try_from(count >> 32).unwrap_or(0);
    f64::from(high) * 4_294_967_296.0 + f64::from(low)
}

/// Prints what the run of a kind gives back.
fn print_report(name: &str, seed: u64, report: &Report, list: &List, took: Duration) {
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
        "owners that did wrong in the entry their change landed in: {}; of them, not entered \
         at a later entry: {}",
        report.did_wrong, report.then_not_entered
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
         3 not judged: {}",
        trial::ON_EXIT_ONE_IN,
        report.on_exit.drawn,
        report.run,
        report.on_exit.at_fault,
        report.on_exit.ended_short
    );
    match &report.slowest {
        Some((back, index, fault)) => println!(
            "most periods to come back: {back}, by index {index}: {}",
            words::fault(fault)
        ),
        None => println!("most periods to come back: none was judged to come back"),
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
            judged(failed.judged)
        );
    }
    for failed in report.failed.iter().take(SHOWN) {
        println!("  index {}, period by period:", failed.index);
        if let Some(fault) = list.get(failed.index) {
            let typed = trial::typing(seed, failed.index, fault.clean);
            if let Ok(run) = trial::run_typed(&fault, &typed) {
                for note in &run.periods {
                    println!("    {}", words::period(note));
                }
            }
        }
    }
    for (index, fault, stop) in &report.stopped {
        println!(
            "  stopped: index {index} seed {seed}: {}; {stop:?}",
            words::fault(fault)
        );
    }
}

/// How many failed runs are shown period by period; every one is listed whole above, and
/// any can be run alone by its index.
const SHOWN: usize = 20;

/// A judgement in words.
fn judged(judged: Judged) -> String {
    match judged {
        Judged::Pass { back: Some(back) } => format!("passes, back in {back}"),
        Judged::Pass { back: None } => "passes, no work as the page says".to_string(),
        Judged::Fail { rule, period } => format!("fails {rule:?} in period {}", period.get()),
    }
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
    let typed = seed.map_or_else(Typed::none, |seed| trial::typing(seed, index, fault.clean));
    let on_exit = seed.is_some_and(|seed| trial::on_exit(seed, index));
    if on_exit {
        println!("typed so the menu's mark is on exit when the fault lands");
    }
    match trial::run_typed(&fault, &typed) {
        Ok(run) => {
            let (judgement, short) = sweep::judged(&run, &fault, on_exit);
            if short {
                println!("ended by exit short of the eight periods rule 3 needs: not judged");
            }
            println!("{}", judged(judgement));
            if let Some(piece) = run.wrong_in() {
                println!(
                    "did wrong inside {}; then not entered at a later entry: {}",
                    words::piece(piece),
                    run.not_entered_after_wrong()
                );
            }
            println!("course: {}", words::course(&run));
            for note in &run.periods {
                println!("  {}", words::period(note));
            }
            match judgement {
                Judged::Pass { .. } => ExitCode::SUCCESS,
                Judged::Fail { .. } => ExitCode::FAILURE,
            }
        }
        Err(stop) => {
            println!("the run stopped at a fault of the machine: {stop:?}");
            ExitCode::FAILURE
        }
    }
}
