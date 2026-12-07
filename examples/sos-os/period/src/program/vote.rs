//! A hart's vote and its record for a program, as pieces in its own hart's kernel's domain,
//! each after the kernel's scope's in the same slice. `programs.md`, "The vote and the
//! record".
//!
//! The vote reads the hart's own copies of the kernel's eight answers, and, where they are
//! clear for one round, its own side's slot of the kernel's value for that round, for what
//! is shown; then its own copies of the eleven answers about the program. The rule gives the
//! vote, which is written four times, H0 to H3. The record reads the hart's own copies of
//! the four votes for the program and sets its round number for it by the kernel's rule.

use super::doing::side_shown;
use super::read;
use super::store::{write, ProgramStore, Running};
use crate::{there, Period};
use sos_parts::program::Name;
use sos_rules::program::{record as record_rule, vote as rule};
use sos_rules::vote as kernel_rule;
use sos_types::program::{Round, Vote};
use sos_types::Hart;

/// The vote of `hart` for the program in `now`, written to each hart's copy.
pub(super) fn vote<S: ProgramStore>(
    store: &mut S,
    running: &Running,
    now: Period,
    hart: Hart,
) -> Result<Vote, S::Stop> {
    let tick = now.tick();
    let kernel_first = crate::read::firsts(store, hart)?.map(there::answer);
    let kernel_second = crate::read::seconds(store, hart)?.map(there::answer);
    let shown = match kernel_rule::reading(tick, &kernel_first, &kernel_second) {
        Ok(round) if side_shown(store, hart.side(), round)? => rule::Shown::This,
        Ok(_) | Err(_) => rule::Shown::Not,
    };
    let first = read::firsts(store, hart)?;
    let about = read::abouts(store, hart)?;
    let second = read::seconds(store, hart)?;
    let said = rule::vote(
        tick,
        (&kernel_first, &kernel_second),
        (&first, &about, &second),
        shown,
    );
    for to in Hart::ALL {
        write(
            store,
            running,
            Name::Vote { by: hart, copy: to },
            &said.encode(),
        )?;
    }
    Ok(said)
}

/// The record of `hart` for the program in `now`: the round number it sets, if it sets one.
pub(super) fn record<S: ProgramStore>(
    store: &mut S,
    running: &Running,
    now: Period,
    hart: Hart,
) -> Result<Option<Round>, S::Stop> {
    let votes = read::votes(store, hart)?;
    let Some(round) = record_rule::record(now.tick(), &votes) else {
        return Ok(None);
    };
    write(store, running, Name::Round(hart), &round.encode())?;
    Ok(Some(round))
}
