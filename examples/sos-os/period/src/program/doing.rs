//! A program's doing, as three pieces on the step's hart: the kernel's check and fill, the
//! step, and the kernel's copy. `programs.md`, "The bare ring", the gate; "A period, with a
//! program"; "Keys".
//!
//! The check and fill makes the kernel's permit for the kernel's scope, then reads what is
//! shown in its own side's slot of the kernel's value for that round, then makes the
//! program's permit of the kernel's and the seven answers about the program, and spends it.
//! Before the step it checks what it checks before a doing of its own: the slot is labelled
//! for the program's round, the stage's period is not this period, and the round has a
//! next. It fills the body with the pattern, writes the period's keys in the head by the
//! one taking, and writes the stage's period last. Nothing is kept for the next piece.
//!
//! The step reads its hart's round for the program, the slot for it, which must be labelled
//! for it, and the head, and runs the program's step on the slot's state and the head's
//! keys, writing its next state and rows into the body (`records/briefs/141`, decided 2).
//! The copy is made on the step's call, only where the call came in the first half of the
//! slice, with a permit made afresh, of a stage filled in this period: the body into the
//! other slot, bytes first, then the rows that changed from the slot for the round, then
//! the label, the next round and this period.

use super::did::Filled;
use super::read::{self as ours, or_pattern};
use super::store::{write, ProgramStore, Running};
use super::Call;
use crate::read::{self, Out};
use crate::{there, Period};
use sos_parts::input::{CopyId, Input, INPUT_LEN};
use sos_parts::kernel_part::KERNEL_PART_LEN;
use sos_parts::map::Name as KernelName;
use sos_parts::program::value::{changed, state_of};
use sos_parts::program::{
    head_of, is_shown, keys_of, Name, ProgramRow, HEAD_LEN, STEP_HART, VALUE_LEN,
};
use sos_parts::screen::lower::Changed;
use sos_parts::tables::{Row, KERNEL_PART};
use sos_parts::take::take;
use sos_rules::gate as kernel_gate;
use sos_rules::program::gate;
use sos_types::program::{Label, Round};
use sos_types::{Instance, Tick, LABEL_LEN, PATTERN};

/// Whether the program's permit, at an entry of the step's hart, also asks what is shown:
/// the check before the step does, and the copy's permit made afresh does not.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Asks {
    /// What is shown is read between the kernel's permit and the program's.
    Shown,
    /// It is not read.
    NotShown,
}

/// The program's permit at an entry of the step's hart in `now`, made of the kernel's
/// permit and the seven answers, and spent: the program's round it is for, or `None`. Where
/// what is shown is asked, it is read between the two, and a program not shown has none.
fn permit<S: ProgramStore>(
    store: &S,
    now: Period,
    asks: Asks,
    filled: &mut Filled,
) -> Result<Option<Round>, S::Stop> {
    let tick = now.tick();
    let kernel_held = read::round(store, STEP_HART)?;
    let kernel_first = read::firsts(store, STEP_HART)?.map(there::answer);
    let Some(kernel) = kernel_gate::permit(tick, STEP_HART, kernel_held, &kernel_first) else {
        return Ok(None);
    };
    filled.kernel_permit = true;
    filled.shown = asks == Asks::NotShown || shown(store, kernel_held)?;
    if !filled.shown {
        return Ok(None);
    }
    let held = ours::round(store, STEP_HART)?;
    let first = ours::firsts(store, STEP_HART)?;
    let about = ours::abouts(store, STEP_HART)?;
    let spent = gate::permit(kernel, tick, STEP_HART, kernel_held, held, &first, &about)
        .and_then(|permit| permit.spend(tick, STEP_HART, held));
    filled.permit = spent.is_some();
    Ok(spent.map(|spent| spent.round()))
}

/// Whether the step's hart's own side's slot of the kernel's value for `round` says the
/// program is shown, by `parts`' one function.
pub(super) fn shown<S: ProgramStore>(store: &S, round: sos_types::Round) -> Result<bool, S::Stop> {
    side_shown(store, STEP_HART.side(), round)
}

/// Whether `side`'s slot of the kernel's value for `round` says the program is shown: its
/// field of what is shown, read from the kernel's value and from nowhere else.
pub(super) fn side_shown<S: ProgramStore>(
    store: &S,
    side: sos_types::Side,
    round: sos_types::Round,
) -> Result<bool, S::Stop> {
    let Some(kernel_row) = Row::of(KERNEL_PART) else {
        return Ok(false);
    };
    let at = (kernel_row, Instance::Side(side), round.slot());
    let label = read::small::<S, LABEL_LEN>(
        store,
        KernelName::Label {
            row: at.0,
            instance: at.1,
            slot: at.2,
        },
    )?;
    let bytes = read::small::<S, KERNEL_PART_LEN>(
        store,
        KernelName::Bytes {
            row: at.0,
            instance: at.1,
            slot: at.2,
        },
    )?;
    Ok(match (label, bytes) {
        (Out::There(label), Out::There(bytes)) => is_shown(round, &label, &bytes),
        _ => false,
    })
}

