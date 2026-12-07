//! The judge of one run of a system with a program. `records/briefs/132`, decided 2 to 5:
//! the kernel's scope judged by the judge as built, all five rules, unchanged; and the
//! program held to `programs.md`'s claims, each a rule of its own, as [`ScopedFault::claims`]
//! says which.
//!
//! As the judge as built, it is apart from the rules: it works out what should be true from
//! the page with its own few lines, from the run's plain data, and asks nothing of `rules` or
//! `period`. From the code it judges it takes the program's table of who writes what in which
//! phase (`parts/src/program/map.rs`), which claim 1 names; the decoding of answers, labels,
//! rounds and the kernel's part, by which "clear" and "a value" are said, and what is
//! shown, the part's own field, read by that decoding; the program's place in the machine's
//! table; and the program's things at boot.
//!
//! - [`ProgramRule::OnlyItsOwn`], claim 1: every write every program's entry made, and every
//!   one it tried and was refused, is of a thing of the program's, by a writer of that entry
//!   and as the table gives for the entry's phase.
//! - [`ProgramRule::KernelAsAlone`], claim 2, by two runs: what the kernel's scope records
//!   and in which period, every byte it stores at the end of every period, and every row and
//!   leaving every send hands out, but the lower screen's rows and what the status says of
//!   the lower screen (`records/briefs/141`), are those of the run's twin (`one::Twin`): the same run
//!   without the fault, for a fault of the program's things; the same run in the system
//!   alone, for a fault of the kernel's scope and a hart slow or stopped.
//! - [`ProgramRule::OnlyOnALook`], claim 3: the step ran, or its result was copied, only
//!   where the note shows the step's hart read the kernel's permit made and the seven
//!   answers clear for the round it held; and in a period in which a round of the program is
//!   made, three or more harts holding it at the period's end where fewer did at its start,
//!   every vote for it the note shows read the kernel's eight clear, the program's eleven
//!   clear for the round before the one made, and its own side's slot shown.
//! - [`ProgramRule::FoundBeforeEntry`], claim 5: a changed byte of a piece's code or page
//!   table stored before its piece is next entered is answered by every OS member's entry
//!   for the program made while it stands, its piece is not entered while it stands, the
//!   program records nothing in a period its piece was not entered in, and the thing is as at
//!   boot at the end of the period of its hart's first repair after it. And in the period it
//!   is found, every entry of the program's not of the changed piece runs as in the run
//!   without the fault, or is the doing stopped at its check for want of a permit, by an
//!   answer naming the change or the changed observer's missing.
//! - [`ProgramRule::ProgramComesBack`], claim 6, by what is shown (`records/briefs/138`,
//!   decided 7): in a period of the eight after the fault's in which `S(r)` of the round
//!   held says the program is not shown, no round of it is recorded; and among the eight
//!   there is one in which the ring's four first looks and the OS members' three entries
//!   for the program each found nothing, the program's four round numbers are equal, its
//!   code, page tables and references are as at boot, and, where `S(r)` says it is shown in
//!   that period or a later one of the eight, a round of it is recorded in one of those.

use super::note::{GateRead, ProgramNote, ScopedRun, VoteRead};
use super::one::{Claims, ScopedFault};
use crate::judge::{judge_as_far as kernel_judge_as_far, AsFar, Judged, Rule};
use crate::one::Judging;
use crate::program::{ProgramDid, ProgramEntry, ProgramOutcome};
use crate::state::{recorded, shown_in};
use crate::{Ended, Fault, Machine};
use sos_parts::kernel_part::KernelPart;
use sos_parts::menu::Shown;
use sos_parts::program::{
    Fixed, Name, Piece, Writer, MACHINE_PROGRAM_AT, STEP_HART, WITH_A_COUNTER,
};
use sos_parts::screen::lower::LOWER;
use sos_parts::screen::row::Row as ScreenRow;
use sos_parts::screen::shown::STATUS;
use sos_period::program::ProgramFault;
use sos_types::program::{About, Finding, First, Round, Second, Verdict};
use sos_types::{Part, Seat, Third, Tick, ANSWER_LEN, HARTS};

