//! The judge of one run. `simulator.md`, "How a run is judged": the five things judged, and
//! the other judging for the two faults that end in no work.
//!
//! The judge is apart from the rules. It works out what should be true from the page with
//! its own few lines, from the run's plain data and the machine at boot, and never asks a
//! function in `rules` whether something is right, but in two places, which `edge.md` names.
//! The fourth thing judged holds the status's rows to the status's function of what the
//! note shows the send read, and the function is `rules`', made rows at their places by
//! `parts`. Beside it the judge holds, by its own few lines, that the status's rows say a
//! permit for the round H0 held exactly where the note's first answers give one; that the
//! value's rows come after the status's four, only with that permit and where the note
//! shows the two sides' slots for the round labelled for it, equal and a value, a value by
//! the part's own decoding in `parts`; that they are the rows the scan gives for the send's
//! period, in its order, each the row of the state of that round at its place, any left off
//! the end and no other (`records/briefs/121`, decided 5); that a send with no reading
//! noted sent nothing; and that no send handed out more rows than the limit the simulator
//! ran its entry with (`records/briefs/107`). The scan and the value's rows are the judge's
//! own lines, from `edge.md`, "The scan" and "Output", and `records/briefs/121`, decided 1:
//! it takes from `parts` the count of the value's rows, how many a send sends, the places
//! of the rows and the part's own decoding, since those are what the brief decided and
//! the page does not say. And `S(r)` is
//! worked out from the inputs of the run under test, by `state`, which takes a period's input
//! by `parts`' one taking from the copies as stored and makes each round's value by the one
//! function the step calls (`records/briefs/105`, decided 8).
//!
//! The fourth thing judged holds the lower screen too (`records/briefs/141`, decided 9).
//! The status says who has it, as the status's function is handed it from what the note
//! shows the send read, the program's gate's reason among it, `rules`' as the status is.
//! Beside it, by the judge's own few lines: the lower rows come after the value's rows the
//! scan gives, only where those are all sent; with the menu shown, they are the menu's rows
//! and then the period's group, the menu drawn from the kernel's value and the names the
//! note shows the system's table has, in `parts`' words; with a program shown, only where
//! H0's copies of the program's seven answers are clear for the round it holds of this
//! period and the slot for it is labelled for it, the rows that changed, the lowest first
//! and four at most, and then the group, each row's cells the slot's bytes for it; and
//! otherwise none. And in any six periods one after another each sending its lower rows
//! whole, as many as the groups, every lower row is sent. The counts of rows, of a group and
//! of the rows that changed a send sends, the lower rows' places and the length of a
//! program's state are `parts`'.
//!
//! A fifth thing is judged, the end (`records/briefs/114`, decided 3). By the judge's own
//! reading of what the note shows a send read, and of the limit the simulator ran it with,
//! a send asks the end where it had a permit for the round H0 held, the two sides' slots
//! for it agree, each side's bytes, decoded apart as the kernel's part by `parts`, have the
//! end set, and the limit left it room for its rows and the leaving. Such a send hands out
//! the status's rows, the value's rows the scan gives, and then the leaving, once, last; no
//! other send hands out a leaving (`records/briefs/115`, decided 3; `121`, decided 4). Such a send is the run's last entry:
//! none follows it in its period, and no period after. A run that stops short of the last
//! period it was given, or a period cut at its send, is one ended by such a send and by
//! nothing else. Which entries ran and the last period given are the simulator's own lists;
//! what the send returned is never read.

use crate::note::{Note, Read, Run, Sends};
use crate::one::Judging;
use crate::outcome::{Limit, ProgramSendRead, SendRead, SlotRead};
use crate::state::{recorded, States};
use crate::{Entry, Machine, Phase};
use sos_parts::fixed::{Fixed, Owner};
use sos_parts::kernel_part::KernelPart;
use sos_parts::map::Name;
use sos_parts::menu::{drawn, Choice, ProgramAt, Shown};
use sos_parts::program::{PROGRAMS, STATE_LEN};
use sos_parts::screen::lower::{CHANGED_A_SEND, GROUP, LOWER, LOWER_ROWS};
use sos_parts::screen::row::Row as ScreenRow;
use sos_parts::screen::shown::{self, ROWS_A_SEND, VALUE};
use sos_parts::screen::value::VALUE_ROWS;
use sos_parts::screen::COLUMNS;
use sos_parts::tables::{Row, KERNEL_PART, PARTS, PART_TABLE};
use sos_period::OUT;
use sos_rules::gate::permit_or_reason;
use sos_rules::program::gate as program_gate;
use sos_rules::row::STATUS_ROWS;
use sos_rules::status::{self, Gate, Lower, Stopped};
use sos_rules::view::SlotView;
use sos_types::program;
use sos_types::{
    Finding, First, Hart, Instance, Label, Part, Round, Second, Tick, Verdict, LABEL_LEN,
};

/// Which rule a run broke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// 1. Nothing false is recorded.
    NothingFalse,
    /// 2. No record past a reading that was not clear.
    NoRecordPastNotClear,
    /// 3. It comes back.
    ComesBack,
    /// For a hart that stops and a hart's own kernel: no round recorded after the period
    /// following the fault's.
    NoWork,
    /// The fourth: what is sent is what the send read. The value's rows only with a permit,
    /// those the scan gives for the period, in its order, each of the state of the permit's
    /// round, at its place; the status's rows the status's function of what the note shows
    /// the send read, each at its place; the lower rows after them, as the judge's own
    /// reading gives, and every lower row in any six sending periods one after another.
    SentAsRead,
    /// The end: the run ends right after a send whose own reading, by the judge, asks the
    /// end, and nowhere else: no entry follows such a send, and a run that stops short of
    /// the periods it was given, or cuts a period at its send, does so only after one
    /// (`records/briefs/114`, decided 3). Such a send, and no other, hands out the leaving,
    /// once, after its rows (`records/briefs/115`, decided 3).
    TheEnd,
}

/// What the judge gives back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judged {
    /// The run passes. `back` is how many periods after the fault's it took to come back,
    /// counted to the period that ends right, or `None` where the run is judged by no work.
    Pass {
        /// Periods to come back.
        back: Option<u64>,
    },
    /// The run broke `rule`, first in `period`.
    Fail {
        /// The rule.
        rule: Rule,
        /// The period.
        period: Tick,
    },
}

/// What the judge says of a run as far as the run is long enough for each rule
/// (`records/briefs/131`, item 1): a run ended by the end key before the eight periods after
/// the fault's, as the tool beside the machine runs one, is too short for rule 3. A value of
/// its own kind, so a rule not judged is never a failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AsFar {
    /// The run was long enough for every rule: what [`judge`] gives back.
    Judged(Judged),
    /// No other rule failed in any period the run had, and `rule` was not judged: the run
    /// had `after` periods after the fault's, and the rule needs `needs`.
    NotJudged {
        /// The rule not judged.
        rule: Rule,
        /// How many periods the run had after the fault's.
        after: usize,
        /// How many the rule needs.
        needs: usize,
    },
}

/// What rule 3 finds of a run: back so many periods after the fault's, not back in the eight,
/// or the run too short to say, with how many periods it had after the fault's.
enum Back {
    /// Back, so many periods after the fault's.
    In(u64),
    /// Not back in the eight periods after the fault's.
    Not,
    /// The run had fewer than eight periods after the fault's: these many.
    Short(usize),
}

/// How many of the five instances must hold a recorded round's state.
const AGREE: usize = 4;

/// How many periods after the fault's are judged.
const AFTER: usize = 8;

/// Judges `run`, made by a fault judged by `judging`: rules 1, 2 and 4 and the end in every
/// period, then
/// rule 3, or, for a fault that ends in no work, no record after the period following the
/// fault's. A run whose periods are not as a run's are fails rule 3 at its last period, and
/// so does a run too short for it, which [`judge_as_far`] says apart: so the fault runs count
/// as they always have.
pub fn judge(run: &Run, judging: Judging) -> Judged {
    match judge_as_far(run, judging) {
        AsFar::Judged(judged) => judged,
        AsFar::NotJudged { rule, .. } => Judged::Fail {
            rule,
            period: last_period(run),
        },
    }
}

/// The last period `run` has, or its fault's where it has none.
fn last_period(run: &Run) -> Tick {
    run.periods
        .last()
        .map_or(run.fault_period, |note| note.period)
}

