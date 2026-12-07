//! What H0's send reads of a program shown: `programs.md`, "A program's screen";
//! `records/briefs/141`, decided 5 and 6.
//!
//! H0 makes a kernel's permit afresh, of the same first answers the send's own was made
//! of, and its own permit for the program of it, by the program's gate, from its own copies
//! of the program's ring's four first answers and the three OS members' answers about the
//! program, and spends it. Then the slot for that round must be labelled for it, and its
//! bytes and its rows that changed copy out alike. With all that, it gives the rows that
//! changed, the lowest first and four at most, and then the scan's group of the period, a
//! row of both once, each row's cells as the slot holds them; and with any of it missing,
//! no row, and what stopped it.

use super::doing::labelled;
use super::read::{self as ours, small};
use super::ProgramStore;
use crate::read::Out;
use crate::send::{ProgramRows, OUT};
use sos_parts::program::value::cells_of;
use sos_parts::program::{Name, ProgramRow, VALUE_LEN};
use sos_parts::screen::lower::{Changed, LowerSend, LOWER_A_SEND};
use sos_parts::screen::row::Row;
use sos_rules::gate as kernel_gate;
use sos_rules::program::gate;
use sos_rules::status::{Lower as Says, Stopped};
use sos_types::{Round, Tick, ANSWER_LEN, OBSERVERS};

/// What H0 reads in `now` of the program of `row`, shown by the kernel's value for its
/// round `kernel_held`, with its own copies of the kernel's first answers `kernel_first`:
/// what the status says of it, and the rows to send, or `None` and what stopped them.
pub(crate) fn read<S: ProgramStore>(
    store: &S,
    row: &'static ProgramRow,
    now: Tick,
    kernel_held: Round,
    kernel_first: &[[u8; ANSWER_LEN]; OBSERVERS],
) -> Result<(Says, Option<ProgramRows>), S::Stop> {
    let held = ours::round(store, OUT)?;
    let says = |stopped| Says::Program {
        name: row.name,
        held: Some(held),
        stopped,
    };
    let stopped = |why| Ok((says(Some(why)), None));
    let Some(kernel) = kernel_gate::permit(now, OUT, kernel_held, kernel_first) else {
        return stopped(Stopped::Kernel);
    };
    let first = ours::firsts(store, OUT)?;
    let about = ours::abouts(store, OUT)?;
    let permit = match gate::permit_or_reason(kernel, now, OUT, kernel_held, held, &first, &about) {
        Ok(permit) => permit,
        Err(reason) => return stopped(Stopped::of(reason)),
    };
    // Made by the one function from these three, it always spends; one that did not would
    // be no leave to read, as the kernel's is not.
    let Some(spent) = permit.spend(now, OUT, held) else {
        return stopped(Stopped::Kernel);
    };
    let round = spent.round();
    if !labelled(store, round)? {
        return stopped(Stopped::Label);
    }
    // The rows that changed are one word, read once as every word is; a bit past the
    // eighteenth names no row.
    let changed = Changed::decode(&ours::word(store, Name::Changed(round.slot()))?);
    let Out::There(value) = small::<S, VALUE_LEN>(store, Name::Bytes(round.slot()))? else {
        return stopped(Stopped::Label);
    };
    let send = LowerSend::of(changed.rows(), now);
    let mut rows = [None; LOWER_A_SEND];
    for (to, at) in rows.iter_mut().zip(send.rows()) {
        *to = Some(Row::of_cells(at.place(), cells_of(&value, at)));
    }
    Ok((says(None), Some(ProgramRows::new(rows))))
}
