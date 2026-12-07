//! A hart's record, as a piece in its own hart's kernel's domain. `protocol.md`, "One
//! period", step 6.
//!
//! The hart reads its own copies of the four votes, and the record rule of `rules` says
//! whether it sets its round number, and to what. If it does, that is the piece's one
//! write.

use crate::run::Running;
use crate::store::write;
use crate::{read, there, Period, Recorded, Store};
use sos_parts::map::Name;
use sos_rules::record as rule;
use sos_types::Hart;

/// The record of `hart`, the piece `running`, in period `now`. The round set is noted in
/// `recorded` once its write is made.
pub(crate) fn record<S: Store>(
    store: &mut S,
    running: &Running,
    now: Period,
    hart: Hart,
    recorded: &mut Recorded,
) -> Result<(), S::Stop> {
    let votes = read::votes(store, hart)?.map(there::vote);
    let Some(round) = rule::record(now.tick(), &votes) else {
        return Ok(());
    };
    write(store, running, Name::Round(hart), &round.encode())?;
    recorded.set = Some(round);
    Ok(())
}