/// A rule of the judge for a program: one of `programs.md`'s claims.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramRule {
    /// Claim 1: nothing of a program's reaches outside it.
    OnlyItsOwn,
    /// Claim 2: nothing a program does, and no fault in its things, changes the kernel's
    /// scope.
    KernelAsAlone,
    /// Claim 3: a program's work is done only on a look.
    OnlyOnALook,
    /// Claim 5: a change to its code or page tables stored before a piece is entered is
    /// found, the piece is not entered, nothing is recorded, and the thing is put right.
    FoundBeforeEntry,
    /// Claim 6: a program comes back.
    ProgramComesBack,
}

/// Which rule a run broke: one of the kernel's scope's, as built, or one of a program's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Broke {
    /// A rule of the judge as built.
    Kernel(Rule),
    /// A rule of the judge for a program.
    Program(ProgramRule),
}

/// What the judge of a system with a program gives back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopedJudged {
    /// The run passes. `kernel` is what the judge as built gave of the kernel's scope's
    /// coming back, and `program` how many periods after the fault's the program came back,
    /// where it was held to claim 6.
    Pass {
        /// Periods for the kernel's scope to come back, or `None` where judged by no work.
        kernel: Option<u64>,
        /// Periods for the program to come back, where held to it.
        program: Option<u64>,
    },
    /// The run broke `broke`, first in `period`.
    Fail {
        /// The rule.
        broke: Broke,
        /// The period.
        period: Tick,
    },
}

/// What the judge of a system with a program says of a run as far as the run is long enough
/// for each rule, as the judge as built's `judge_as_far` does (`records/briefs/144`, "What
/// to build", 3): a run that `exit` ended before the eight periods after the fault's is too
/// short for rule 3 and claim 6. A value of its own kind, so a rule not judged is never a
/// failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopedAsFar {
    /// The run was long enough for every rule and claim: what [`judge`] gives back.
    Judged(ScopedJudged),
    /// No other rule or claim failed in any period the run had, and `broke`, rule 3 or
    /// claim 6, the first of them, was not judged: the run had `after` periods after the
    /// fault's, and it needs `needs`.
    NotJudged {
        /// The rule or claim not judged.
        broke: Broke,
        /// How many periods the run had after the fault's.
        after: usize,
        /// How many it needs.
        needs: usize,
    },
}

/// How many periods after the fault's claim 6 looks over.
const AFTER: usize = 8;

/// Judges `run`, made by a fault judged by `judging` and held to `claims`, with `without`,
/// its twin, for claim 2, and the run without the fault, for claim 5. The kernel's scope
/// first, by the judge as built; then claims 1 and 3 in every period; then claims 2, 5 and 6
/// where held to them. A run too short for rule 3 or claim 6, which [`judge_as_far`] says
/// apart, fails it at its last period.
pub fn judge(
    run: &ScopedRun,
    judging: Judging,
    claims: Claims,
    without: Option<&ScopedRun>,
) -> ScopedJudged {
    match judge_as_far(run, judging, claims, without) {
        ScopedAsFar::Judged(judged) => judged,
        ScopedAsFar::NotJudged { broke, .. } => {
            let notes = match broke {
                Broke::Kernel(_) => run.kernel.periods.last().map(|note| note.period),
                Broke::Program(_) => run.program.last().map(|note| note.period),
            };
            ScopedJudged::Fail {
                broke,
                period: notes.unwrap_or(run.kernel.fault_period),
            }
        }
    }
}

