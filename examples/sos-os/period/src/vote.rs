//! A hart's vote, as a piece in its own hart's kernel's domain. `protocol.md`, "One
//! period", step 5, and "Why a vote".
//!
//! The hart reads its own copies of the four first answers and the four second answers, the
//! vote rule of `rules` gives its vote from them, the vote is noted, and the hart writes it
//! four times, once for each hart, in the order H0, H1, H2, H3.

use crate::run::Running;
use crate::{read, there, writes, Period, Store, Voted};
use sos_parts::map::Name;
use sos_rules::vote as rule;
use sos_types::Hart;

/// The vote of `hart`, the piece `running`, in period `now`. The vote is noted in `voted`
/// before any copy of it is written.
pub(crate) fn vote<S: Store>(
    store: &mut S,
    running: &Running,
    now: Period,
    hart: Hart,
    voted: &mut Voted,
) -> Result<(), S::Stop> {
    let first = read::firsts(store, hart)?.map(there::answer);
    let second = read::seconds(store, hart)?.map(there::answer);
    let said = rule::vote(now.tick(), &first, &second);
    voted.vote = Some(said);
    let copy = |to| Name::Vote { by: hart, copy: to };
    writes::to_each_hart(store, running, copy, &said.encode())
}
