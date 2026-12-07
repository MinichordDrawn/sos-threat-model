//! The run of a whole kind, over several threads: every fault of the list in order, or a
//! draw from it by index until a time is up. `simulator.md`, "How a run is judged": how
//! many were tried, the most periods any took to come back, for each place each different
//! thing the looks found and repair wrote with how many faults gave it, and every fault
//! that did not pass, whole. And how many had an owner that did wrong in the entry its
//! change landed in, and of those how many were then not entered. Each fault's run has
//! what is typed in each of its periods drawn by the run's typing seed and the fault's
//! index, `trial::typing`, so any fault can be run again alone, typed as it was.

use crate::judge::{judge, judge_as_far, AsFar, Judged};
use crate::kinds::List;
use crate::note::Run;
use crate::one::OneFault;
use crate::{draw, trial, words, Fault};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering as AtomicOrdering};
use std::thread;
use std::time::{Duration, Instant};

/// Which faults of a list are run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    /// Every one, in order.
    Whole,
    /// Faults drawn by index from `seed`, until `until`.
    Drawn {
        /// The seed.
        seed: u64,
        /// When to stop drawing.
        until: Instant,
    },
}

/// A fault that did not pass, whole: its index in its kind's list, the fault, and what the
/// judge gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failed {
    /// Its index in the list.
    pub index: u64,
    /// The fault.
    pub fault: OneFault,
    /// What the judge gave.
    pub judged: Judged,
}

/// What the run of a kind gives back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// The plan it ran by.
    pub plan: Plan,
    /// How many faults the list holds.
    pub count: u64,
    /// How many were run.
    pub run: u64,
    /// How many passed.
    pub passed: u64,
    /// The most periods any took to come back, with the index and the fault of one that
    /// took that many.
    pub slowest: Option<(u64, u64, OneFault)>,
    /// For each place, each different course the looks found and repair wrote, in words,
    /// with how many faults gave it, in order of place and course.
    pub courses: Vec<(String, String, u64)>,
    /// Every fault that did not pass.
    pub failed: Vec<Failed>,
    /// Every fault whose run stopped at a fault of the machine's own, with its index.
    pub stopped: Vec<(u64, OneFault, Fault)>,
    /// How many faults had an owner that did wrong in the entry its change landed in.
    pub did_wrong: u64,
    /// How many of those had the owner then not entered, at a later entry of the run.
    pub then_not_entered: u64,
    /// How many runs ended at a send that asked the end, before the last period they were
    /// given or in it (`records/briefs/114`).
    pub ended: u64,
    /// How many runs `S(r)` says a program is shown in at the fault's period
    /// (`state::program_shown_in`, `records/briefs/138`).
    pub shown_at_fault: u64,
    /// The share typed so that the menu's mark is on `exit` when the fault lands, one run
    /// in [`trial::ON_EXIT_ONE_IN`] (`trial::on_exit`, `records/briefs/144`, "What to
    /// build", 3): how many runs were drawn into it, how many `S(r)` says the menu with
    /// its mark on `exit` in at the fault's period, and how many ended, by `exit` chosen,
    /// before the eight periods after the fault's that rule 3 needs, every other rule judged
    /// and passed: allowed for in the share, and in no other run.
    pub on_exit: OnExit,
}

/// What the share of runs typed so that the menu's mark is on `exit` gave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OnExit {
    /// How many runs were drawn into the share.
    pub drawn: u64,
    /// How many `S(r)` says the menu with its mark on `exit` in at the fault's period.
    pub at_fault: u64,
    /// How many ended before the eight periods rule 3 needs, every other rule passed.
    pub ended_short: u64,
}

impl OnExit {
    /// This with `other` added in.
    pub fn join(self, other: OnExit) -> OnExit {
        OnExit {
            drawn: self.drawn.saturating_add(other.drawn),
            at_fault: self.at_fault.saturating_add(other.at_fault),
            ended_short: self.ended_short.saturating_add(other.ended_short),
        }
    }
}

impl Report {
    /// Whether every fault run passed: none did not pass, and none stopped at a fault of the
    /// machine. The program exits with failure where this is not so.
    pub fn all_passed(&self) -> bool {
        self.failed.is_empty() && self.stopped.is_empty()
    }
}