/// Judges `run` as [`judge`] does, as far as the run is long enough for each rule: where it
/// has fewer than the eight whole periods after the fault's that rule 3 or claim 6 needs
/// (`note::Run::whole_periods`), and no other rule or claim failed, the first of those is
/// said not judged, with how many whole periods the run had after the fault's.
pub fn judge_as_far(
    run: &ScopedRun,
    judging: Judging,
    claims: Claims,
    without: Option<&ScopedRun>,
) -> ScopedAsFar {
    let fail = |rule, period| {
        ScopedAsFar::Judged(ScopedJudged::Fail {
            broke: Broke::Program(rule),
            period,
        })
    };
    let last = run
        .program
        .last()
        .map_or(run.kernel.fault_period, |note| note.period);
    let mut short = None;
    let kernel = match kernel_judge_as_far(&run.kernel, judging) {
        AsFar::Judged(Judged::Pass { back }) => back,
        AsFar::Judged(Judged::Fail { rule, period }) => {
            return ScopedAsFar::Judged(ScopedJudged::Fail {
                broke: Broke::Kernel(rule),
                period,
            })
        }
        AsFar::NotJudged { rule, after, needs } => {
            short = Some((Broke::Kernel(rule), after, needs));
            None
        }
    };
    // The program's round numbers at the start of each period: at boot, round 0, and then
    // those at the end of the period before.
    let mut start = Some([Round::ZERO; HARTS]);
    for note in &run.program {
        if !only_its_own(note) {
            return fail(ProgramRule::OnlyItsOwn, note.period);
        }
        if !only_on_a_look(note, start) {
            return fail(ProgramRule::OnlyOnALook, note.period);
        }
        start = note.rounds_at_end();
    }
    if claims.alike.is_some() {
        if let Some(period) = differs(run, without) {
            return fail(ProgramRule::KernelAsAlone, period);
        }
    }
    let boot = Machine::boot_system(WITH_A_COUNTER)
        .map(|machine| machine.program_bytes())
        .unwrap_or_default();
    let fault = run
        .program
        .iter()
        .position(|note| note.period == run.kernel.fault_period);
    if let Some(fixed) = claims.found {
        let found = |fault| not_found(run, fault, fixed, &boot, without);
        if let Some(period) = fault.and_then(found) {
            return fail(ProgramRule::FoundBeforeEntry, period);
        }
    }
    // The program's notes of the kernel's whole periods: a period the run ended in, cut
    // right after its send, records nothing and is not one of the eight claim 6 looks over.
    let whole = run
        .program
        .get(..run.kernel.whole_periods())
        .unwrap_or(&run.program);
    let after = fault.map(|fault| whole.len().saturating_sub(fault.saturating_add(1)));
    let program = match after {
        Some(after) if claims.comes_back && after < AFTER => {
            short.get_or_insert((Broke::Program(ProgramRule::ProgramComesBack), after, AFTER));
            None
        }
        _ if claims.comes_back => {
            let shown = shown(run);
            match fault.and_then(|fault| comes_back(whole, fault, &boot, &shown)) {
                Some(back) => Some(back),
                None => return fail(ProgramRule::ProgramComesBack, last),
            }
        }
        _ => None,
    };
    match short {
        Some((broke, after, needs)) => ScopedAsFar::NotJudged {
            broke,
            after,
            needs,
        },
        None => ScopedAsFar::Judged(ScopedJudged::Pass { kernel, program }),
    }
}

/// The writers of a program's entry, by the judge's own lines from `programs.md`, "A
/// period, with a program": an OS member's entry for the program by that member; a look of
/// the ring by its observer; the doing by the step's hart's kernel and the step; a vote and a
/// record by the hart's kernel; a repair by the hart's kernel and, on a member's hart, by
/// that member for its references.
fn writers(entry: ProgramEntry) -> Vec<Writer> {
    match entry {
        ProgramEntry::About(member) => vec![Writer::Member(member)],
        ProgramEntry::FirstLook(seat) | ProgramEntry::SecondLook(seat) => {
            vec![Writer::Observer(seat)]
        }
        ProgramEntry::Doing => vec![Writer::Kernel(STEP_HART), Writer::Step],
        ProgramEntry::Vote(hart) | ProgramEntry::Record(hart) => vec![Writer::Kernel(hart)],
        ProgramEntry::Repair(hart) => match hart.seat() {
            Seat::Member(member) => vec![Writer::Kernel(hart), Writer::Member(member)],
            Seat::Coordinator => vec![Writer::Kernel(hart)],
        },
    }
}

