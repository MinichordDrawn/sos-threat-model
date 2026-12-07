//! The tests of what H0's send reads of a program shown and hands out, over the tests' own
//! store, brought to the send in a period in which the counter is shown and stepped: that it
//! asks the label of the slot for its round, that it reads that slot's rows that changed and
//! its bytes and no other slot's, and that every row it read is handed out, in the order the
//! send gives (`records/briefs/143-handback.md`, breaks 12, 13 and 14).

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

extern crate std;

use super::both::Both;
use super::{run_send_with, Scoped};
use crate::plain::now;
use crate::{Entry, Leaving, Sent, WayOut};
use sos_parts::program::value::cells_of;
use sos_parts::program::{Name, COUNTER, VALUE_LEN};
use sos_parts::screen::lower::{Changed, LowerSend, LOWER};
use sos_parts::screen::row::Row;
use sos_rules::status::{Gate, Lower, Stopped};
use sos_types::program::{Label, Round};
use sos_types::Tick;
use std::vec::Vec;

/// How many clean periods run before the send: the counter is chosen in the first and shown
/// from round 1, so it steps from the second.
const CLEAN: u64 = 3;

/// The period of the send.
const PERIOD: u64 = CLEAN + 1;

/// The program's round H0 holds at the send: its record, later in the period, takes the
/// next, whose slot the copy has just filled.
const HELD: Round = Round::new(2);

/// Both scopes brought to H0's send in [`PERIOD`].
fn at_the_send() -> Both {
    Both::before_scoped(CLEAN, &COUNTER, Scoped::Kernel(Entry::Send))
}

/// What H0's send gives back over `both`.
fn sent(both: &Both) -> Sent {
    run_send_with(both, now(PERIOD), &COUNTER).unwrap()
}

/// What the status of `sent` says of the lower screen.
fn says(sent: &Sent) -> Option<Lower> {
    match sent.rows().unwrap().status().gate() {
        Gate::Permit(permitted) => permitted.lower(),
        Gate::Reason(_) => None,
    }
}

/// The counter, as the status says it where nothing stopped its rows, or `stopped` did.
fn the_counter(stopped: Option<Stopped>) -> Option<Lower> {
    Some(Lower::Program {
        name: COUNTER.name,
        held: Some(HELD),
        stopped,
    })
}

/// A way out that keeps every row handed it.
struct Kept(Vec<Row>);

impl WayOut for Kept {
    type Refused = ();

    fn row(&mut self, row: &Row) -> Result<(), ()> {
        self.0.push(*row);
        Ok(())
    }

    fn leave(&mut self, _: Leaving) -> Result<(), ()> {
        Ok(())
    }
}

/// The rows `sent` hands out below the kernel's, in order.
fn handed_below(sent: &Sent) -> Vec<Row> {
    let mut kept = Kept(Vec::new());
    let _ = sent.send(&mut kept).unwrap();
    kept.0
        .into_iter()
        .filter(|row| LOWER.contains(&row.place()))
        .collect()
}

/// The rows a send in [`PERIOD`] sends of a program whose slot holds `changed` and
/// `bytes`, worked out here: the rows that changed, four at most and the lowest first, then
/// the scan's group, each row's cells as the bytes hold them.
fn rows_of(changed: &[u8], bytes: &[u8]) -> Vec<Row> {
    let changed = Changed::decode(changed.try_into().unwrap());
    let value: [u8; VALUE_LEN] = bytes.try_into().unwrap();
    LowerSend::of(changed.rows(), Tick::new(PERIOD))
        .rows()
        .map(|at| Row::of_cells(at.place(), cells_of(&value, at)))
        .collect()
}

/// Break 13: `programs.md`, "A program's screen", the send needs the slot for its round
/// labelled for it. With H0's permit for the program, the slot for its round labelled for
/// another round of the same slot sends no lower row, and the status says "label"; labelled
/// for the round, the same send sends them.
#[test]
fn a_send_with_h0_s_permit_and_the_slot_labelled_for_another_round_sends_no_lower_row_and_says_label(
) {
    let both = at_the_send();
    let clean = sent(&both);
    assert_eq!(says(&clean), the_counter(None));
    assert!(clean.rows().unwrap().program_rows().is_some());
    assert!(!handed_below(&clean).is_empty());

    let other = HELD.next().unwrap().next().unwrap();
    assert_eq!(other.slot(), HELD.slot());
    let mut labelled_other = both.clone();
    let label = Label::For {
        round: other,
        made: Tick::new(CLEAN),
    };
    labelled_other.put(Name::Label(HELD.slot()), &label.encode());
    let stopped = sent(&labelled_other);
    assert_eq!(says(&stopped), the_counter(Some(Stopped::Label)));
    assert_eq!(stopped.rows().unwrap().program_rows(), None);
    assert!(handed_below(&stopped).is_empty());
}

/// Break 12: the send reads the rows that changed and the bytes of the slot for its round,
/// and of no other slot. Where the other slot's set and bytes differ from it, as they do
/// just after the copy has filled the other for the next round, and its set is made to
/// differ more, the rows the send gives are the round's slot's, and not what the other's
/// would give.
#[test]
fn the_send_reads_the_set_and_the_bytes_of_the_slot_for_its_round_and_of_no_other() {
    let mut both = at_the_send();
    let other = HELD.next().unwrap().slot();
    assert_ne!(other, HELD.slot());
    both.put(Name::Changed(other), &Changed::EVERY.encode());
    let ours = rows_of(
        both.get(Name::Changed(HELD.slot())),
        both.get(Name::Bytes(HELD.slot())),
    );
    let theirs_set = rows_of(
        both.get(Name::Changed(other)),
        both.get(Name::Bytes(HELD.slot())),
    );
    let theirs_bytes = rows_of(
        both.get(Name::Changed(HELD.slot())),
        both.get(Name::Bytes(other)),
    );
    assert_ne!(ours, theirs_set, "the other slot's set gives other rows");
    assert_ne!(
        ours, theirs_bytes,
        "the other slot's bytes give other cells"
    );
    let sent = sent(&both);
    let read: Vec<Row> = sent
        .rows()
        .unwrap()
        .program_rows()
        .unwrap()
        .rows()
        .copied()
        .collect();
    assert_eq!(read, ours);
}

/// Break 14: every row the send read of a program shown is handed out, in the order it was
/// read, after the kernel's rows, and none else below them; so the first, the lowest row
/// that changed, is handed out too.
#[test]
fn every_row_the_send_read_of_a_program_shown_is_handed_out_in_order_and_none_else_below() {
    let both = at_the_send();
    let want = rows_of(
        both.get(Name::Changed(HELD.slot())),
        both.get(Name::Bytes(HELD.slot())),
    );
    assert!(
        want.len() > 3,
        "rows that changed, then the group: {want:?}"
    );
    let sent = sent(&both);
    let handed = handed_below(&sent);
    assert_eq!(handed, want);
    let mut kept = Kept(Vec::new());
    let _ = sent.send(&mut kept).unwrap();
    let below_from = kept.0.len() - want.len();
    assert_eq!(kept.0[below_from..], want[..]);
    assert!(kept.0[..below_from]
        .iter()
        .all(|row| !LOWER.contains(&row.place())));
}