/// Whether the slot for `round` of the program's value is labelled for it.
pub(super) fn labelled<S: ProgramStore>(store: &S, round: Round) -> Result<bool, S::Stop> {
    let label = ours::small::<S, LABEL_LEN>(store, Name::Label(round.slot()))?;
    Ok(match label {
        Out::There(bytes) => Label::decode(&bytes).is_some_and(|label| label.names(round)),
        Out::NotThere => false,
    })
}

/// The check and fill of the program's doing in `now`: with both permits, the program
/// shown, its slot labelled, its stage not filled in this period and a next round, the body
/// is filled with the pattern, the head with the period's keys, and the stage's period last.
/// Whether the entry goes on to the step.
pub(super) fn check_and_fill<S: ProgramStore>(
    store: &mut S,
    running: &Running,
    now: Period,
    filled: &mut Filled,
) -> Result<bool, S::Stop> {
    let Some(round) = permit(store, now, Asks::Shown, filled)? else {
        return Ok(false);
    };
    let stage_period = Tick::decode(&ours::word(store, Name::StagePeriod)?);
    if stage_period == now.tick() || round.next().is_none() || !labelled(store, round)? {
        return Ok(false);
    }
    filled.filled = true;
    write(store, running, Name::Body, &[PATTERN; VALUE_LEN])?;
    write(store, running, Name::Head, &head_of(&keys(store, now)?))?;
    write(store, running, Name::StagePeriod, &now.tick().encode())?;
    Ok(true)
}

/// The period's keys, from the three input copies by the one taking: two that decode, are
/// of this period and equal each other, or none. A copy whose two copyings out differ is
/// no copy.
fn keys<S: ProgramStore>(store: &S, now: Period) -> Result<Input, S::Stop> {
    let mut copies = [[0; INPUT_LEN]; 3];
    for (id, to) in CopyId::ALL.into_iter().zip(&mut copies) {
        *to = match read::small::<S, INPUT_LEN>(store, KernelName::Input(id))? {
            Out::There(bytes) => bytes,
            Out::NotThere => [PATTERN; INPUT_LEN],
        };
    }
    Ok(take(now.tick(), &copies).unwrap_or(Input::NONE))
}

/// The program's step: it reads its hart's round for the program, the slot for it and the
/// head, and, where the slot is labelled for the round, runs the program's step on the
/// slot's state and the head's keys and writes the state and rows it gives into the body.
/// It takes no period. Gives whether the slot was labelled and whether it wrote.
pub(super) fn step<S: ProgramStore>(
    store: &mut S,
    running: &Running,
    row: &ProgramRow,
) -> Result<(bool, bool), S::Stop> {
    let round = ours::round(store, STEP_HART)?;
    if !labelled(store, round)? {
        return Ok((false, false));
    }
    let before = ours::small::<S, VALUE_LEN>(store, Name::Bytes(round.slot()))?;
    let head = or_pattern(ours::small::<S, HEAD_LEN>(store, Name::Head)?);
    let Out::There(before) = before else {
        return Ok((true, false));
    };
    let next = (row.step)(&state_of(&before), &keys_of(&head));
    write(store, running, Name::Body, &next.encode())?;
    Ok((true, true))
}

/// The copy of the program's doing in `now`, on the step's call `call`: refused where the
/// call came late; otherwise, with a permit made afresh, of a stage filled in this period,
/// into the slot of the next round, bytes first, then the rows that changed, the body's rows
/// held to those of the slot for the round, or every row where that slot's bytes do not
/// copy out alike, then the label. Whether it copied.
pub(super) fn copy<S: ProgramStore>(
    store: &mut S,
    running: &Running,
    now: Period,
    call: Call,
) -> Result<bool, S::Stop> {
    if call == Call::Late {
        return Ok(false);
    }
    let mut afresh = Filled::default();
    let Some(round) = permit(store, now, Asks::NotShown, &mut afresh)? else {
        return Ok(false);
    };
    let stage_period = Tick::decode(&ours::word(store, Name::StagePeriod)?);
    let Some(next) = round.next() else {
        return Ok(false);
    };
    if stage_period != now.tick() || !labelled(store, round)? {
        return Ok(false);
    }
    // The body is copied out twice and written, as the kernel's doing copies its stage: a
    // body whose two copyings differ is a result that is missing, and nothing is copied. On
    // the machine the one copy where both lie is of large things alone (`records/briefs/133`).
    let Out::There(body) = ours::small::<S, VALUE_LEN>(store, Name::Body)? else {
        return Ok(false);
    };
    // The rows that changed are the body's rows held to the slot's for the round, each of
    // the eighteen compared (`records/briefs/141`, decided 3). The slot is labelled for the
    // round, read above; bytes there that do not copy out alike are not the round's value,
    // and every row is taken as changed.
    let changed = match ours::small::<S, VALUE_LEN>(store, Name::Bytes(round.slot()))? {
        Out::There(before) => changed(&before, &body),
        Out::NotThere => Changed::EVERY,
    };
    write(store, running, Name::Bytes(next.slot()), &body)?;
    write(
        store,
        running,
        Name::Changed(next.slot()),
        &changed.encode(),
    )?;
    let label = Label::For {
        round: next,
        made: now.tick(),
    };
    write(store, running, Name::Label(next.slot()), &label.encode())?;
    Ok(true)
}