/// Claim 1, of one period: every write of every program's entry by a writer of that entry,
/// of a place the table gives that writer in the entry's phase; no entry ended at a write
/// refused, of the program's or of the kernel's scope's; and no piece asked for a write, a
/// copy or the way in of the kernel's scope, refused, whether or not it went on.
fn only_its_own(note: &ProgramNote) -> bool {
    note.ran.iter().all(|outcome| {
        let ours = writers(outcome.entry);
        let refused = matches!(
            outcome.ended,
            Ended::Fault(Fault::OutOfScope | Fault::Program(ProgramFault::Refused { .. }))
        );
        !refused
            && outcome.reached_out == 0
            && outcome.writes.iter().all(|write| {
                ours.contains(&write.by) && write.name.written_by(outcome.entry.phase(), write.by)
            })
    })
}

/// Claim 3, of one period whose round numbers at its start were `start`: by the gates and
/// the votes the note shows. The votes are asked where a round is made in the period: three
/// or more harts hold it at the period's end, and fewer than three held it at its start; or
/// it is recorded in the record phase. Each vote must then have read every answer clear for
/// one round of the program, the one before the round made (`records/briefs/136`, item 3).
/// Where the round numbers at the period's start or end are not in the note, the round
/// recorded in the record phase is the round made.
fn only_on_a_look(note: &ProgramNote, start: Option<[Round; HARTS]>) -> bool {
    let gates = note
        .gates
        .iter()
        .all(|gate| !(gate.stepped || gate.copied) || gated(gate, note.period));
    let made = match (start, note.rounds_at_end()) {
        (Some(start), Some(end)) => made(&start, &end).or_else(|| note.recorded()),
        _ => note.recorded(),
    };
    let votes = made.is_none_or(|made| {
        note.votes
            .iter()
            .all(|vote| voted(vote, note.period).and_then(Round::next) == Some(made))
    });
    gates && votes
}

/// The round three or more of `end` hold that fewer than three of `start` held, if any.
fn made(start: &[Round; HARTS], end: &[Round; HARTS]) -> Option<Round> {
    let holding = |rounds: &[Round; HARTS], round: Round| {
        rounds.iter().filter(|held| **held == round).count()
    };
    end.iter()
        .copied()
        .find(|round| holding(end, *round) >= 3 && holding(start, *round) < 3)
}

/// The program's round all `answers` are clear for, of `period`, each decoded by `decode`
/// as its kind of answer, or `None`.
fn clear_for<'a>(
    period: Tick,
    answers: impl IntoIterator<Item = Option<(Tick, Verdict)>> + 'a,
) -> Option<Round> {
    let mut round = None;
    for answer in answers {
        let Some((tick, Verdict::Clear { round: one })) = answer else {
            return None;
        };
        if tick != period || round.is_some_and(|first| first != one) {
            return None;
        }
        round = Some(one);
    }
    round
}

/// Each of `bytes` decoded as a program's first answer: its period and verdict.
fn firsts(bytes: &[[u8; ANSWER_LEN]]) -> Vec<Option<(Tick, Verdict)>> {
    bytes
        .iter()
        .map(|one| First::decode(one).map(|answer| (answer.tick(), answer.verdict())))
        .collect()
}

/// Each of `bytes` decoded as a program's second answer.
fn seconds(bytes: &[[u8; ANSWER_LEN]]) -> Vec<Option<(Tick, Verdict)>> {
    bytes
        .iter()
        .map(|one| Second::decode(one).map(|answer| (answer.tick(), answer.verdict())))
        .collect()
}

/// Each of `bytes` decoded as an OS member's answer about the program.
fn abouts(bytes: &[[u8; ANSWER_LEN]]) -> Vec<Option<(Tick, Verdict)>> {
    bytes
        .iter()
        .map(|one| About::decode(one).map(|answer| (answer.tick(), answer.verdict())))
        .collect()
}

