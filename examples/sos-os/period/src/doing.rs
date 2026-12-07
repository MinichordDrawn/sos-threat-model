//! A doing, as three pieces: the kernel's check and fill, the step, and the kernel's copy.
//! `protocol.md`, "One period", steps 2 and 3, and "Slots and labels"; `spaces.md`, "A
//! piece runs in one domain", "The third piece of a doing begins from nothing" and "What
//! each domain can touch".
//!
//! No piece is handed anything by the one before. The check and fill makes a permit from
//! the hart's round number and its own copies of the four first answers, asks the rule of
//! `work` whether to enter, and fills the stage: its bytes with the pattern, then its period
//! with this one. A stage is filled once in a period: the rule does not enter if the
//! stage's period is already this one, so a doing begun again inside its slice does
//! nothing, and what its first try left stands, or is missing. The step takes no period: in
//! user mode it may not read a clock. It reads the round its hart holds, its side's slot
//! for that round of every part and its stage's bytes; the step of the kernel's part, and no
//! other, its stage's period too, the one word, and the three input copies, each copied out
//! twice, from which it takes its period's input (`edge.md`, "Taking it"). It writes its
//! stage's bytes and never its period. The copy makes its permit again, asks `work` again
//! from that permit's round and the stage's period for the slot and the label, and copies
//! the stage's bytes as they now are. A stage the copy meets that was not filled in this
//! period, because the copy was begun in a slice whose fill did not run or was cut before
//! its period, is not copied.

use crate::carry::pattern;
use crate::every::every;
use crate::read::Out;
use crate::run::Running;
use crate::store::write;
use crate::wanted::Wanted;
use crate::{read, there, writes, Copied, Filled, Period, Stepped, Store};
use sos_parts::input::{CopyId, INPUT_LEN};
use sos_parts::map::Name;
use sos_parts::tables::{Doing, Run};
use sos_parts::take::ToTake;
use sos_rules::gate;
use sos_rules::work::{self, AtStep, BeforeCopy, BeforeStep};
use sos_types::{Hart, Instance, Round, Tick};

/// The check and fill of `doing`, the piece `running`, in period `now`: with a permit, and
/// the rule of `work` letting it enter, which it does not where the stage was filled in
/// this period already, the stage's bytes are filled with the pattern, then its period is
/// written as this one, and the entry goes on. Otherwise nothing is written and the entry
/// ends.
pub(crate) fn check_and_fill<S: Store>(
    store: &mut S,
    running: &Running,
    now: Period,
    doing: Doing,
    filled: &mut Filled,
) -> Result<bool, S::Stop> {
    let Some(round) = permit(store, now, doing.hart(), &mut filled.permit)? else {
        return Ok(false);
    };
    // A stage is filled once in a period: the rule does not enter if its period is this.
    let stage_period = read::word(store, Name::StagePeriod(doing))?;
    let parts = read::parts(store, &Wanted::labels(doing.side(), round.slot()))?;
    let parts = read::part_views(&parts)?;
    let before = work::before_step(doing.side(), now.tick(), round, &parts, &stage_period);
    let enters = matches!(before, BeforeStep::Enter { .. });
    filled.enters = Some(enters);
    if !enters {
        return Ok(false);
    }
    let stage = Name::Stage(doing);
    write(store, running, stage, pattern(stage)?)?;
    // The period last, so a fill cut before it leaves the stage saying the period before.
    write(
        store,
        running,
        Name::StagePeriod(doing),
        &now.tick().encode(),
    )?;
    Ok(true)
}