/// What the run of `fault`, `run`, is judged, and whether it ended short of the eight
/// periods rule 3 needs and was let pass for it. By the judge; but in a run of the share
/// typed so that the menu's mark is on `exit` when the fault lands, `on_exit`, one that
/// `exit`, chosen by a key drawn after the fault's period, ended short of the eight, every
/// other rule judged and passed, passes with no count of periods to come back: rule 3 is not
/// judged of it (`records/briefs/144`, "What to build", 3). In no other run is that let
/// pass.
pub fn judged(run: &Run, fault: &OneFault, on_exit: bool) -> (Judged, bool) {
    match judge_as_far(run, fault.judging()) {
        AsFar::Judged(judged) => (judged, false),
        AsFar::NotJudged { .. } if on_exit => (Judged::Pass { back: None }, true),
        AsFar::NotJudged { .. } => (judge(run, fault.judging()), false),
    }
}

/// What one thread has gathered, to be added to the others'.
#[derive(Default)]
struct Part {
    run: u64,
    passed: u64,
    slowest: Option<(u64, u64, OneFault)>,
    courses: HashMap<(String, String), u64>,
    failed: Vec<Failed>,
    stopped: Vec<(u64, OneFault, Fault)>,
    did_wrong: u64,
    then_not_entered: u64,
    ended: u64,
    shown_at_fault: u64,
    on_exit: OnExit,
}