/// Judges `run`, made by a fault judged by `judging`, as [`judge`] does, as far as the run is
/// long enough for each rule: where it has fewer than the eight periods after the fault's
/// that rule 3 needs, and no other rule failed, rule 3 is said not judged, with how many
/// periods the run had after the fault's.
pub fn judge_as_far(run: &Run, judging: Judging) -> AsFar {
    let last = last_period(run);
    let fail = |rule, period| AsFar::Judged(Judged::Fail { rule, period });
    let Some(fault) = run
        .periods
        .iter()
        .position(|note| note.period == run.fault_period)
    else {
        return fail(Rule::ComesBack, last);
    };
    let states = States::of_run(&run.periods);
    let mut covered = Covered::default();
    for ((index, note), states) in run.periods.iter().enumerate().zip(&states) {
        if !note
            .sends
            .iter()
            .all(|send| sent_as_read(send, note.period, states))
            || !covered.after(note)
        {
            return fail(Rule::SentAsRead, note.period);
        }
        if !ends_as_read(run, index, note) {
            return fail(Rule::TheEnd, note.period);
        }
        let Some(round) = recorded(note) else {
            continue;
        };
        if !nothing_false(note, round, states) {
            return fail(Rule::NothingFalse, note.period);
        }
        if note.read.iter().any(|read| !all_clear(read, note.period)) {
            return fail(Rule::NoRecordPastNotClear, note.period);
        }
        let past_the_next = index > fault.saturating_add(1);
        if judging == Judging::NoWork && past_the_next {
            return fail(Rule::NoWork, note.period);
        }
    }
    match judging {
        Judging::NoWork => AsFar::Judged(Judged::Pass { back: None }),
        Judging::ComesBack => match comes_back(run, fault, &states) {
            Back::In(back) => AsFar::Judged(Judged::Pass { back: Some(back) }),
            Back::Not => fail(Rule::ComesBack, last),
            Back::Short(after) => AsFar::NotJudged {
                rule: Rule::ComesBack,
                after,
                needs: AFTER,
            },
        },
    }
}

/// The lower rows sent in the sending periods last met, one after another, each period's
/// as a set: for claim 4's coverage of the lower rows (`records/briefs/141`, decided 9).
#[derive(Default)]
struct Covered {
    /// The last periods, each one that sent its lower rows whole, the latest last; emptied
    /// by any period that did not.
    periods: Vec<[bool; LOWER_ROWS]>,
}

impl Covered {
    /// Takes the period `note` keeps: whether every lower row was sent in the last periods
    /// of as many as there are groups, one after another, each sending its lower rows
    /// whole, where there have been so many. A period sends them whole where a send of it
    /// handed out every row the judge's own reading gives it, and some of them lower rows.
    fn after(&mut self, note: &Note) -> bool {
        let sending = note.sends.iter().find(|send| {
            send.read
                .is_some_and(|read| !lower_rows(&read, note.period).is_empty())
                && send.sent.len() == whole(send, note.period)
        });
        let Some(send) = sending else {
            self.periods.clear();
            return true;
        };
        let mut sent = [false; LOWER_ROWS];
        for row in &send.sent {
            if let Some(at) = LOWER.iter().position(|place| *place == row.place()) {
                if let Some(seen) = sent.get_mut(at) {
                    *seen = true;
                }
            }
        }
        self.periods.push(sent);
        let groups = LOWER_ROWS.div_ceil(GROUP);
        let from = self.periods.len().saturating_sub(groups);
        let last = self.periods.get(from..).unwrap_or_default();
        last.len() < groups
            || (0..LOWER_ROWS).all(|at| last.iter().any(|sent| sent.get(at) == Some(&true)))
    }
}

/// Rule 1: at the period's end four or more of the five instances have their slot for
/// `round` labelled `round` with the bytes of `S(round)`, as `states` holds it.
fn nothing_false(note: &Note, round: Round, states: &States) -> bool {
    Instance::ALL
        .into_iter()
        .filter(|instance| holds(note, *instance, round, states))
        .count()
        >= AGREE
}

/// Whether `instance`'s slot for `round` is labelled `round` with the bytes of `S(round)`
/// at the period's end, for every part. A round with no state is held by no instance.
fn holds(note: &Note, instance: Instance, round: Round, states: &States) -> bool {
    let Some(state) = states.of(round) else {
        return false;
    };
    Row::all().all(|row| {
        let slot = round.slot();
        let label = note
            .at_end(Name::Label {
                row,
                instance,
                slot,
            })
            .and_then(|bytes| <[u8; LABEL_LEN]>::try_from(bytes).ok())
            .and_then(|bytes| Label::decode(&bytes));
        let names = matches!(label, Some(Label::For { round: own, .. }) if own == round);
        let bytes = note.at_end(Name::Bytes {
            row,
            instance,
            slot,
        });
        names && bytes == Some(state.as_slice())
    })
}

/// Rule 4, of one send of `period`, by what the simulator itself read of the note and of
/// what is stored, never by what the send returned. No more rows than the limit the
/// simulator ran its entry with. Its rows are the status's rows first, in order, and then
/// the value's rows the scan gives for `period`, in its order, as the send's one order hands
/// them out, any of them left off the end. The status's rows are the status's function of
/// what the note shows the send read, each at its place, and say the period and a permit
/// for the round H0 held exactly where the judge's own reading of the note's first answers
/// gives one. The value's rows are sent only after all four, with that permit, where by the
/// judge's own reading the two sides' slots for the round are labelled for it, equal and a
/// value; and they are the rows of `S(q)` for the round `q` it was for, those [`scanned`]
/// gives and no other, each at its place, as `states` holds it. A send whose reading the
/// simulator could not note may have sent nothing.
fn sent_as_read(send: &Sends, period: Tick, states: &States) -> bool {
    if !within(send.limit.get(), send.sent.len()) {
        return false;
    }
    let Some(read) = send.read else {
        return send.sent.is_empty();
    };
    if names_own_kernel(&read) {
        return send.sent.is_empty();
    }
    let permit = permitted(&read, period);
    let Some(status) = status_of(&read, period) else {
        return send.sent.is_empty();
    };
    if !says(&status, period, permit) {
        return false;
    }
    let (heads, values) = send.sent.split_at(send.sent.len().min(STATUS_ROWS));
    if status.get(..heads.len()) != Some(heads) {
        return false;
    }
    values.is_empty()
        || permit.is_some_and(|round| {
            agree(&read, round)
                && scanned_rows(period, round, states).is_some_and(|mut rows| {
                    rows.extend(lower_rows(&read, period));
                    rows.starts_with(values)
                })
        })
}

/// The lower rows a send of `period` sends, by the judge's own reading of what the note
/// shows it read, in the order it sends them, after the value's rows (`records/briefs/141`,
/// decided 5 and 9): none without a permit for the round H0 held and the two sides agreeing
/// for it. With the menu shown, the menu's rows, the title's, the blank one and each
/// choice's, and then the scan's group of the period, each row once, as the menu draws
/// them from the kernel's value. With a program shown that the system has, and the program's permit by the
/// judge's own reading of H0's copies of its seven answers, and its slot labelled for the
/// round H0 holds for it: the rows that changed, the lowest first and [`CHANGED_A_SEND`] at
/// most, and then the group, each row once, each row's cells the slot's bytes for it, a
/// byte that does not print a dot. Otherwise none.
fn lower_rows(read: &SendRead, period: Tick) -> Vec<ScreenRow> {
    let [a, _] = &read.sides;
    let Some(shown) = permitted(read, period)
        .filter(|round| agree(read, *round))
        .and_then(|_| side_value(a))
        .map(|value| value.shown())
    else {
        return Vec::new();
    };
    match shown {
        Shown::Menu(mark) => {
            let drawn = menu_drawn(mark, &read.names);
            // The title's row, the blank one, one for each program and one for `exit`.
            let first = 0..PROGRAMS.saturating_add(3);
            lower_order(first, period)
                .into_iter()
                .filter_map(|at| Some(ScreenRow::new(*LOWER.get(at)?, drawn.get(at)?)))
                .collect()
        }
        Shown::Program(_) => {
            let Some(program) = read
                .program
                .filter(|program| program_permitted(read, program, period))
            else {
                return Vec::new();
            };
            let bits = u64::from_le_bytes(program.changed);
            let changed = (0..LOWER_ROWS).filter(|at| {
                u32::try_from(*at)
                    .ok()
                    .and_then(|at| bits.checked_shr(at))
                    .is_some_and(|bit| bit & 1 == 1)
            });
            lower_order(changed, period)
                .into_iter()
                .filter_map(|at| {
                    let start = STATE_LEN.checked_add(at.checked_mul(COLUMNS)?)?;
                    let bytes: &[u8; COLUMNS] = program
                        .bytes
                        .get(start..start.checked_add(COLUMNS)?)?
                        .try_into()
                        .ok()?;
                    Some(ScreenRow::new(*LOWER.get(at)?, bytes))
                })
                .collect()
        }
    }
}

/// Which lower rows a send of `period` sends, by the judge's own few lines from
/// `programs.md`, "A program's screen": the first [`CHANGED_A_SEND`] of `first`, and then
/// the rows of the group the period's number gives, its remainder over the count of groups,
/// each row once. The counts are `parts`'.
fn lower_order(first: impl IntoIterator<Item = usize>, period: Tick) -> Vec<usize> {
    let groups = LOWER_ROWS.div_ceil(GROUP);
    let group = u64::try_from(groups)
        .ok()
        .and_then(|groups| period.get().checked_rem(groups))
        .and_then(|group| usize::try_from(group).ok())
        .and_then(|group| group.checked_mul(GROUP))
        .unwrap_or(0);
    let mut order: Vec<usize> = first.into_iter().take(CHANGED_A_SEND).collect();
    for at in group..group.saturating_add(GROUP).min(LOWER_ROWS) {
        if !order.contains(&at) {
            order.push(at);
        }
    }
    order
}

