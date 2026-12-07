//! The run of a whole kind of a system with a program, over several threads: every fault of
//! the list in order, or a draw from it by index until a time is up, as the run without a
//! program has it (`sweep`). `records/briefs/132`, item 5: how many were tried and passed,
//! the most periods any took to come back, the kernel's scope and the program each, for each
//! place each different course with how many faults gave it, every fault that did not pass,
//! whole; and the counts of decided 4 and 5, each different outcome with how many faults
//! gave it and the first, by index, that did.

use super::count::count;
use super::judge::{judge_fault, judge_fault_as_far, ScopedAsFar, ScopedJudged};
use super::kinds::ScopedList;
use super::note::ScopedRun;
use super::one::ScopedFault;
use super::{trial, words};
use crate::sweep::{OnExit, Plan};
use crate::{draw, Fault};
use sos_parts::program::COUNTER;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering as AtomicOrdering};
use std::thread;
use std::time::Duration;

/// A fault that did not pass, whole: its index in its kind's list, the fault, and what the
/// judge gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopedFailed {
    /// Its index in the list.
    pub index: u64,
    /// The fault.
    pub fault: ScopedFault,
    /// What the judge gave.
    pub judged: ScopedJudged,
}

/// One different outcome of what is counted: its words, how many faults gave it, and the
/// first by index that did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tally {
    /// What it was, in words.
    pub said: String,
    /// How many faults gave it.
    pub count: u64,
    /// The first that did, by index.
    pub first: u64,
}

/// What the run of a kind of a system with a program gives back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopedReport {
    /// The plan it ran by.
    pub plan: Plan,
    /// How many faults the list holds.
    pub count: u64,
    /// How many were run.
    pub run: u64,
    /// How many passed.
    pub passed: u64,
    /// The most periods any took for the kernel's scope to come back, with the index of the
    /// first, by index, that took that many.
    pub kernel_slowest: Option<(u64, u64)>,
    /// The most periods any took for the program to come back, where held to it.
    pub program_slowest: Option<(u64, u64)>,
    /// For each place, each different course of both scopes, with how many faults gave it.
    pub courses: Vec<(String, String, u64)>,
    /// Every fault that did not pass.
    pub failed: Vec<ScopedFailed>,
    /// Every fault whose run stopped at a fault of the machine's own, with its index.
    pub stopped: Vec<(u64, ScopedFault, Fault)>,
    /// How many runs ended at a send that asked the end.
    pub ended: u64,
    /// How many runs `S(r)` says a program is shown in at the fault's period
    /// (`state::program_shown_in`, `records/briefs/138`).
    pub shown_at_fault: u64,
    /// The share typed so that the menu's mark is on `exit` when the fault lands, as the
    /// runs without a program have it (`sweep::Report::on_exit`): typed with no choosing
    /// key first, so the counter is not chosen.
    pub on_exit: OnExit,
    /// The program's value at the end, each different outcome.
    pub value: Vec<Tally>,
    /// Its round in the last two of the eight, each different outcome.
    pub lately: Vec<Tally>,
}

impl ScopedReport {
    /// Whether every fault run passed: none did not pass, and none stopped at a fault of the
    /// machine.
    pub fn all_passed(&self) -> bool {
        self.failed.is_empty() && self.stopped.is_empty()
    }
}

/// What the run of `fault`, `run`, with `without`, its twin, is judged, and whether it ended
/// short of the eight periods rule 3 and claim 6 need and was let pass for it: as the runs
/// without a program are (`sweep::judged`), in the share typed so that the menu's mark is on
/// `exit`, `on_exit`, alone.
pub fn judged(
    run: &ScopedRun,
    fault: &ScopedFault,
    without: Option<&ScopedRun>,
    on_exit: bool,
) -> (ScopedJudged, bool) {
    match judge_fault_as_far(run, fault, without) {
        ScopedAsFar::Judged(judged) => (judged, false),
        ScopedAsFar::NotJudged { .. } if on_exit => (
            ScopedJudged::Pass {
                kernel: None,
                program: None,
            },
            true,
        ),
        ScopedAsFar::NotJudged { .. } => (judge_fault(run, fault, without), false),
    }
}