impl Part {
    /// Runs and judges the fault at `index`, typed as `typing` draws for it, and adds what
    /// it gave.
    fn add(&mut self, index: u64, fault: OneFault, typing: u64) {
        self.run = self.run.saturating_add(1);
        let typed = trial::typing(typing, index, fault.clean);
        let run = match trial::run_typed(&fault, &typed) {
            Ok(run) => run,
            Err(stop) => {
                self.stopped.push((index, fault, stop));
                return;
            }
        };
        if run.wrong_in().is_some() {
            self.did_wrong = self.did_wrong.saturating_add(1);
        }
        if run.ended_at_a_send() {
            self.ended = self.ended.saturating_add(1);
        }
        if crate::state::program_shown_in(&run.periods, run.fault_period) {
            self.shown_at_fault = self.shown_at_fault.saturating_add(1);
        }
        if run.not_entered_after_wrong() {
            self.then_not_entered = self.then_not_entered.saturating_add(1);
        }
        let key = (words::lands(&fault), words::course(&run));
        let seen = self.courses.entry(key).or_insert(0);
        *seen = seen.saturating_add(1);
        let on_exit = trial::on_exit(typing, index);
        if on_exit {
            self.on_exit.drawn = self.on_exit.drawn.saturating_add(1);
            if crate::state::exit_marked_in(&run.periods, run.fault_period) {
                self.on_exit.at_fault = self.on_exit.at_fault.saturating_add(1);
            }
        }
        let (judged, short) = judged(&run, &fault, on_exit);
        if short {
            self.on_exit.ended_short = self.on_exit.ended_short.saturating_add(1);
        }
        match judged {
            Judged::Pass { back } => {
                self.passed = self.passed.saturating_add(1);
                let slower = match (&self.slowest, back) {
                    (_, None) => false,
                    (None, Some(_)) => true,
                    (Some((most, at, _)), Some(back)) => {
                        back > *most || (back == *most && index < *at)
                    }
                };
                if let (true, Some(back)) = (slower, back) {
                    self.slowest = Some((back, index, fault));
                }
            }
            judged @ Judged::Fail { .. } => self.failed.push(Failed {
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
        let keep_other = match (&self.slowest, &other.slowest) {
            (_, None) => false,
            (None, Some(_)) => true,
            (Some((most, at, _)), Some((back, index, _))) => {
                back > most || (back == most && index < at)
            }
        };
        if keep_other {
            self.slowest = other.slowest;
        }
        for (key, count) in other.courses {
            let seen = self.courses.entry(key).or_insert(0);
            *seen = seen.saturating_add(count);
        }
        self.failed.extend(other.failed);
        self.stopped.extend(other.stopped);
        self.did_wrong = self.did_wrong.saturating_add(other.did_wrong);
        self.ended = self.ended.saturating_add(other.ended);
        self.shown_at_fault = self.shown_at_fault.saturating_add(other.shown_at_fault);
        self.then_not_entered = self.then_not_entered.saturating_add(other.then_not_entered);
        self.on_exit = self.on_exit.join(other.on_exit);
        self
    }
}

/// How often the calling thread tells `progress` how many have run.
const EVERY: Duration = Duration::from_millis(500);

/// Runs the faults of `list` that `plan` names over `threads` threads, each typed as
/// `typing` draws for its index, telling `progress` how many have run, now and then, from
/// the thread that called it. Each thread takes the next number from one shared count: the
/// next index in order, or the next draw.
pub fn sweep(
    list: &List,
    plan: Plan,
    typing: u64,
    threads: usize,
    progress: &mut dyn FnMut(u64),
) -> Report {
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
                Plan::Drawn { seed, until } if Instant::now() < until => {
                    draw::index(seed, n, count)
                }
                Plan::Drawn { .. } => None,
            };
            let Some(fault) = index.and_then(|index| list.get(index).map(|one| (index, one)))
            else {
                break;
            };
            part.add(fault.0, fault.1, typing);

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
    Report {
        plan,
        count,
        run: part.run,
        passed: part.passed,
        slowest: part.slowest,
        courses,
        failed,
        stopped,
        did_wrong: part.did_wrong,
        ended: part.ended,
        shown_at_fault: part.shown_at_fault,
        then_not_entered: part.then_not_entered,
        on_exit: part.on_exit,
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
    use crate::kinds::FaultKind;
    use crate::trial::run;

    #[test]
    fn the_run_of_a_small_kind_runs_every_fault_once_and_adds_up() {
        let list = List::new(FaultKind::EndsEarly).unwrap();
        let mut seen = 0;
        let report = sweep(&list, Plan::Whole, 104, 4, &mut |done| seen = done);
        // Three clean counts of seventy-one writes and the send's rows, which are twelve in
        // period 1 and thirteen in periods 2 and 3 with the menu's four rows
        // (`records/briefs/150`, decided 6).
        assert_eq!(report.count, 251);
        assert_eq!(report.run, 251);
        assert_eq!(seen, 251);
        let failed = u64::try_from(report.failed.len()).unwrap();
        let stopped = u64::try_from(report.stopped.len()).unwrap();
        assert_eq!(report.passed + failed + stopped, report.run);
        let courses: u64 = report.courses.iter().map(|(_, _, count)| count).sum();
        assert_eq!(courses, report.run - stopped);
        let mut alone = 0;
        let mut most = 0;
        let mut ended = 0;
        let mut shown = 0;
        for index in 0..list.count() {
            let fault = list.get(index).unwrap();
            if let Judged::Pass { back: Some(back) } = judge(&run(&fault).unwrap(), fault.judging())
            {
                alone += 1;
                most = most.max(back);
            }
            let typed = trial::typing(104, index, fault.clean);
            let typed_run = trial::run_typed(&fault, &typed).unwrap();
            ended += u64::from(typed_run.ended_at_a_send());
            shown += u64::from(crate::state::program_shown_in(
                &typed_run.periods,
                typed_run.fault_period,
            ));
        }
        assert_eq!(report.passed, alone);
        // The end typed alone from the period after the eight ends most runs.
        assert_eq!(report.ended, ended);
        assert_eq!(report.shown_at_fault, shown);
        assert!(report.ended > report.run / 2);
        let (back, index, fault) = report.slowest.unwrap();
        assert_eq!(back, most);
        assert_eq!(list.get(index), Some(fault));
    }

    /// `records/briefs/144`, "What to build", 3: the share of runs typed so that the menu's
    /// mark is on `exit` when the fault lands is counted, with how many `S(r)` says so of at
    /// the fault's period, and how many ended by `exit` before rule 3 could be judged, every
    /// other rule judged; those pass, and the kind passes whole.
    #[test]
    fn the_share_with_the_mark_on_exit_is_counted_and_a_run_of_it_ended_short_passes() {
        use crate::judge::{judge_as_far, AsFar, Rule};
        use sos_parts::kernel_part::KernelShown;
        use sos_parts::menu::{Choice, Shown};
        let exit: KernelShown = Shown::Menu(Choice::Exit);
        let list = List::new(FaultKind::EndsEarly).unwrap();
        let report = sweep(&list, Plan::Whole, 104, 4, &mut |_| {});
        let mut hand = OnExit::default();
        for index in 0..list.count() {
            if !trial::on_exit(104, index) {
                continue;
            }
            let fault = list.get(index).unwrap();
            let run = trial::run_typed(&fault, &trial::typing(104, index, fault.clean)).unwrap();
            hand.drawn += 1;
            let at = usize::try_from(run.fault_period.get() - 1).unwrap();
            hand.at_fault += u64::from(crate::state::shown_in(&run.periods)[at] == Some(exit));
            if let AsFar::NotJudged { rule, .. } = judge_as_far(&run, fault.judging()) {
                assert_eq!(rule, Rule::ComesBack);
                hand.ended_short += 1;
            }
        }
        assert_eq!(report.on_exit, hand);
        assert!(hand.drawn > 15 && hand.at_fault > 10, "{hand:?}");
        assert!(report.all_passed(), "{:?}", report.failed);
        // A run of the share that ends by `exit` short of the eight passes, and is counted.
        let (index, fault) = (0..)
            .map(|index| (index, list.get(index % list.count()).unwrap()))
            .find(|(index, fault)| {
                trial::on_exit(7, *index) && {
                    let typed = trial::typing(7, *index, fault.clean);
                    let run = trial::run_typed(fault, &typed).unwrap();
                    matches!(judge_as_far(&run, fault.judging()), AsFar::NotJudged { .. })
                }
            })
            .unwrap();
        let mut part = Part::default();
        part.add(index, fault, 7);
        assert_eq!((part.run, part.passed), (1, 1), "{index}");
        assert_eq!(part.on_exit.ended_short, 1, "{index}");
    }

    #[test]
    fn the_run_counts_the_owners_that_did_wrong_and_of_them_those_then_not_entered() {
        use crate::one::{Answers, Before, Clean, Code, Lie, Look, What, WrongLook};
        use core::num::NonZeroU8;
        use sos_parts::fixed::Kind;
        // The coordinator doing wrong at its first look is not entered at its second; at
        // its second look its code is put back before its next entry. An ending early is
        // no owner doing wrong.
        let wrong_at = |look| OneFault {
            clean: Clean::One,
            what: What::WrongCoordinator {
                code: Code::new(Kind::Code, 0, NonZeroU8::new(1).unwrap()).unwrap(),
                look: WrongLook {
                    look,
                    answers: Answers {
                        each: [Lie::Clear; 4],
                    },
                    before: Before::all().next().unwrap(),
                },
            },
        };
        let ends_early = List::new(FaultKind::EndsEarly).unwrap().get(0).unwrap();
        let mut part = Part::default();
        part.add(0, wrong_at(Look::First), 104);
        part.add(1, wrong_at(Look::Second), 104);
        part.add(2, ends_early, 104);
        assert_eq!((part.run, part.did_wrong, part.then_not_entered), (3, 2, 1));
        let joined = Part::default().join(part);
        assert_eq!((joined.did_wrong, joined.then_not_entered), (2, 1));
    }

    /// `records/briefs/108-handback.md`, part 2: the program exited with success whatever it
    /// found. A report passes all only where no fault did not pass and none stopped.
    #[test]
    fn a_report_passes_all_only_where_no_fault_did_not_pass_or_stopped() {
        let list = List::new(FaultKind::Stops).unwrap();
        let report = sweep(&list, Plan::Whole, 104, 4, &mut |_| {});
        assert!(report.failed.is_empty() && report.stopped.is_empty());
        assert!(report.all_passed());
        let fault = list.get(0).unwrap();
        let mut failed = report.clone();
        failed.failed.push(Failed {
            index: 0,
            fault: fault.clone(),
            judged: Judged::Fail {
                rule: crate::judge::Rule::NothingFalse,
                period: sos_types::Tick::new(1),
            },
        });
        assert!(!failed.all_passed());
        let mut stopped = report;
        stopped.stopped.push((0, fault, Fault::Count));
        assert!(!stopped.all_passed());
    }

    #[test]
    fn a_kind_whose_time_is_up_before_it_starts_runs_nothing() {
        let list = List::new(FaultKind::Stops).unwrap();
        let plan = Plan::Drawn {
            seed: 1,
            until: Instant::now(),
        };
        let report = sweep(&list, plan, 104, 2, &mut |_| {});
        assert_eq!(report.count, list.count());
        assert_eq!(report.run, 0);
    }
}