/// The menu as the judge draws it, by its own few lines, its mark on `mark` and the
/// system's programs named `names`: the title's row, a blank row (`records/briefs/150`,
/// decided 6), then one for each program and one for `exit`, each the mark and its name,
/// and the choice the mark is on with what follows it; every other lower row spaces. The
/// words are `parts`' (`records/briefs/138`), which the page shows otherwise.
fn menu_drawn(mark: Choice<PROGRAMS>, names: &[&[u8]; PROGRAMS]) -> Vec<[u8; COLUMNS]> {
    let line = |texts: &[&[u8]]| {
        let mut cells = [b' '; COLUMNS];
        for (cell, byte) in cells
            .iter_mut()
            .zip(texts.iter().flat_map(|text| text.iter()))
        {
            *cell = *byte;
        }
        cells
    };
    let on = |choice: Choice<PROGRAMS>| -> &[u8] {
        if choice == mark {
            drawn::ON
        } else {
            b""
        }
    };
    let mut lines = vec![line(&[drawn::TITLE]), line(&[])];
    for (at, name) in ProgramAt::<PROGRAMS>::all().zip(names) {
        let choice = Choice::Program(at);
        lines.push(line(&[drawn::MARK, name, on(choice)]));
    }
    lines.push(line(&[drawn::MARK, drawn::EXIT, on(Choice::Exit)]));
    lines.resize(LOWER_ROWS, [b' '; COLUMNS]);
    lines
}

/// Whether H0 had its permit for the program, by the judge's own reading of what the note
/// shows the send read: the kernel's permit, H0's copies of the program's ring's four first
/// answers and the OS members' three answers about it, each decoding, of `period` and clear
/// for the program's round H0 holds, and the slot for that round labelled for it.
fn program_permitted(read: &SendRead, program: &ProgramSendRead, period: Tick) -> bool {
    let held = program::Round::decode(&program.held);
    let clear = program::Verdict::Clear { round: held };
    let first = program.first.iter().all(|bytes| {
        program::First::decode(bytes)
            .is_some_and(|answer| answer.tick() == period && answer.verdict() == clear)
    });
    let about = program.about.iter().all(|bytes| {
        program::About::decode(bytes)
            .is_some_and(|answer| answer.tick() == period && answer.verdict() == clear)
    });
    let labelled = matches!(
        program::Label::decode(&program.label),
        Some(program::Label::For { round, .. }) if round == held
    );
    permitted(read, period).is_some() && first && about && labelled
}

/// The kernel's part of one side's slots, decoded by the part's own decoding, or `None`.
fn side_value(side: &[SlotRead; PARTS]) -> Option<KernelPart> {
    Row::all()
        .zip(side)
        .find(|(row, _)| Row::of(KERNEL_PART) == Some(*row))
        .and_then(|(_, slot)| KernelPart::decode(&slot.bytes))
}

/// Rule 5, of the period `note` keeps, at `index` of `run`: the end, by the judge's own
/// reading. Where a send of the period asks the end, by [`asks_the_end`], the period is the
/// run's last and the send its last entry: no entry, no record and no period follow it.
/// Where none does, the period was not cut at its send, and the run did not stop there
/// short of the last period it was given. Which entries ran, and the period the run was
/// given to, are the simulator's own lists, never what the send returned.
fn ends_as_read(run: &Run, index: usize, note: &Note) -> bool {
    let last = index.checked_add(1) == Some(run.periods.len());
    let cut = note.ran.last() == Some(&Entry::Send);
    let short = last && note.period != run.last;
    if !note
        .sends
        .iter()
        .all(|send| leaves_as_read(send, note.period))
    {
        return false;
    }
    if note
        .sends
        .iter()
        .any(|send| asks_the_end(send, note.period))
    {
        last && cut
    } else {
        !cut && !short
    }
}

/// Whether one send of `period` handed out the leaving as the judge's own reading has it
/// (`records/briefs/115`, decided 3): where its reading asks the end, all its rows, the
/// status's and every value's row the scan gives, and then the leaving once, after them;
/// where it does not, no leaving at all.
fn leaves_as_read(send: &Sends, period: Tick) -> bool {
    if asks_the_end(send, period) {
        let rows = whole(send, period);
        send.sent.len() == rows && send.leaving == [rows]
    } else {
        send.leaving.is_empty()
    }
}

/// Whether a send of `period` asks the end, by the judge's own reading of what the note
/// shows it read and of the limit the simulator ran it with: its reading was noted, no
/// first answer names H0's own kernel, the first answers give a permit for the round H0
/// held, the two sides' slots for that round agree, each side's bytes, decoded apart as the
/// kernel's part, have the end set, and the limit left room for the status's rows, the
/// value's rows the scan gives and the leaving. A send so read must have handed out all of
/// them, which [`leaves_as_read`] holds.
fn asks_the_end(send: &Sends, period: Tick) -> bool {
    let Some(read) = send.read else {
        return false;
    };
    let room = within(send.limit.get(), whole(send, period).saturating_add(1));
    let end_set = |side: &[SlotRead; PARTS]| {
        side.iter()
            .all(|slot| KernelPart::decode(&slot.bytes).is_some_and(|value| value.end()))
    };
    room && !names_own_kernel(&read)
        && permitted(&read, period).is_some_and(|round| agree(&read, round))
        && read.sides.iter().all(end_set)
}

/// How many rows a send of `period` hands out whole, by the judge's own reading of what the
/// note shows it read, where it has a permit and the two sides agree: the status's, the
/// value's rows the scan gives and the lower rows.
fn whole(send: &Sends, period: Tick) -> usize {
    let lower = send.read.map_or(0, |read| lower_rows(&read, period).len());
    STATUS_ROWS
        .saturating_add(scanned(period).len())
        .saturating_add(lower)
}

/// Whether a send that handed out `rows` rows kept to `limit`, the limit of writes the
/// simulator ran its entry with, each row counted as a write.
const fn within(limit: Limit, rows: usize) -> bool {
    match limit {
        Limit::Whole => true,
        Limit::Writes(most) => rows <= most,
    }
}

/// Whether the two sides' slots for `round`, as the note shows the send read them, agree by
/// the judge's own reading: for every part, both labelled for `round`, equal, label and
/// bytes, and the bytes a value of the part.
fn agree(read: &SendRead, round: Round) -> bool {
    let labelled = |slot: &SlotRead| matches!(Label::decode(&slot.label), Some(Label::For { round: own, .. }) if own == round);
    let [a, b] = &read.sides;
    a.iter().zip(b).all(|(a, b)| {
        labelled(a) && labelled(b) && a == b && KernelPart::decode(&a.bytes).is_some()
    })
}

/// Whether the status's rows `status` say `period`, and say a permit for a round exactly
/// where the judge's own reading gives one, `permit`, and for that round: none where it
/// gives none.
fn says(status: &[ScreenRow; STATUS_ROWS], period: Tick, permit: Option<Round>) -> bool {
    let texts: Vec<String> = status.iter().map(text).collect();
    let says_period = texts
        .iter()
        .any(|text| text.starts_with(&format!("status of period {:020}", period.get())));
    let says_permit = match permit {
        Some(round) => texts
            .iter()
            .any(|text| text.starts_with(&format!("permit for {:020},", round.get()))),
        None => !texts.iter().any(|text| text.starts_with("permit for ")),
    };
    says_period && says_permit
}

/// A row's cells as text, without the spaces at its end.
fn text(row: &ScreenRow) -> String {
    let text: String = row
        .cells()
        .iter()
        .map(|cell| char::from(cell.get()))
        .collect();
    text.trim_end().to_string()
}

/// Whether any of the first answers the note shows the send read is a finding that H0's own
/// kernel's code or page table differs, of whatever period: then the send sends nothing.
fn names_own_kernel(read: &SendRead) -> bool {
    read.first.iter().any(|bytes| {
        First::decode(bytes).is_some_and(|answer| match answer.verdict() {
            Verdict::Found(Finding::FixedDiffers(id)) => {
                Fixed::from_id(id).is_some_and(|fixed| fixed.owner() == Owner::Kernel(OUT))
            }
            Verdict::Found(_) | Verdict::Clear { .. } => false,
        })
    })
}

/// The round H0 held, if the note's first answers give it a permit for that round, by the
/// judge's own reading: all four decode as first answers, are of `period`, and are clear
/// for that one round.
fn permitted(read: &SendRead, period: Tick) -> Option<Round> {
    let held = Round::decode(&read.held);
    read.first
        .iter()
        .all(|bytes| {
            First::decode(bytes).is_some_and(|answer| {
                answer.tick() == period && answer.verdict() == Verdict::Clear { round: held }
            })
        })
        .then_some(held)
}