/// What one thread has gathered.
#[derive(Default)]
struct Part {
    run: u64,
    passed: u64,
    kernel_slowest: Option<(u64, u64)>,
    program_slowest: Option<(u64, u64)>,
    courses: HashMap<(String, String), u64>,
    failed: Vec<ScopedFailed>,
    stopped: Vec<(u64, ScopedFault, Fault)>,
    ended: u64,
    shown_at_fault: u64,
    on_exit: OnExit,
    value: HashMap<String, (u64, u64)>,
    lately: HashMap<String, (u64, u64)>,
}

/// The slower of two, the first by index where they took as many.
fn slower(kept: Option<(u64, u64)>, other: Option<(u64, u64)>) -> Option<(u64, u64)> {
    match (kept, other) {
        (None, other) => other,
        (kept, None) => kept,
        (Some((most, at)), Some((back, index))) => {
            if back > most || (back == most && index < at) {
                other
            } else {
                kept
            }
        }
    }
}

/// Counts one outcome `said` of the fault at `index`.
fn tally(seen: &mut HashMap<String, (u64, u64)>, said: String, index: u64) {
    let kept = seen.entry(said).or_insert((0, index));
    kept.0 = kept.0.saturating_add(1);
    kept.1 = kept.1.min(index);
}

impl Part {
    /// Runs and judges the fault at `index`, typed as `typing` draws for it, and adds what
    /// it gave.
    fn add(&mut self, index: u64, fault: ScopedFault, typing: u64) {
        self.run = self.run.saturating_add(1);
        let typed = crate::trial::typing_choosing(typing, index, &fault);
        let run = match trial::run_typed(&fault, &typed) {
            Ok(run) => run,
            Err(stop) => {
                self.stopped.push((index, fault, stop));
                return;
            }
        };
        let without = match trial::twin(&fault, &typed) {
            Ok(twin) => twin,
            Err(stop) => {
                self.stopped.push((index, fault, stop));
                return;
            }
        };
        if run.kernel.ended_at_a_send() {
            self.ended = self.ended.saturating_add(1);
        }
        if crate::state::program_shown_in(&run.kernel.periods, run.kernel.fault_period) {
            self.shown_at_fault = self.shown_at_fault.saturating_add(1);
        }
        let course = format!(
            "kernel: {}; program: {}",
            crate::words::course(&run.kernel),
            words::program_course(&run)
        );
        let seen = self
            .courses
            .entry((words::lands(&fault), course))
            .or_insert(0);
        *seen = seen.saturating_add(1);
        let (value, lately) = words::counted(count(&run, &COUNTER));
        tally(&mut self.value, value, index);
        tally(&mut self.lately, lately, index);
        let on_exit = crate::trial::on_exit_of(typing, index, &fault);
        if on_exit {
            self.on_exit.drawn = self.on_exit.drawn.saturating_add(1);
            if crate::state::exit_marked_in(&run.kernel.periods, run.kernel.fault_period) {
                self.on_exit.at_fault = self.on_exit.at_fault.saturating_add(1);
            }
        }
        let (judged, short) = judged(&run, &fault, without.as_ref(), on_exit);
        if short {
            self.on_exit.ended_short = self.on_exit.ended_short.saturating_add(1);
        }
        match judged {
            ScopedJudged::Pass { kernel, program } => {
                self.passed = self.passed.saturating_add(1);
                self.kernel_slowest = slower(self.kernel_slowest, kernel.map(|back| (back, index)));
                self.program_slowest =
                    slower(self.program_slowest, program.map(|back| (back, index)));
            }
            judged @ ScopedJudged::Fail { .. } => self.failed.push(ScopedFailed {
                index,
                fault,
                judged,
            }),
        }
    }