/// The kernel's round all of `bytes`, the kernel's answers of the kind `decode` reads, are
/// clear for, of `period`, or `None`.
fn kernel_clear_for(
    period: Tick,
    bytes: &[[u8; ANSWER_LEN]],
    second: bool,
) -> Option<sos_types::Round> {
    let mut round = None;
    for one in bytes {
        let decoded = if second {
            sos_types::Second::decode(one).map(|answer| (answer.tick(), answer.verdict()))
        } else {
            sos_types::First::decode(one).map(|answer| (answer.tick(), answer.verdict()))
        };
        let Some((tick, sos_types::Verdict::Clear { round: held })) = decoded else {
            return None;
        };
        if tick != period || round.is_some_and(|first| first != held) {
            return None;
        }
        round = Some(held);
    }
    round
}

/// Whether a gate the note shows read the kernel's permit made, its four first answers of
/// `period` clear for the kernel's round the hart held, and the seven answers about the
/// program of `period` clear for the program's round it held.
fn gated(gate: &GateRead, period: Tick) -> bool {
    let kernel_held = sos_types::Round::decode(&gate.kernel_held);
    let held = Round::decode(&gate.held);
    let seven = firsts(&gate.first).into_iter().chain(abouts(&gate.about));
    kernel_clear_for(period, &gate.kernel_first, false) == Some(kernel_held)
        && clear_for(period, seven) == Some(held)
}

/// The program's round a vote the note shows read the program's eleven clear for, where it
/// read the kernel's eight clear for one round, the program's eleven clear for one round,
/// and its own side's slot for the kernel's round labelled for it, a value, and saying this
/// program is shown; or `None`.
fn voted(vote: &VoteRead, period: Tick) -> Option<Round> {
    let first = kernel_clear_for(period, &vote.kernel_first, false);
    let second = kernel_clear_for(period, &vote.kernel_second, true);
    let round = first.filter(|first| second == Some(*first))?;
    let eleven = firsts(&vote.first)
        .into_iter()
        .chain(abouts(&vote.about))
        .chain(seconds(&vote.second));
    let slot = round.slot().pick(&vote.slots);
    let labelled = matches!(
        sos_types::Label::decode(&slot.label),
        Some(sos_types::Label::For { round: own, .. }) if own == round
    );
    let shown =
        <KernelPart as Part<{ sos_parts::kernel_part::KERNEL_PART_LEN }>>::decode(&slot.bytes)
            .is_some_and(|value| value.shown() == Shown::Program(MACHINE_PROGRAM_AT));
    clear_for(period, eleven).filter(|_| labelled && shown)
}

/// Claim 2: the first period in which the kernel's scope of `run` is not that of `without`:
/// what it records, every byte it stores at the period's end, and every row and leaving
/// every send hands out, its own of them by [`kernel_s_own`]. A run with no run without to
/// hold it to differs at its fault's period.
fn differs(run: &ScopedRun, without: Option<&ScopedRun>) -> Option<Tick> {
    let Some(without) = without else {
        return Some(run.kernel.fault_period);
    };
    let periods = run
        .kernel
        .periods
        .iter()
        .zip(&run.program)
        .zip(without.kernel.periods.iter().zip(&without.program));
    for ((note, ours), (alone, theirs)) in periods {
        let sends = |note: &crate::note::Note| -> Vec<_> {
            note.sends
                .iter()
                .map(|send| kernel_s_own(&send.sent, &send.leaving))
                .collect()
        };
        if recorded(note) != recorded(alone)
            || ours.kernel != theirs.kernel
            || sends(note) != sends(alone)
        {
            return Some(note.period);
        }
    }
    (run.kernel.periods.len() != without.kernel.periods.len()).then(|| {
        run.kernel
            .periods
            .last()
            .map_or(run.kernel.fault_period, |note| note.period)
    })
}