/// The step of `doing`, the piece `running`: it reads the round its hart holds and its
/// side's slot for that round of every part, and, if every label names that round, runs
/// the step's function on its stage as it finds it and writes the stage. The step of the
/// kernel's part reads its stage's period and the three input copies as well, and writes
/// nothing where a copy's two copyings differ. It reads nothing else, and takes no period.
/// Whether or not it wrote, it returns, and the entry goes on.
pub(crate) fn step<S: Store>(
    store: &mut S,
    running: &Running,
    doing: Doing,
    stepped: &mut Stepped,
) -> Result<bool, S::Stop> {
    let stage = Name::Stage(doing);
    let left = {
        let round = read::round(store, doing.hart())?;
        let slots = read::side_slots(store, doing.side(), round.slot())?;
        let slots = read::slot_views(&slots)?;
        let runs = work::at_step(round, &slots) == AtStep::Run;
        stepped.labelled = Some(runs);
        if !runs {
            return Ok(true);
        }
        // A stage whose two copies differ is a result that is missing: the step writes
        // nothing.
        let Out::There(mut left) = read::carried(store, stage)? else {
            return Ok(true);
        };
        let bytes = slots.map(|slot| slot.bytes());
        match doing.row().step_row().run() {
            Run::Slots(run) => run(&bytes, left.of_mut(stage)?),
            Run::Takes(run) => {
                // A copy whose two copyings out differ is a reading that is not there: the
                // step writes nothing.
                let Some(to_take) = to_take(store, doing)? else {
                    return Ok(true);
                };
                run(&bytes, &to_take, left.of_mut(stage)?);
            }
        }
        left
    };
    write(store, running, stage, left.of(stage)?)?;
    stepped.wrote = true;
    Ok(true)
}

/// What the step of the kernel's part reads beside its slots, and no other step reads: its
/// stage's period, the one word its kernel wrote at the fill, read once, and the three input
/// copies, each copied out twice and the two copyings compared before either is used
/// (`edge.md`, "Taking it"; `records/briefs/105`, decided 6). `None` where any copy's two
/// copyings differ. It reads no clock: the period is the kernel's word.
fn to_take<S: Store>(store: &S, doing: Doing) -> Result<Option<ToTake>, S::Stop> {
    let period = Tick::decode(&read::word(store, Name::StagePeriod(doing))?);
    let copies = every(CopyId::ALL.map(|id| read::small::<S, INPUT_LEN>(store, Name::Input(id))))?;
    let [Out::There(first), Out::There(second), Out::There(third)] = copies else {
        return Ok(None);
    };
    Ok(Some(ToTake {
        period,
        copies: [first, second, third],
    }))
}

/// The copy of `doing`, the piece `running`, in period `now`: with a permit made again, and
/// the copy's check of `work` asked from that permit's round and the period the stage says
/// it was filled in, the stage's bytes as they now are are copied into the slot the check
/// names, bytes first, then the label it makes. A stage not filled in this period is not
/// copied. The entry ends here.
pub(crate) fn copy<S: Store>(
    store: &mut S,
    running: &Running,
    now: Period,
    doing: Doing,
    copied: &mut Copied,
) -> Result<(), S::Stop> {
    let Some(round) = permit(store, now, doing.hart(), &mut copied.permit)? else {
        return Ok(());
    };
    let filled = read::word(store, Name::StagePeriod(doing))?;
    let parts = read::parts(store, &Wanted::labels(doing.side(), round.slot()))?;
    let parts = read::part_views(&parts)?;
    let before = work::before_copy(doing.side(), now.tick(), round, &parts, &filled);
    let BeforeCopy::Copy { into, label } = before else {
        copied.copies = Some(false);
        return Ok(());
    };
    copied.copies = Some(true);
    // A stage whose two copies differ is a result that is missing: nothing is copied.
    let stage = Name::Stage(doing);
    let Out::There(bytes) = read::carried(store, stage)? else {
        return Ok(());
    };
    let slot = (doing.row(), Instance::Side(doing.side()), into);
    writes::slot(store, running, slot, bytes.of(stage)?, &label.encode())
}

/// The gate, at one entry to the kernel in the work phase, in period `now`: it reads
/// `hart`'s round number and its own copies of the four first answers, asks the gate for a
/// permit, and spends it against the period, the hart and the round the piece was entered
/// with. Notes in `had` whether it had one, and gives the round it is for, or none.
fn permit<S: Store>(
    store: &S,
    now: Period,
    hart: Hart,
    had: &mut Option<bool>,
) -> Result<Option<Round>, S::Stop> {
    let held = read::round(store, hart)?;
    let first = read::firsts(store, hart)?.map(there::answer);
    let now = now.tick();
    let spent =
        gate::permit(now, hart, held, &first).and_then(|permit| permit.spend(now, hart, held));
    *had = Some(spent.is_some());
    Ok(spent.map(|spent| spent.round()))
}