    /// This part with `other` added in.
    fn join(mut self, other: Part) -> Part {
        self.run = self.run.saturating_add(other.run);
        self.passed = self.passed.saturating_add(other.passed);
        self.kernel_slowest = slower(self.kernel_slowest, other.kernel_slowest);
        self.program_slowest = slower(self.program_slowest, other.program_slowest);
        for (key, count) in other.courses {
            let seen = self.courses.entry(key).or_insert(0);
            *seen = seen.saturating_add(count);
        }
        for (mine, theirs) in [
            (&mut self.value, other.value),
            (&mut self.lately, other.lately),
        ] {
            for (said, (count, first)) in theirs {
                let kept = mine.entry(said).or_insert((0, first));
                kept.0 = kept.0.saturating_add(count);
                kept.1 = kept.1.min(first);
            }
        }
        self.failed.extend(other.failed);
        self.stopped.extend(other.stopped);
        self.ended = self.ended.saturating_add(other.ended);
        self.shown_at_fault = self.shown_at_fault.saturating_add(other.shown_at_fault);
        self.on_exit = self.on_exit.join(other.on_exit);
        self
    }
}

/// How often the calling thread tells `progress` how many have run.
const EVERY: Duration = Duration::from_millis(500);

/// The different outcomes, in order of their words.
fn outcomes(seen: HashMap<String, (u64, u64)>) -> Vec<Tally> {
    let mut all: Vec<Tally> = seen
        .into_iter()
        .map(|(said, (count, first))| Tally { said, count, first })
        .collect();
    all.sort_by(|a, b| a.said.cmp(&b.said));
    all
}