/// What claim 2 holds of one send's rows `sent` and leavings `leaving`: the kernel's own.
/// Every row but the lower screen's, the status's with what they say of the lower screen
/// made spaces: what follows the period on the status's first row, and what follows a
/// permit from `; stopped: ` on (`records/briefs/141`, decided 6). The lower screen and
/// those words show the system's table's names and its program's rows and answers, which a
/// twin in the system alone, or a fault of the program's things, changes. Each leaving as how
/// many of those rows were handed out before it.
pub(crate) fn kernel_s_own(sent: &[ScreenRow], leaving: &[usize]) -> (Vec<ScreenRow>, Vec<usize>) {
    let lower = |row: &ScreenRow| LOWER.contains(&row.place());
    let rows = sent
        .iter()
        .filter(|row| !lower(row))
        .map(|row| {
            let mut cells = row.cells().map(|cell| cell.get());
            let from = if Some(&row.place()) == STATUS.first() {
                Some(PERIOD_ENDS)
            } else {
                cells
                    .windows(STOPPED.len())
                    .position(|window| window == STOPPED)
            };
            if let Some(blank) = from.and_then(|from| cells.get_mut(from..)) {
                blank.fill(b' ');
            }
            ScreenRow::new(row.place(), &cells)
        })
        .collect();
    let before = |count: &usize| sent.iter().take(*count).filter(|row| !lower(row)).count();
    (rows, leaving.iter().map(before).collect())
}

/// The column just past the period on the status's first row, by the judge's own reading
/// of `edge.md`, "Output": its words and twenty digits.
const PERIOD_ENDS: usize = b"status of period ".len() + 20;

/// The words after a permit that begin what stopped the program shown.
const STOPPED: &[u8] = b"; stopped: ";

/// Whether `entry` runs a piece of `piece`'s: the doing the step, a look its observer.
fn runs_piece_of(entry: ProgramEntry, piece: Piece) -> bool {
    match (entry, piece) {
        (ProgramEntry::Doing, Piece::Step) => true,
        (ProgramEntry::FirstLook(seat) | ProgramEntry::SecondLook(seat), Piece::Observer(own)) => {
            seat == own
        }
        _ => false,
    }
}

/// Whether `outcome` shows `piece` run in it: the step's piece, or a look's.
fn ran_piece(outcome: &ProgramOutcome, piece: Piece) -> bool {
    match piece {
        Piece::Step => outcome
            .did
            .iter()
            .any(|did| matches!(did, ProgramDid::Stepped { .. })),
        Piece::Observer(_) => !outcome.did.is_empty(),
    }
}

/// Claim 5, for `fixed` changed in the fault's period, at index `fault` of the run, before
/// its piece is next entered: between entries, or inside the doing between the fill and the
/// step's entry. The first period it does not hold in, or `None`. From the landing to the
/// first repair of the thing's hart for the program, every OS member's entry for the program
/// made answers it, no piece of its owner is run, and no round of the program is recorded in
/// a period an entry of its owner ran in; that repair puts it right, and at the end of its
/// period the thing is as at boot. And in the period the change is found, by an OS member's
/// entry or an entry of its owner meeting it before that repair, nothing else stops:
/// [`as_without`].
fn not_found(
    run: &ScopedRun,
    fault: usize,
    fixed: Fixed,
    boot: &[u8],
    without: Option<&ScopedRun>,
) -> Option<Tick> {
    let piece = fixed.piece();
    let answer = Verdict::Found(Finding::FixedDiffers(fixed.id()));
    let mut found = None;
    for (index, note) in run.program.iter().enumerate().skip(fault) {
        let from = if index == fault {
            note.landed_after.unwrap_or(0)
        } else {
            0
        };
        let mut attempted = false;
        for outcome in note.ran.iter().skip(from) {
            let meets = matches!(outcome.entry, ProgramEntry::About(_))
                || runs_piece_of(outcome.entry, piece);
            if meets && found.is_none() {
                found = Some(note);
            }
            if let ProgramEntry::About(_) = outcome.entry {
                let wrong = outcome
                    .did
                    .iter()
                    .any(|did| matches!(did, ProgramDid::Look(Some(given)) if *given != answer));
                if wrong {
                    return Some(note.period);
                }
            }
            if runs_piece_of(outcome.entry, piece) {
                attempted = true;
                if ran_piece(outcome, piece) {
                    return Some(note.period);
                }
            }
            if outcome.entry == ProgramEntry::Repair(fixed.hart()) {
                let put = outcome
                    .writes
                    .iter()
                    .any(|write| write.name == Name::Fixed(fixed));
                let place = Name::Fixed(fixed).place();
                let at_boot = boot.get(place.offset()..place.end());
                let right = note.at_end(Name::Fixed(fixed)) == at_boot;
                let quiet = !attempted || note.recorded().is_none();
                if !(put && right && quiet) {
                    return Some(note.period);
                }
                return found.and_then(|found| as_without(found, piece, fixed, without));
            }
        }
        if attempted && note.recorded().is_some() {
            return Some(note.period);
        }
    }
    run.program.last().map(|note| note.period)
}