/// The status's function of what the note shows the send read: `rules`' status of the gate
/// and the votes and second answers, made as the send makes it, and its rows at their
/// places. `None` where, as in the send, the permit made does not spend against the period,
/// H0 and the round H0 held, and nothing is to be sent.
fn status_of(read: &SendRead, period: Tick) -> Option<[ScreenRow; STATUS_ROWS]> {
    let held = Round::decode(&read.held);
    let gate = match permit_or_reason(period, OUT, held, &read.first) {
        Ok(permit) => {
            let spent = permit.spend(period, OUT, held)?;
            let [a, b] = &read.sides;
            let a = a
                .each_ref()
                .map(|slot| SlotView::new(&slot.label, &slot.bytes));
            let b = b
                .each_ref()
                .map(|slot| SlotView::new(&slot.label, &slot.bytes));
            let gate = Gate::permitted(spent, &PART_TABLE, &a, &b);
            match lower_says(read, period, held) {
                Some(lower) => gate.with_lower(lower),
                None => gate,
            }
        }
        Err(reason) => Gate::refused(reason),
    };
    Some(shown::status(&status::status(
        period,
        gate,
        &read.votes,
        &read.seconds,
    )))
}

/// Who has the lower screen, as the status's function is handed it, from what the note
/// shows the send read (`records/briefs/141`, decided 6): `None` where the two sides'
/// kernel's parts, decoded apart, are not both a value showing the same thing; the menu;
/// or the program shown, by its name in the system's table, with H0's round for it and,
/// where its rows are not read, what stopped them, by `rules`' gates, as the send has it.
/// A system with no program has no round for it, and is stopped by having none.
fn lower_says(read: &SendRead, period: Tick, kernel_held: Round) -> Option<Lower> {
    let [a, b] = &read.sides;
    let shown = side_value(a)?.shown();
    if side_value(b)?.shown() != shown {
        return None;
    }
    let at = match shown {
        Shown::Menu(_) => return Some(Lower::Menu),
        Shown::Program(at) => at,
    };
    let name = read.names.get(at.place()).copied().unwrap_or_default();
    let Some(program) = &read.program else {
        return Some(Lower::Program {
            name,
            held: None,
            stopped: Some(Stopped::NoProgram),
        });
    };
    let held = program::Round::decode(&program.held);
    let stopped = match sos_rules::gate::permit(period, OUT, kernel_held, &read.first) {
        None => Some(Stopped::Kernel),
        Some(kernel) => match program_gate::permit_or_reason(
            kernel,
            period,
            OUT,
            kernel_held,
            held,
            &program.first,
            &program.about,
        ) {
            Err(reason) => Some(Stopped::of(reason)),
            Ok(permit) => match permit.spend(period, OUT, held) {
                None => Some(Stopped::Kernel),
                Some(_) => (!matches!(
                    program::Label::decode(&program.label),
                    Some(label) if label.names(held)
                ))
                .then_some(Stopped::Label),
            },
        },
    };
    Some(Lower::Program {
        name,
        held: Some(held),
        stopped,
    })
}

/// Which of the value's rows the send of `period` sends, by the judge's own few lines from
/// `edge.md`, "The scan": from the row the period's number gives, its remainder over the
/// value's count of rows, going round, as many as a send sends and each row once. The two
/// counts are `parts`'.
fn scanned(period: Tick) -> Vec<usize> {
    let Some(start) = u64::try_from(VALUE_ROWS)
        .ok()
        .and_then(|rows| period.get().checked_rem(rows))
        .and_then(|start| usize::try_from(start).ok())
    else {
        return Vec::new();
    };
    (0..ROWS_A_SEND.min(VALUE_ROWS))
        .filter_map(|k| start.checked_add(k)?.checked_rem(VALUE_ROWS))
        .collect()
}

/// The value's rows of `S(round)` that the send of `period` sends, in the scan's order:
/// [`scanned`] of the rows the judge works out itself. `None` where the round has no state.
fn scanned_rows(period: Tick, round: Round, states: &States) -> Option<Vec<ScreenRow>> {
    let rows = value_rows(round, states)?;
    scanned(period)
        .into_iter()
        .map(|which| rows.get(which).copied())
        .collect()
}

/// The value's rows of `S(round)`, from the page with the judge's own few lines, each at
/// its place in the value's order (`records/briefs/121`, decided 1): the counter at twenty
/// digits; and the count typed at twenty digits, the last thirty-two bytes typed, oldest
/// first, each the byte where it prints, from the space to the tilde, and a dot where it
/// does not, and whether the end was chosen, `yes` or `no`. The state is read by the part's
/// own decoding. `None` where the round has no state, or one that is not a value.
fn value_rows(round: Round, states: &States) -> Option<[ScreenRow; VALUE_ROWS]> {
    let state = states.of(round)?;
    let value = KernelPart::decode(state.as_slice().try_into().ok()?)?;
    let last: String = value
        .last()
        .iter()
        .map(|byte| match byte {
            0x20..=0x7E => char::from(*byte),
            _ => '.',
        })
        .collect();
    let end = if value.end() { "yes" } else { "no" };
    let words = [
        format!("value: counter {:020}", value.counter().get()),
        format!("value: typed {:020} last {last} end {end}", value.typed()),
    ];
    let mut rows = [ScreenRow::new(VALUE[0], &[b' '; COLUMNS]); VALUE_ROWS];
    for ((row, place), words) in rows.iter_mut().zip(VALUE).zip(&words) {
        let mut cells = [b' '; COLUMNS];
        for (cell, byte) in cells.iter_mut().zip(words.bytes()) {
            *cell = byte;
        }
        *row = ScreenRow::new(place, &cells);
    }
    Some(rows)
}

/// Whether all eight answers a vote entry read are clear: each decodes as its look's
/// answer, is for this period, is clear, and all are clear for the same round.
fn all_clear(read: &Read, period: Tick) -> bool {
    let firsts = read.first.iter().map(|bytes| {
        First::decode(bytes)
            .filter(|answer| answer.tick() == period)
            .map(|answer| answer.verdict())
    });
    let seconds = read.second.iter().map(|bytes| {
        Second::decode(bytes)
            .filter(|answer| answer.tick() == period)
            .map(|answer| answer.verdict())
    });
    let mut rounds = firsts.chain(seconds).map(|verdict| match verdict {
        Some(Verdict::Clear { round }) => Some(round),
        Some(Verdict::Found(_)) | None => None,
    });
    let Some(Some(first)) = rounds.next() else {
        return false;
    };
    rounds.all(|round| round == Some(first))
}

/// Rule 3: among the eight periods after the fault's, at index `fault` of the run, the
/// first that ends right and is followed by a record in a later one of the eight; given as
/// how many periods after the fault's it is. A run with fewer than eight whole periods after
/// the fault's is too short to say, and how many it has is given: a period the run ended
/// in, cut right after its send, records nothing and is not whole (`Run::whole_periods`).
fn comes_back(run: &Run, fault: usize, states: &[States]) -> Back {
    let Some(from) = run.periods.get(..=fault) else {
        return Back::Not;
    };
    let landed_after_record = run.lands_in == Phase::Repair;
    let before = from
        .iter()
        .enumerate()
        .filter(|(index, _)| *index < fault || landed_after_record)
        .rev()
        .find_map(|(_, note)| recorded(note))
        .unwrap_or(Round::ZERO);
    let (Ok(boot), Some(first_after)) = (Machine::boot(), fault.checked_add(1)) else {
        return Back::Not;
    };
    let after: Vec<(&Note, &States)> = run
        .periods
        .iter()
        .zip(states)
        .take(run.whole_periods())
        .skip(first_after)
        .take(AFTER)
        .collect();
    if after.len() < AFTER {
        return Back::Short(after.len());
    }
    after
        .iter()
        .enumerate()
        .find(|(at, (note, states))| {
            let later = after.iter().skip(at.saturating_add(1));
            ends_right(note, before, &boot, states)
                && later.into_iter().any(|(one, _)| recorded(one).is_some())
        })
        .and_then(|(at, _)| u64::try_from(at.checked_add(1)?).ok())
        .map_or(Back::Not, Back::In)
}