/// Runs the faults of `list` that `plan` names over `threads` threads, each typed as
/// `typing` draws for its index, telling `progress` how many have run, now and then.
pub fn sweep(
    list: &ScopedList,
    plan: Plan,
    typing: u64,
    threads: usize,
    progress: &mut dyn FnMut(u64),
) -> ScopedReport {
    let next = AtomicU64::new(0);
    let done = AtomicU64::new(0);
    let running = AtomicUsize::new(threads.max(1));
    let count = list.count();
    let work = || {
        let mut part = Part::default();
        loop {
            let n = next.fetch_add(1, AtomicOrdering::Relaxed);
            let index = match plan {
                Plan::Whole if n < count => Some(n),
                Plan::Whole => None,
                Plan::Drawn { seed, until } if std::time::Instant::now() < until => {
                    draw::index(seed, n, count)
                }
                Plan::Drawn { .. } => None,
            };
            let Some((index, fault)) =
                index.and_then(|index| list.get(index).map(|one| (index, one)))
            else {
                break;
            };
            part.add(index, fault, typing);
            done.fetch_add(1, AtomicOrdering::Relaxed);
        }
        running.fetch_sub(1, AtomicOrdering::Release);
        part
    };
    let part = thread::scope(|scope| {
        let handles: Vec<_> = (0..threads.max(1)).map(|_| scope.spawn(work)).collect();
        while running.load(AtomicOrdering::Acquire) > 0 {
            progress(done.load(AtomicOrdering::Relaxed));
            thread::park_timeout(EVERY);
        }
        handles
            .into_iter()
            .filter_map(|handle| handle.join().ok())
            .fold(Part::default(), Part::join)
    });
    progress(part.run);
    let mut courses: Vec<(String, String, u64)> = part
        .courses
        .into_iter()
        .map(|((place, course), count)| (place, course, count))
        .collect();
    courses.sort();
    let mut failed = part.failed;
    failed.sort_by_key(|one| one.index);
    let mut stopped = part.stopped;
    stopped.sort_by_key(|one| one.0);
    ScopedReport {
        plan,
        count,
        run: part.run,
        passed: part.passed,
        kernel_slowest: part.kernel_slowest,
        program_slowest: part.program_slowest,
        courses,
        failed,
        stopped,
        ended: part.ended,
        shown_at_fault: part.shown_at_fault,
        on_exit: part.on_exit,
        value: outcomes(part.value),
        lately: outcomes(part.lately),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::judge::{judge_as_far, AsFar};
    use crate::scoped::kinds::ScopedKind;

    /// `records/briefs/144`, "What to build", 3: the counter's runs have the share typed so
    /// that the menu's mark is on `exit` when the fault lands, as the runs without a program
    /// do. One of it that `exit` ends short of the eight periods rule 3 and claim 6 need,
    /// every other rule and claim judged, passes and is counted; one of it that does not is
    /// counted with the menu marked on `exit` at its fault's period.
    #[test]
    fn a_counter_s_run_of_the_share_on_exit_ended_short_passes_and_is_counted() {
        let list = ScopedList::new(ScopedKind::ProgramEndsEarly).unwrap();
        let short = |index: u64| {
            let fault = list.get(index).unwrap();
            let typed = crate::trial::typing_choosing(7, index, &fault);
            let run = trial::run_typed(&fault, &typed).unwrap();
            let marked = crate::state::exit_marked_in(&run.kernel.periods, run.kernel.fault_period);
            let short = matches!(
                judge_as_far(&run.kernel, fault.judging()),
                AsFar::NotJudged { .. }
            );
            (marked, short)
        };
        let share = (0..list.count())
            .filter(|index| crate::trial::on_exit_of(7, *index, &list.get(*index).unwrap()));
        let mut ended = None;
        let mut whole = None;
        for index in share {
            match short(index) {
                (_, true) if ended.is_none() => ended = Some(index),
                (true, false) if whole.is_none() => whole = Some(index),
                _ => {}
            }
            if ended.is_some() && whole.is_some() {
                break;
            }
        }
        let (ended, whole) = (ended.unwrap(), whole.unwrap());
        let mut part = Part::default();
        part.add(ended, list.get(ended).unwrap(), 7);
        assert_eq!(
            (part.run, part.passed),
            (1, 1),
            "{ended}: {:?}",
            part.failed
        );
        assert_eq!(part.on_exit.drawn, 1);
        assert_eq!(part.on_exit.ended_short, 1);
        part.add(whole, list.get(whole).unwrap(), 7);
        assert_eq!(
            (part.run, part.passed),
            (2, 2),
            "{whole}: {:?}",
            part.failed
        );
        assert_eq!(part.on_exit.drawn, 2);
        assert_eq!(part.on_exit.at_fault, 2 - u64::from(!short(ended).0));
        assert_eq!(part.on_exit.ended_short, 1);
        // A run not of the share is counted in none of it.
        let other = (0..)
            .find(|index| !crate::trial::on_exit(7, *index))
            .unwrap();
        part.add(other, list.get(other).unwrap(), 7);
        assert_eq!(part.on_exit.drawn, 2);
    }

    /// `records/briefs/144`, "What to build", 3, as `faults-counter stored 144` found it: a
    /// run of the share, its fault in period 1, chose `exit` in period 8 and then the
    /// counter, which `S(r)` shows only in period 9, where the run ended at its send. That
    /// period, cut at its send, records nothing and is not one of the eight claim 6 looks
    /// over: the run has seven whole, is said short, and passes, counted so.
    #[test]
    fn a_run_of_the_share_ended_at_its_send_in_the_eighth_period_is_short_of_claim_6() {
        let list = ScopedList::new(ScopedKind::named("stored").unwrap()).unwrap();
        let index = 20_458_683;
        assert!(crate::trial::on_exit_of(
            144,
            index,
            &list.get(index).unwrap()
        ));
        let mut part = Part::default();
        part.add(index, list.get(index).unwrap(), 144);
        assert_eq!(
            (part.run, part.passed),
            (1, 1),
            "{index}: {:?}",
            part.failed
        );
        assert_eq!(part.on_exit.ended_short, 1);
    }

    /// `records/briefs/144`, "What to build", 3, as `faults-counter program-step-code 144`
    /// found it: a fault that lands in the step, or in the doing past its fill, lands only
    /// where the counter is shown, so its run is never of the share whose mark is on `exit`,
    /// which never chooses the counter. Index 9 is drawn into the share by the seed, and is
    /// typed and judged as every run not of it: it passes, and the share counts none.
    #[test]
    fn a_fault_that_lands_in_the_step_is_never_of_the_share_on_exit() {
        for (kind, index) in [("program-step-code", 9), ("program-stage", 9)] {
            let list = ScopedList::new(ScopedKind::named(kind).unwrap()).unwrap();
            assert!(crate::trial::on_exit(144, index), "{kind}");
            let mut part = Part::default();
            part.add(index, list.get(index).unwrap(), 144);
            assert_eq!(
                (part.run, part.passed),
                (1, 1),
                "{kind} {index}: {:?}",
                part.failed
            );
            assert_eq!(part.on_exit.drawn, 0, "{kind}");
        }
    }
}