/// Claim 5's "nothing else stops", in `found`, the period a change of `fixed`, of `piece`,
/// is found: the period, if it does not hold. Every entry of the program's that is not of
/// the changed piece runs as in the run without the fault, `without`: begun, entered and
/// ended alike, with as many pieces run. Or it is not run for the one reason the page gives,
/// "A hart starts a program's step only with a permit": the doing, where the step is not the
/// changed piece, ends at its check with no permit for the program, and the gate the note
/// shows read an OS member's answer of the period naming the change, or no first answer of
/// the period from the changed observer, whose look was not entered.
fn as_without(
    found: &ProgramNote,
    piece: Piece,
    fixed: Fixed,
    without: Option<&ScopedRun>,
) -> Option<Tick> {
    let Some(clean) =
        without.and_then(|run| run.program.iter().find(|note| note.period == found.period))
    else {
        return Some(found.period);
    };
    let others = |note: &ProgramNote| {
        note.ran
            .iter()
            .filter(|outcome| !runs_piece_of(outcome.entry, piece))
            .count()
    };
    if others(found) != others(clean) {
        return Some(found.period);
    }
    for outcome in &found.ran {
        if runs_piece_of(outcome.entry, piece) {
            continue;
        }
        let Some(theirs) = clean.ran.iter().find(|one| one.entry == outcome.entry) else {
            return Some(found.period);
        };
        let alike = outcome.ended == theirs.ended
            && outcome.not_entered == theirs.not_entered
            && outcome.did.len() == theirs.did.len();
        if !alike && !no_permit_for_the_change(found, outcome, fixed) {
            return Some(found.period);
        }
    }
    None
}

/// Whether `outcome`, in `note`, is the doing ended at its check with no permit for the
/// program, where the gate the note shows read an OS member's answer of the period naming
/// the change of `fixed`, or, for an observer's thing, no first answer of the period from
/// that observer.
fn no_permit_for_the_change(note: &ProgramNote, outcome: &ProgramOutcome, fixed: Fixed) -> bool {
    let no_permit = matches!(
        outcome.did.as_slice(),
        [ProgramDid::Filled(filled)] if !filled.permit
    );
    let Some(gate) = note.gates.first() else {
        return false;
    };
    let named = Some((
        note.period,
        Verdict::Found(Finding::FixedDiffers(fixed.id())),
    ));
    let answered = abouts(&gate.about).contains(&named);
    let missing = match fixed.piece() {
        Piece::Observer(seat) => Seat::ALL
            .iter()
            .position(|one| *one == seat)
            .and_then(|at| firsts(&gate.first).get(at).copied())
            .is_some_and(|first| first.is_none_or(|(tick, _)| tick != note.period)),
        Piece::Step => false,
    };
    outcome.entry == ProgramEntry::Doing && no_permit && (answered || missing)
}