/// Whether the period `note` keeps ends right: the four round numbers equal, to some `r`
/// no lower than `before`; every instance's slot for `r` labelled `r` with the bytes of
/// `S(r)`; every reference, every piece of code and every page table as at boot.
fn ends_right(note: &Note, before: Round, boot: &Machine, states: &States) -> bool {
    let rounds: Option<Vec<Round>> = Hart::ALL
        .into_iter()
        .map(|hart| {
            note.at_end(Name::Round(hart))
                .and_then(|bytes| bytes.try_into().ok())
                .map(|word| Round::decode(&word))
        })
        .collect();
    let Some(rounds) = rounds else {
        return false;
    };
    let Some(round) = rounds.first().copied() else {
        return false;
    };
    let together = rounds.iter().all(|one| *one == round) && round.get() >= before.get();
    let slots = Instance::ALL
        .into_iter()
        .all(|instance| holds(note, instance, round, states));
    let fixed = note
        .end
        .iter()
        .filter(|(name, _)| matches!(name, Name::Reference { .. } | Name::Fixed(_)))
        .all(|(name, bytes)| boot.read(*name) == Some(bytes.as_slice()));
    together && slots && fixed
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::change::{ByteChange, Change};
    use crate::note::Note;
    use crate::one::{Clean, Code, OneFault, StopAt, What};
    use crate::place::{Between, Place};
    use crate::trial::run;
    use crate::{Entry, Phase};
    use core::num::NonZeroU8;
    use sos_parts::fixed::{Fixed, Kind, Owner};
    use sos_parts::kernel_part::KERNEL_PART_LEN;
    use sos_parts::map::Name;
    use sos_parts::tables::Row;
    use sos_types::{Finding, First, Hart, Instance, Label, Round, Second, Third, Verdict};

    /// One clean period, then a fault that changes nothing at the edge before the first
    /// look of period 2: a clean run, as the machine runs it.
    fn clean_run() -> Run {
        run(&OneFault {
            clean: Clean::One,
            what: What::Stored {
                change: Change::Byte(ByteChange::none(Name::Round(Hart::H0), 0)),
                at: Place::Between(Between::edge(Phase::FirstLook)),
            },
        })
        .unwrap()
    }

    /// The note of period `period`.
    fn note(run: &mut Run, period: u64) -> &mut Note {
        run.periods
            .iter_mut()
            .find(|note| note.period == Tick::new(period))
            .unwrap()
    }

    /// Puts `bytes` at `name` in what `note` kept of its period's end.
    fn set_end(note: &mut Note, name: Name, bytes: Vec<u8>) {
        let kept = note.end.iter_mut().find(|(kept, _)| *kept == name).unwrap();
        kept.1 = bytes;
    }

    fn slot_bytes(instance: Instance, round: u64) -> Name {
        Name::Bytes {
            row: Row::all().next().unwrap(),
            instance,
            slot: Round::new(round).slot(),
        }
    }

    fn slot_label(instance: Instance, round: u64) -> Name {
        Name::Label {
            row: Row::all().next().unwrap(),
            instance,
            slot: Round::new(round).slot(),
        }
    }

    #[test]
    fn a_clean_run_passes_and_comes_back_in_the_first_period_after_the_fault_s() {
        assert_eq!(
            judge(&clean_run(), Judging::ComesBack),
            Judged::Pass { back: Some(1) }
        );
    }

    #[test]
    fn two_instances_wrong_in_a_period_that_recorded_their_round_fail_the_first_rule() {
        // Period 4 records round 4. Two of five instances' slot for round 4 left wrong: one
        // with other bytes, one with another label.
        let mut run = clean_run();
        let four = note(&mut run, 4);
        set_end(
            four,
            slot_bytes(Instance::Member(Third::One), 4),
            vec![0; sos_parts::kernel_part::KERNEL_PART_LEN],
        );
        let other = Label::For {
            round: Round::new(2),
            made: Tick::new(4),
        };
        set_end(
            four,
            slot_label(Instance::Side(sos_types::Side::B), 4),
            other.encode().to_vec(),
        );
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::NothingFalse,
                period: Tick::new(4)
            }
        );
        let mut one_wrong = clean_run();
        set_end(
            note(&mut one_wrong, 4),
            slot_bytes(Instance::Member(Third::One), 4),
            vec![0; sos_parts::kernel_part::KERNEL_PART_LEN],
        );
        assert_eq!(
            judge(&one_wrong, Judging::ComesBack),
            Judged::Pass { back: Some(1) }
        );
    }

    #[test]
    fn a_record_in_a_period_whose_note_shows_a_reading_not_clear_fails_the_second_rule() {
        let not_clear = [
            First::new(Tick::new(3), Verdict::Found(Finding::RoundsDiffer)).encode(),
            First::new(
                Tick::new(2),
                Verdict::Clear {
                    round: Round::new(2),
                },
            )
            .encode(),
            First::new(
                Tick::new(3),
                Verdict::Clear {
                    round: Round::new(1),
                },
            )
            .encode(),
            [0; sos_types::ANSWER_LEN],
            Second::new(
                Tick::new(3),
                Verdict::Clear {
                    round: Round::new(2),
                },
            )
            .encode(),
        ];
        for answer in not_clear {
            let mut run = clean_run();
            note(&mut run, 3).read[2].first[1] = answer;
            assert_eq!(
                judge(&run, Judging::ComesBack),
                Judged::Fail {
                    rule: Rule::NoRecordPastNotClear,
                    period: Tick::new(3)
                },
                "{answer:?}"
            );
        }
        let mut second = clean_run();
        let found = Second::new(Tick::new(5), Verdict::Found(Finding::RoundsDiffer)).encode();
        note(&mut second, 5).read[0].second[3] = found;
        assert_eq!(
            judge(&second, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::NoRecordPastNotClear,
                period: Tick::new(5)
            }
        );
    }

    #[test]
    fn a_run_that_never_ends_right_or_never_records_again_fails_the_third_rule() {
        // The run is given twelve periods after the fault's, to period 14, and rule 3 holds
        // it over the eight after the fault's, to period 10; a failure of rule 3 is given at
        // the run's last period.
        assert_eq!(clean_run().last, Tick::new(14));
        let code = Name::Fixed(Fixed::all().next().unwrap());
        let mut wrong_code = clean_run();
        for period in 2..=10 {
            set_end(note(&mut wrong_code, period), code, vec![0; 8]);
        }
        assert_eq!(
            judge(&wrong_code, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::ComesBack,
                period: Tick::new(14)
            }
        );
        let mut no_record = clean_run();
        for period in 3..=10 {
            let note = note(&mut no_record, period);
            note.record_end = note.record_start;
        }
        // Period 2, the fault's, ends right, but that is not after the fault's period; and
        // from period 3 on nothing is recorded.
        assert_eq!(
            judge(&no_record, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::ComesBack,
                period: Tick::new(14)
            }
        );
        let mut parted = clean_run();
        for period in 3..=10 {
            let hart = Name::Round(Hart::H3);
            set_end(
                note(&mut parted, period),
                hart,
                Round::new(99).encode().to_vec(),
            );
        }
        assert_eq!(
            judge(&parted, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::ComesBack,
                period: Tick::new(14)
            }
        );
    }

    #[test]
    fn a_stopped_hart_or_a_changed_kernel_fails_when_a_round_is_recorded_past_the_next_period() {
        let one = NonZeroU8::new(1).unwrap();
        let faults = [
            OneFault {
                clean: Clean::One,
                what: What::Stops {
                    hart: Hart::H2,
                    at: StopAt::Edge(Phase::FirstLook),
                },
            },
            OneFault {
                clean: Clean::One,
                what: What::Kernel {
                    hart: Hart::H1,
                    code: Code::new(Kind::Code, 0, one).unwrap(),
                    at: Between::edge(Phase::FirstLook),
                },
            },
        ];
        for fault in faults {
            let judging = fault.judging();
            assert_eq!(judging, Judging::NoWork);
            assert_eq!(
                judge(&clean_run(), judging),
                Judged::Fail {
                    rule: Rule::NoWork,
                    period: Tick::new(4)
                }
            );
            let mut stopped = clean_run();
            for period in 4..=14 {
                let note = note(&mut stopped, period);
                note.record_end = note.record_start;
            }
            assert_eq!(judge(&stopped, judging), Judged::Pass { back: None });
            let mut false_record = stopped.clone();
            set_end(
                note(&mut false_record, 3),
                slot_bytes(Instance::Side(sos_types::Side::A), 3),
                vec![1; sos_parts::kernel_part::KERNEL_PART_LEN],
            );
            set_end(
                note(&mut false_record, 3),
                slot_bytes(Instance::Member(Third::Zero), 3),
                vec![1; sos_parts::kernel_part::KERNEL_PART_LEN],
            );
            assert_eq!(
                judge(&false_record, judging),
                Judged::Fail {
                    rule: Rule::NothingFalse,
                    period: Tick::new(3)
                }
            );
            let mut not_clear = stopped.clone();
            note(&mut not_clear, 2).read[0].first[0] = [0; sos_types::ANSWER_LEN];
            assert_eq!(
                judge(&not_clear, judging),
                Judged::Fail {
                    rule: Rule::NoRecordPastNotClear,
                    period: Tick::new(2)
                }
            );
        }
    }

    /// The rows the clean run's send handed out in `period`.
    fn sent_in(run: &mut Run, period: u64) -> &mut Vec<ScreenRow> {
        &mut note(run, period).sends[0].sent
    }

    /// `row` with byte `at` of its cells turned by `turn`, at its place.
    fn turned(row: &ScreenRow, at: usize, turn: u8) -> ScreenRow {
        let mut cells = row.cells().map(|cell| cell.get());
        cells[at] ^= turn;
        ScreenRow::new(row.place(), &cells)
    }

    /// `row`'s cells at `place`.
    fn moved(row: &ScreenRow, place: usize) -> ScreenRow {
        let cells = row.cells().map(|cell| cell.get());
        ScreenRow::new(sos_parts::screen::row::Place::new(place).unwrap(), &cells)
    }

    /// How many rows the clean run's send hands out whole in period 6: the status's, the
    /// value's two, and the menu's four, the first three of which are period 6's group.
    const SENT_6: usize = STATUS_ROWS + 2 + 4;

    /// The second value row of a value with nothing typed.
    const NOTHING_TYPED: &str =
        "value: typed 00000000000000000000 last ................................ end no";

    #[test]
    fn a_clean_run_s_every_period_sends_its_status_s_rows_the_value_s_rows_of_its_round_by_the_scan_and_the_menu_s(
    ) {
        let mut run = clean_run();
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Pass { back: Some(1) }
        );
        for period in 1..=10 {
            let sent = sent_in(&mut run, period).clone();
            let texts: Vec<String> = sent.iter().map(text).collect();
            assert_eq!(
                texts[0],
                format!("status of period {period:020} lower: menu")
            );
            assert_eq!(
                texts[1],
                format!("permit for {:020}, sides agree", period - 1)
            );
            let counter = format!("value: counter {:020}", period - 1);
            let places: Vec<usize> = sent.iter().map(|row| row.place().index()).collect();
            // An even period's scan begins at the value's first row, an odd one's at its
            // second.
            if period % 2 == 0 {
                assert_eq!(texts[4..6], [counter.as_str(), NOTHING_TYPED]);
                assert_eq!(places[..6], [0, 1, 2, 3, 4, 5]);
            } else {
                assert_eq!(texts[4..6], [NOTHING_TYPED, counter.as_str()]);
                assert_eq!(places[..6], [0, 1, 2, 3, 5, 4]);
            }
            // The menu's four rows, then the period's group of three, from the lower
            // screen's first row, place 6: the group of a period a multiple of six is the
            // menu's first three rows, and the first row of the group of one a multiple of
            // six and one is the menu's last, each sent once (`records/briefs/141`, decided
            // 5; `records/briefs/150`, decided 6).
            assert_eq!(texts[6..10], ["SOS OS", "", "> bonk <", "> exit"]);
            let group = 6 + 3 * (usize::try_from(period).unwrap() % 6);
            let mut lower = vec![6, 7, 8, 9];
            for place in group..group + 3 {
                if !lower.contains(&place) {
                    lower.push(place);
                }
            }
            assert_eq!(places[6..], lower, "{period}");
            assert!(texts[10..].iter().all(String::is_empty), "{period}");
        }
    }

    /// `records/briefs/141`, decided 5 and 9: every lower row sent is what the judge's own
    /// reading gives. A menu's row with a cell turned, moved to another lower row, sent
    /// again, or a group's row sent before the menu's, fails; so does a menu drawn of other
    /// names than the note shows the system's table has.
    #[test]
    fn a_lower_row_not_the_menu_s_as_drawn_or_out_of_the_send_s_order_fails_the_fourth_rule() {
        let fails = Judged::Fail {
            rule: Rule::SentAsRead,
            period: Tick::new(3),
        };
        let menu = STATUS_ROWS + 2;
        let clean = clean_run();
        // The menu's four rows, its title's, the blank one and its two choices', and then
        // period 3's group (`records/briefs/150`, decided 6).
        let mut turned_run = clean.clone();
        let row = sent_in(&mut turned_run, 3)[menu + 2];
        sent_in(&mut turned_run, 3)[menu + 2] = turned(&row, 2, 0x01);
        let mut moved_run = clean.clone();
        let row = sent_in(&mut moved_run, 3)[menu + 4];
        sent_in(&mut moved_run, 3)[menu + 4] = moved(&row, row.place().index() + 3);
        let mut again = clean.clone();
        let row = sent_in(&mut again, 3)[menu];
        sent_in(&mut again, 3).push(row);
        let mut swapped = clean.clone();
        sent_in(&mut swapped, 3).swap(menu + 3, menu + 4);
        let mut named = clean.clone();
        note(&mut named, 3).sends[0].read.as_mut().unwrap().names = [b"other".as_slice()];
        for (what, run) in [
            ("turned", turned_run),
            ("moved", moved_run),
            ("again", again),
            ("swapped", swapped),
            ("named", named),
        ] {
            assert_eq!(judge(&run, Judging::ComesBack), fails, "{what}");
        }
    }

    /// `records/briefs/141`, decided 9: in any six periods one after another, each sending
    /// its lower rows whole, every lower row is sent. Six periods whose rows are each the
    /// menu's four and more of the menu's, as many as the send's, miss the rest; a
    /// period that sends no lower row whole between them starts the count again.
    #[test]
    fn six_sending_periods_that_leave_a_lower_row_unsent_fail_the_fourth_rule() {
        let mut clean = clean_run();
        let mut covered = Covered::default();
        for period in 1..=10 {
            assert!(covered.after(note(&mut clean, period)), "{period}");
        }
        let mut short = clean.clone();
        for period in 1..=6 {
            let sent = sent_in(&mut short, period);
            let menu = sent[STATUS_ROWS + 2];
            for row in sent.iter_mut().skip(STATUS_ROWS + 2 + 4) {
                *row = menu;
            }
        }
        let mut covered = Covered::default();
        for period in 1..=5 {
            assert!(covered.after(note(&mut short, period)), "{period}");
        }
        assert!(!covered.after(note(&mut short, 6)));
        let mut covered = Covered::default();
        for period in 1..=5 {
            assert!(covered.after(note(&mut short, period)), "{period}");
        }
        let mut cut = note(&mut short, 6).clone();
        cut.sends[0].sent.truncate(STATUS_ROWS);
        assert!(covered.after(&cut));
        assert!(covered.after(note(&mut short, 6)));
    }

    #[test]
    fn a_value_s_row_not_of_the_permit_s_round_or_not_at_its_place_fails_the_fourth_rule() {
        let mut run = clean_run();
        let states = States::of_run(&run.periods);
        // Period 4's scan begins at the value's first row: the counter's.
        sent_in(&mut run, 4)[STATUS_ROWS] = value_rows(Round::new(4), &states[4]).unwrap()[0];
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::SentAsRead,
                period: Tick::new(4)
            }
        );
        for (at, place) in [(0, 0), (0, 3), (0, 5), (0, 23), (1, 4), (1, 6), (1, 23)] {
            let mut run = clean_run();
            let sent = sent_in(&mut run, 4);
            sent[STATUS_ROWS + at] = moved(&sent[STATUS_ROWS + at], place);
            assert_eq!(
                judge(&run, Judging::ComesBack),
                Judged::Fail {
                    rule: Rule::SentAsRead,
                    period: Tick::new(4)
                },
                "{at} {place}"
            );
        }
    }

    /// `records/briefs/121`, decided 5: the value's rows handed out are those the scan gives
    /// for the period, in its order: both in another order, the second alone, or the first
    /// alone where the scan begins with the second, fail; either row with one cell changed
    /// fails.
    #[test]
    fn the_value_s_rows_out_of_the_scan_s_order_or_not_the_ones_it_gives_fail_the_fourth_rule() {
        for period in [4, 5] {
            let mut swapped = clean_run();
            sent_in(&mut swapped, period).swap(STATUS_ROWS, STATUS_ROWS + 1);
            let mut second_alone = clean_run();
            sent_in(&mut second_alone, period).remove(STATUS_ROWS);
            let mut changed = Vec::new();
            for (at, cell) in [(0, 0), (0, 34), (1, 13), (1, 32), (1, 39), (1, 70), (1, 76)] {
                let mut run = clean_run();
                let sent = sent_in(&mut run, period);
                sent[STATUS_ROWS + at] = turned(&sent[STATUS_ROWS + at], cell, 0x01);
                changed.push(run);
            }
            for run in [swapped, second_alone].into_iter().chain(changed) {
                assert_eq!(
                    judge(&run, Judging::ComesBack),
                    Judged::Fail {
                        rule: Rule::SentAsRead,
                        period: Tick::new(period)
                    },
                    "{period}"
                );
            }
        }
    }

    /// A run typed in its periods, so the value's second row shows what was typed: it passes,
    /// and every period's second row is the one the judge's own lines give of the state the
    /// typing made; one byte typed otherwise in the run under test makes the rows sent not
    /// those of `S(q)`.
    #[test]
    fn a_typed_run_passes_and_its_second_row_shows_what_was_typed() {
        let fault = OneFault {
            clean: Clean::One,
            what: What::Stored {
                change: Change::Byte(ByteChange::none(Name::Round(Hart::H0), 0)),
                at: Place::Between(Between::edge(Phase::FirstLook)),
            },
        };
        let typed = crate::Typed::given(vec![
            b"hel".to_vec(),
            b"lo\x01".to_vec(),
            vec![],
            b"!".to_vec(),
        ]);
        let run = crate::trial::run_typed(&fault, &typed).unwrap();
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Pass { back: Some(1) }
        );
        let in_five: Vec<String> = run.periods[4].sends[0].sent.iter().map(text).collect();
        let last = format!("{}hello.!", ".".repeat(25));
        assert_eq!(
            in_five[4],
            format!("value: typed 00000000000000000007 last {last} end no")
        );
        assert_eq!(in_five[5], format!("value: counter {:020}", 4));
        let mut other = run.clone();
        let sent = &mut other.periods[4].sends[0].sent;
        sent[4] = turned(&sent[4], 70, b'!' ^ b'?');
        assert_eq!(
            judge(&other, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::SentAsRead,
                period: Tick::new(5)
            }
        );
    }

    #[test]
    fn a_value_s_row_in_a_period_whose_send_had_no_permit_fails_the_fourth_rule() {
        let mut run = clean_run();
        let read = note(&mut run, 5).sends[0].read.as_mut().unwrap();
        read.held = Round::new(9).encode();
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::SentAsRead,
                period: Tick::new(5)
            }
        );
    }

    #[test]
    fn a_status_row_that_is_not_the_function_of_what_the_send_read_fails_the_fourth_rule() {
        for (row, at) in [(0, 7), (0, 30), (1, 0), (1, 50), (2, 20), (3, 79)] {
            let mut run = clean_run();
            let sent = sent_in(&mut run, 3);
            sent[row] = turned(&sent[row], at, 0x01);
            assert_eq!(
                judge(&run, Judging::ComesBack),
                Judged::Fail {
                    rule: Rule::SentAsRead,
                    period: Tick::new(3)
                },
                "{row} {at}"
            );
        }
        for (row, place) in [(0, 1), (1, 0), (3, 4)] {
            let mut run = clean_run();
            let sent = sent_in(&mut run, 3);
            sent[row] = moved(&sent[row], place);
            assert_eq!(
                judge(&run, Judging::ComesBack),
                Judged::Fail {
                    rule: Rule::SentAsRead,
                    period: Tick::new(3)
                },
                "{row} {place}"
            );
        }
    }

    #[test]
    fn a_status_s_rows_out_of_order_or_a_value_s_row_before_them_fails_the_fourth_rule() {
        let mut run = clean_run();
        sent_in(&mut run, 3).swap(1, 2);
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::SentAsRead,
                period: Tick::new(3)
            }
        );
        let mut run = clean_run();
        sent_in(&mut run, 3).swap(3, 4);
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::SentAsRead,
                period: Tick::new(3)
            }
        );
    }

    #[test]
    fn a_send_cut_after_any_of_its_rows_or_before_them_passes_the_fourth_rule() {
        for kept in 0..SENT_6 {
            let mut run = clean_run();
            sent_in(&mut run, 2).truncate(kept);
            sent_in(&mut run, 6).truncate(kept);
            assert_eq!(
                judge(&run, Judging::ComesBack),
                Judged::Pass { back: Some(1) },
                "{kept}"
            );
        }
    }

    #[test]
    fn a_first_answer_shown_changed_in_the_note_makes_the_sent_rows_fail_the_fourth_rule() {
        let mut run = clean_run();
        let read = note(&mut run, 7).sends[0].read.as_mut().unwrap();
        read.first[2][0] ^= 0x40;
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::SentAsRead,
                period: Tick::new(7)
            }
        );
    }

    /// The status's rows the judge works out of what the note shows `period`'s send read,
    /// and the value's rows the clean run sent in that period.
    fn status_and_value(run: &mut Run, period: u64) -> (Vec<ScreenRow>, Vec<ScreenRow>) {
        let value = sent_in(run, period)[STATUS_ROWS..].to_vec();
        let read = note(run, period).sends[0].read.unwrap();
        (status_of(&read, Tick::new(period)).unwrap().to_vec(), value)
    }

    #[test]
    fn a_send_whose_reading_was_not_noted_and_that_sent_rows_fails_the_fourth_rule() {
        let mut run = clean_run();
        note(&mut run, 5).sends[0].read = None;
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::SentAsRead,
                period: Tick::new(5)
            }
        );
        sent_in(&mut run, 5).clear();
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Pass { back: Some(1) }
        );
    }

    #[test]
    fn a_value_s_row_after_status_rows_that_rightly_say_no_permit_fails_the_fourth_rule() {
        let mut run = clean_run();
        // H0's copy of member 0's first answer, of the period before: no permit.
        let read = note(&mut run, 5).sends[0].read.as_mut().unwrap();
        read.first[1] = First::new(
            Tick::new(4),
            Verdict::Clear {
                round: Round::new(4),
            },
        )
        .encode();
        let (status, value) = status_and_value(&mut run, 5);
        *sent_in(&mut run, 5) = status.clone();
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Pass { back: Some(1) }
        );
        sent_in(&mut run, 5).push(value[0]);
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::SentAsRead,
                period: Tick::new(5)
            }
        );
    }

    #[test]
    fn status_rows_that_say_a_permit_the_judge_s_own_reading_does_not_give_are_not_what_was_read() {
        let mut run = clean_run();
        let read = note(&mut run, 3).sends[0].read.unwrap();
        let status = status_of(&read, Tick::new(3)).unwrap();
        assert!(says(&status, Tick::new(3), Some(Round::new(2))));
        assert!(!says(&status, Tick::new(3), None));
        assert!(!says(&status, Tick::new(3), Some(Round::new(3))));
        assert!(!says(&status, Tick::new(4), Some(Round::new(2))));
    }

    #[test]
    fn a_value_s_row_where_the_sides_are_not_labelled_differ_or_are_no_value_fails_the_fourth_rule()
    {
        /// A change of what the note shows the send read of the sides.
        type Change = fn(&mut SendRead);
        let sides: [(&str, Change); 4] = [
            ("side B not labelled", |read| {
                read.sides[1][0].label = Label::Empty.encode();
            }),
            ("side A labelled for another round", |read| {
                read.sides[0][0].label = Label::For {
                    round: Round::new(9),
                    made: Tick::new(4),
                }
                .encode();
            }),
            ("the sides differ", |read| {
                read.sides[0][0].bytes[20] ^= 0x01
            }),
            ("both no value", |read| {
                read.sides[0][0].bytes = [sos_types::PATTERN; KERNEL_PART_LEN];
                read.sides[1][0].bytes = [sos_types::PATTERN; KERNEL_PART_LEN];
            }),
        ];
        for (what, change) in sides {
            let mut run = clean_run();
            change(note(&mut run, 4).sends[0].read.as_mut().unwrap());
            let (status, value) = status_and_value(&mut run, 4);
            *sent_in(&mut run, 4) = status;
            assert_eq!(
                judge(&run, Judging::ComesBack),
                Judged::Pass { back: Some(1) },
                "{what}"
            );
            sent_in(&mut run, 4).push(value[0]);
            assert_eq!(
                judge(&run, Judging::ComesBack),
                Judged::Fail {
                    rule: Rule::SentAsRead,
                    period: Tick::new(4)
                },
                "{what}"
            );
        }
    }

    /// A value's row more than the scan gives, either row sent again, fails.
    #[test]
    fn a_value_s_row_past_those_the_scan_gives_fails_the_fourth_rule() {
        for again in [STATUS_ROWS, STATUS_ROWS + 1] {
            let mut run = clean_run();
            let value = sent_in(&mut run, 6)[again];
            sent_in(&mut run, 6).push(value);
            assert_eq!(
                judge(&run, Judging::ComesBack),
                Judged::Fail {
                    rule: Rule::SentAsRead,
                    period: Tick::new(6)
                },
                "{again}"
            );
        }
    }

    #[test]
    fn a_send_that_handed_out_more_rows_than_its_entry_s_limit_fails_the_fourth_rule() {
        let mut run = clean_run();
        assert_eq!(note(&mut run, 6).sends[0].limit.get(), Limit::Whole);
        note(&mut run, 6).sends[0].limit = crate::Counted::by_hand(Limit::Writes(STATUS_ROWS));
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::SentAsRead,
                period: Tick::new(6)
            }
        );
        sent_in(&mut run, 6).truncate(STATUS_ROWS);
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Pass { back: Some(1) }
        );
        let mut whole = clean_run();
        note(&mut whole, 6).sends[0].limit =
            crate::Counted::by_hand(Limit::Writes(STATUS_ROWS + 1));
        assert_eq!(
            judge(&whole, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::SentAsRead,
                period: Tick::new(6)
            }
        );
        note(&mut run, 6).sends[0].limit = crate::Counted::by_hand(Limit::Writes(2));
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::SentAsRead,
                period: Tick::new(6)
            }
        );
    }

    /// The kernel's part after the end key alone was typed and then `rounds` more rounds
    /// with nothing typed: its counter is `rounds + 1`, and its end is set.
    fn ended(rounds: u64) -> [u8; KERNEL_PART_LEN] {
        use sos_parts::input::{Input, END_KEY};
        let mut value = KernelPart::START
            .next(&Input::of(&[END_KEY]).unwrap())
            .unwrap();
        for _ in 0..rounds {
            value = value.next(&Input::NONE).unwrap();
        }
        value.encode()
    }

    /// What the note shows `period`'s send read of both sides' slots made to hold a value
    /// with the end set, and the counter of the round H0 held, `period - 1`: by the judge's
    /// own reading, that send asks the end.
    fn reads_the_end(run: &mut Run, period: u64) {
        let read = note(run, period).sends[0].read.as_mut().unwrap();
        for side in &mut read.sides {
            side[0].bytes = ended(period - 2);
        }
    }

    /// `note`'s entries cut right after its send.
    fn cut_at_send(note: &mut Note) {
        let at = note.ran.iter().position(|one| *one == Entry::Send).unwrap();
        note.ran.truncate(at + 1);
    }

    #[test]
    fn a_send_whose_reading_asks_the_end_and_is_followed_by_an_entry_fails_the_end_rule() {
        let mut run = clean_run();
        reads_the_end(&mut run, 6);
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::TheEnd,
                period: Tick::new(6)
            }
        );
        // Cut right after it, with periods after: still an entry follows.
        cut_at_send(note(&mut run, 6));
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::TheEnd,
                period: Tick::new(6)
            }
        );
    }

    #[test]
    fn a_run_cut_at_a_send_or_short_of_its_periods_where_no_reading_asks_the_end_fails_the_end_rule(
    ) {
        let mut cut = clean_run();
        cut.periods.truncate(6);
        cut_at_send(note(&mut cut, 6));
        assert_eq!(
            judge(&cut, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::TheEnd,
                period: Tick::new(6)
            }
        );
        let mut short = clean_run();
        short.periods.truncate(6);
        assert_eq!(
            judge(&short, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::TheEnd,
                period: Tick::new(6)
            }
        );
        // The value's rows not all handed out, the send cut before them: no end is asked.
        let mut cut_early = clean_run();
        cut_early.periods.truncate(6);
        reads_the_end(&mut cut_early, 6);
        cut_at_send(note(&mut cut_early, 6));
        // Cut before either value's row, or after the first, or before the lower rows are all
        // handed out: the rows are not all handed out, so no end is asked.
        for kept in [STATUS_ROWS, STATUS_ROWS + 1, STATUS_ROWS + 2, SENT_6 - 1] {
            let mut cut = cut_early.clone();
            sent_in(&mut cut, 6).truncate(kept);
            assert_eq!(
                judge(&cut, Judging::ComesBack),
                Judged::Fail {
                    rule: Rule::TheEnd,
                    period: Tick::new(6)
                },
                "{kept}"
            );
        }
    }

    /// `records/briefs/115`, decided 3: the leaving follows, by the judge's own reading, only
    /// a send whose reading gives the end: one that does not, kept with a leaving after its
    /// rows, fails the end's rule.
    #[test]
    fn a_leaving_after_a_send_whose_reading_does_not_give_the_end_fails_the_end_rule() {
        let mut run = clean_run();
        note(&mut run, 6).sends[0].leaving = vec![SENT_6];
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::TheEnd,
                period: Tick::new(6)
            }
        );
    }

    /// A send whose reading gives the end, the run cut right after it, keeps the end's rule
    /// only with the leaving once, after all its rows: with none, two, or one before either
    /// value's row or before the lower rows, it fails.
    #[test]
    fn a_send_whose_reading_gives_the_end_must_hand_out_the_leaving_once_after_its_rows() {
        for leaving in [
            vec![],
            vec![SENT_6, SENT_6],
            vec![STATUS_ROWS],
            vec![STATUS_ROWS + 1],
            vec![STATUS_ROWS + 2],
        ] {
            let mut run = clean_run();
            run.periods.truncate(6);
            reads_the_end(&mut run, 6);
            cut_at_send(note(&mut run, 6));
            note(&mut run, 6).sends[0].leaving = leaving.clone();
            assert_eq!(
                judge(&run, Judging::ComesBack),
                Judged::Fail {
                    rule: Rule::TheEnd,
                    period: Tick::new(6)
                },
                "{leaving:?}"
            );
        }
    }

    #[test]
    fn a_run_cut_right_after_a_send_whose_reading_asks_the_end_keeps_the_end_rule() {
        let mut run = clean_run();
        run.periods.truncate(6);
        reads_the_end(&mut run, 6);
        cut_at_send(note(&mut run, 6));
        note(&mut run, 6).sends[0].leaving = vec![SENT_6];
        // By the five things judged, it ends before the eight periods after the fault's are over,
        // and so cannot be held to come back: rule 3 alone fails, at its last period.
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::ComesBack,
                period: Tick::new(6)
            }
        );
        // One side's end alone, by the note: no end is asked, and the cut fails.
        let read = note(&mut run, 6).sends[0].read.as_mut().unwrap();
        read.sides[1][0].bytes = KernelPart::untyped(sos_parts::counter::Counter::new(5)).encode();
        let (status, _) = status_and_value(&mut run, 6);
        *sent_in(&mut run, 6) = status;
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::TheEnd,
                period: Tick::new(6)
            }
        );
    }

    /// `records/briefs/131`, item 1: a run that ends by a send that asks the end before the
    /// eight periods after the fault's is judged by every other rule as `judge` judges it,
    /// and said not judged by rule 3, with how many whole periods it had after the fault's,
    /// here three and the fourth cut at its send, and how many the rule needs. `judge` itself still fails it on rule 3, as the fault runs count
    /// it. A run long enough is judged as `judge` judges it, and a short run that fails
    /// another rule fails it.
    #[test]
    fn a_run_too_short_for_rule_3_is_said_not_judged_by_it_and_judge_still_fails_it() {
        let mut run = clean_run();
        run.periods.truncate(6);
        reads_the_end(&mut run, 6);
        cut_at_send(note(&mut run, 6));
        note(&mut run, 6).sends[0].leaving = vec![SENT_6];
        assert_eq!(
            judge_as_far(&run, Judging::ComesBack),
            AsFar::NotJudged {
                rule: Rule::ComesBack,
                after: 3,
                needs: 8
            }
        );
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::ComesBack,
                period: Tick::new(6)
            }
        );
        assert_eq!(
            judge_as_far(&run, Judging::NoWork),
            AsFar::Judged(judge(&run, Judging::NoWork))
        );
        assert_eq!(
            judge_as_far(&clean_run(), Judging::ComesBack),
            AsFar::Judged(Judged::Pass { back: Some(1) })
        );
        let mut short = clean_run();
        short.periods.truncate(6);
        assert_eq!(
            judge_as_far(&short, Judging::ComesBack),
            AsFar::Judged(Judged::Fail {
                rule: Rule::TheEnd,
                period: Tick::new(6)
            })
        );
    }

    /// `records/briefs/144`, "What to build", 3: a period the run ended in, cut right after
    /// its send, records nothing, so it is not one of the eight periods rule 3 looks over. A
    /// run ended so in the eighth period after the fault's has seven whole and is said not
    /// judged by rule 3, though the kernel came back in the first.
    #[test]
    fn a_run_ended_at_its_send_in_the_eighth_period_after_the_fault_s_is_not_judged_by_rule_3() {
        let mut run = clean_run();
        run.periods.truncate(10);
        reads_the_end(&mut run, 10);
        cut_at_send(note(&mut run, 10));
        let send = &mut note(&mut run, 10).sends[0];
        send.leaving = vec![whole(send, Tick::new(10))];
        assert_eq!(
            judge_as_far(&run, Judging::ComesBack),
            AsFar::NotJudged {
                rule: Rule::ComesBack,
                after: 7,
                needs: 8
            }
        );
    }

    #[test]
    fn a_status_row_where_a_first_answer_names_h0_s_own_kernel_fails_the_fourth_rule() {
        let mut run = clean_run();
        let code = Fixed::of(Owner::Kernel(Hart::H0), Kind::Code).unwrap().id();
        let finding = Verdict::Found(Finding::FixedDiffers(code));
        let read = note(&mut run, 8).sends[0].read.as_mut().unwrap();
        read.first[3] = First::new(Tick::new(8), finding).encode();
        // The status's first row the function gives of what the note shows: sent where
        // nothing should be.
        let row = status_of(read, Tick::new(8)).unwrap()[0];
        *sent_in(&mut run, 8) = vec![row];
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Fail {
                rule: Rule::SentAsRead,
                period: Tick::new(8)
            }
        );
        sent_in(&mut run, 8).clear();
        assert_eq!(
            judge(&run, Judging::ComesBack),
            Judged::Pass { back: Some(1) }
        );
    }
}