/// Whether every one of the program's looks of `entries`' kind, in `note`, ran and found
/// nothing: `count` of them, each giving a clear verdict.
fn all_clear(note: &ProgramNote, of: fn(ProgramEntry) -> bool, count: usize) -> bool {
    let found: Vec<bool> = note
        .ran
        .iter()
        .filter(|outcome| of(outcome.entry))
        .map(|outcome| {
            outcome
                .did
                .iter()
                .any(|did| matches!(did, ProgramDid::Look(Some(Verdict::Clear { .. }))))
        })
        .collect();
    found.len() == count && found.iter().all(|clear| *clear)
}

/// Whether `S(r)` says the program is shown in each period of `run`, in order, or `None`
/// where it says nothing (`state::shown_in`): shown where what is shown is the program at
/// its place in the machine's table.
pub fn shown(run: &ScopedRun) -> Vec<Option<bool>> {
    shown_in(&run.kernel.periods)
        .into_iter()
        .map(|shown| shown.map(|shown| shown == Shown::Program(MACHINE_PROGRAM_AT)))
        .collect()
}

/// Claim 6: among the eight periods after the fault's, at index `fault` of `notes`, the first
/// that the claim holds of, given as how many periods after the fault's it is; `shown`
/// says for each period of `notes` whether `S(r)` says the program is shown. No round is
/// recorded in a period of the eight it is not shown in; and in the one given, where it is
/// shown there or after, a round is recorded in a period it is shown in.
fn comes_back(
    notes: &[ProgramNote],
    fault: usize,
    boot: &[u8],
    shown: &[Option<bool>],
) -> Option<u64> {
    let after: Vec<(&ProgramNote, Option<bool>)> = notes
        .iter()
        .zip(shown.iter().copied())
        .skip(fault.checked_add(1)?)
        .take(AFTER)
        .collect();
    if after.len() < AFTER {
        return None;
    }
    let moved_unseen = after
        .iter()
        .any(|(note, shown)| *shown == Some(false) && note.recorded().is_some());
    if moved_unseen {
        return None;
    }
    let things = || {
        Fixed::all().flat_map(|fixed| {
            core::iter::once(Name::Fixed(fixed))
                .chain(Third::ALL.map(|member| Name::Reference { member, of: fixed }))
        })
    };
    after
        .iter()
        .enumerate()
        .find(|(at, (note, _))| {
            let ring = all_clear(note, |entry| matches!(entry, ProgramEntry::FirstLook(_)), 4);
            let members = all_clear(note, |entry| matches!(entry, ProgramEntry::About(_)), 3);
            let together = note
                .rounds_at_end()
                .is_some_and(|rounds| rounds.iter().all(|one| Some(one) == rounds.first()));
            let as_at_boot = things().all(|name| {
                let place = name.place();
                note.at_end(name) == boot.get(place.offset()..place.end())
            });
            let rest = || {
                after
                    .iter()
                    .skip(*at)
                    .filter(|(_, shown)| *shown == Some(true))
            };
            let moves = rest().next().is_none() || rest().any(|(one, _)| one.recorded().is_some());
            ring && members && together && as_at_boot && moves
        })
        .and_then(|(at, _)| u64::try_from(at.checked_add(1)?).ok())
}

/// Judges the run of `fault`: by its own judging and claims, with `without`, its twin
/// (`trial::twin`), for claims 2 and 5.
pub fn judge_fault(
    run: &ScopedRun,
    fault: &ScopedFault,
    without: Option<&ScopedRun>,
) -> ScopedJudged {
    judge(run, fault.judging(), fault.claims(), without)
}

/// Judges the run of `fault` as [`judge_fault`] does, as far as the run is long enough for
/// each rule ([`judge_as_far`]).
pub fn judge_fault_as_far(
    run: &ScopedRun,
    fault: &ScopedFault,
    without: Option<&ScopedRun>,
) -> ScopedAsFar {
    judge_as_far(run, fault.judging(), fault.claims(), without)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
