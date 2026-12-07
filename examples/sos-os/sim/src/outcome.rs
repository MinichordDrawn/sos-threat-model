//! What running one entry gives back: how far it ran, every write it made, and what it
//! did, as plain data a later reader can judge from without reading memory again.
//! `protocol.md`, "One period"; `simulator.md`, "How a run is judged".

pub use crate::writes::Counted;
use crate::{Entry, Fault, Handed};
use sos_parts::kernel_part::KERNEL_PART_LEN;
use sos_parts::map::{Name, Writer};
use sos_parts::program::{PROGRAMS, VALUE_LEN};
use sos_parts::screen::lower::CHANGED_LEN;
use sos_parts::screen::row::Row;
use sos_parts::tables::PARTS;
pub use sos_period::{Drained, Looked, Piece, Sent, TheEnd};
use sos_types::{
    Round, Verdict, Vote, ANSWER_LEN, HARTS, LABEL_LEN, MEMBERS, OBSERVERS, ROUND_LEN, SIDES,
    VOTE_LEN,
};

/// How many of its writes an entry may make before it stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    /// As many as it makes: the entry runs whole.
    Whole,
    /// At most this many. An entry ended early has made the first so many and no more.
    Writes(usize),
}

/// How an entry ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    /// It ran to its end, which may be a rule's no.
    Whole,
    /// It had a write still to make when its limit was reached.
    AtLimit,
    /// It stopped at a fault and made no further write.
    Fault(Fault),
}

/// One write an entry made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Write {
    /// Who wrote: the place's one writer.
    pub by: Writer,
    /// The place written.
    pub name: Name,
    /// Its bytes before.
    pub before: Vec<u8>,
    /// Its bytes after.
    pub after: Vec<u8>,
}

/// What a doing did, gathered from its three pieces. A field left `None` or `false` was
/// not reached.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Done {
    /// Whether the kernel, entered before the step, had a permit.
    pub permit_at_step: Option<bool>,
    /// Whether the kernel's check before the step, the rule of `work`, let it enter: its
    /// side's slot for the round of every part labelled for the round, and a round after
    /// the one held. At the largest round it is no, however the labels stand.
    pub labelled: Option<bool>,
    /// Whether the step was entered: the check and fill ran to its end, its fill made,
    /// saying its entry goes on, and just before the step its code and page table each
    /// equalled two or more of the references.
    pub entered: bool,
    /// Whether the step's write of its stage was made: its piece ran, every label of its
    /// side named its hart's round, and its write was not cut. A step that returns having
    /// found a label wrong says it is done, by the page, and writes nothing: that is no
    /// here. The name is kept from before the pieces.
    pub said_done: bool,
    /// Whether the kernel, entered again before the copy, had a permit.
    pub permit_at_copy: Option<bool>,
}

/// What a vote did, with the simulator's own note of what it read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Voted {
    /// The hart's own copies of the four first answers, in seat order, as the simulator
    /// read them before the vote ran. The simulator's note, no part of the system.
    pub first: Option<[[u8; ANSWER_LEN]; OBSERVERS]>,
    /// The hart's own copies of the four second answers, in seat order, read likewise.
    pub second: Option<[[u8; ANSWER_LEN]; OBSERVERS]>,
    /// The vote the rule gave.
    pub vote: Option<Vote>,
}

/// What a record did, with the simulator's own note of what it read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Recorded {
    /// The hart's own copies of the four votes, in hart order, as the simulator read them
    /// before the record ran. The simulator's note, no part of the system.
    pub votes: Option<[[u8; VOTE_LEN]; HARTS]>,
    /// The round number the hart set: `Some` only when the write of it was made.
    pub set: Option<Round>,
}

/// One slot as the simulator read it for its note of a send: its label's bytes and its
/// value's bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotRead {
    /// The label's bytes.
    pub label: [u8; LABEL_LEN],
    /// The value's bytes.
    pub bytes: [u8; KERNEL_PART_LEN],
}

/// What H0's send read, as the simulator read it before the send ran: the simulator's note,
/// no part of the system. `edge.md`, "What this page changes": the simulator's note gains
/// what each send read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SendRead {
    /// H0's own copies of the four votes, in hart order.
    pub votes: [[u8; VOTE_LEN]; HARTS],
    /// H0's own copies of the four second answers, in seat order.
    pub seconds: [[u8; ANSWER_LEN]; OBSERVERS],
    /// H0's round number's bytes.
    pub held: [u8; ROUND_LEN],
    /// H0's own copies of the four first answers, in seat order.
    pub first: [[u8; ANSWER_LEN]; OBSERVERS],
    /// Side A's and side B's slot for the round H0 holds, each part in table order: what
    /// the send reads with a permit, which is for that round.
    pub sides: [[SlotRead; PARTS]; SIDES],
    /// The menu's names, the system's table's, each program's in its order: the system's
    /// own data, which the menu draws (`records/briefs/141`, decided 5).
    pub names: [&'static [u8]; PROGRAMS],
    /// What the send reads of the system's program, where it has one: read whether or not
    /// it is shown.
    pub program: Option<ProgramSendRead>,
}

/// What H0's send reads of a system's program, as the simulator read it before the send
/// ran (`records/briefs/141`, decided 5): H0's round number for it, its own copies of the
/// program's ring's four first answers and of the three OS members' answers about it, and
/// the slot for the round H0 holds, its label, its bytes and the rows that changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgramSendRead {
    /// H0's round number for the program.
    pub held: [u8; ROUND_LEN],
    /// H0's own copies of the program's ring's four first answers, in seat order.
    pub first: [[u8; ANSWER_LEN]; OBSERVERS],
    /// H0's own copies of the three OS members' answers about the program, in order.
    pub about: [[u8; ANSWER_LEN]; MEMBERS],
    /// The label of the slot for the round H0 holds.
    pub label: [u8; LABEL_LEN],
    /// Its bytes: the program's state, then its rows.
    pub bytes: [u8; VALUE_LEN],
    /// Its rows that changed.
    pub changed: [u8; CHANGED_LEN],
}

/// What a send did. The simulator's own note of what it read, and the rows it kept, are
/// the outcome's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sending {
    /// Whether the send read all it reads and gave back what to send: not where it was
    /// stopped before. What it gave is handed out at once, and kept as the rows sent.
    pub read: bool,
    /// What handing out its rows gave back: whether the end of the run is asked, read from
    /// `period`'s [`TheEnd`] as it came back, which is used once and not kept
    /// (`records/briefs/122`, item 3). `None` where a row was not handed out, the send's
    /// entry ended at its limit or stopped.
    pub end: Option<bool>,
}

/// What a repair slice did, beyond its writes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Repaired {
    /// Whether the hart's observer may be entered for step 4, as the kernel's piece found
    /// it, or `None` if not reached. A member that may be entered is entered; the
    /// coordinator holds nothing and is not entered, whatever this says. The name is kept
    /// from before the pieces.
    pub entered: Option<bool>,
}

/// What a look run as told did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LookedAsTold {
    /// What it was told to answer each hart, in hart order. `None` is no answer.
    pub answers: [Option<Verdict>; HARTS],
}

/// What an entry did, by its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Did {
    /// H0's drain: what it read of the third copy and what the way in answered.
    Drain(Drained),
    /// A look, by the rules.
    Look(Looked),

    /// A look, as told.
    LookAsTold(LookedAsTold),
    /// A doing, by the rules or as told.
    Doing(Done),
    /// A vote.
    Vote(Voted),
    /// A record.
    Record(Recorded),
    /// A repair slice.
    Repair(Repaired),
    /// H0's send.
    Send(Sending),
}

/// Everything one run of one entry gives back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// The entry run.
    pub entry: Entry,
    /// The limit of writes it was run with, as the store that counted against it gives it
    /// back: the simulator's own, no part of the system. A send's rows count against it as
    /// writes do.
    pub limit: Counted,
    /// How it ended.
    pub ended: Ended,
    /// Every write it made, in order.
    pub writes: Vec<Write>,
    /// What it did.
    pub did: Did,
    /// The user piece that was not entered, if one was not: just before it, its owner's
    /// code or page table was found not to equal two or more of the references, as
    /// `period::begins` decides, and the entry ended there, as on the machine. `None` where
    /// every piece the entry reached was begun.
    pub not_entered: Option<Piece>,
    /// What became of a hand asked for with it: given back apart from its writes.
    pub hand: Handed,
    /// What became of a change asked to land in one of its user pieces just after the
    /// comparison let the piece in: given back apart from its writes, as a hand is.
    pub landed: Handed,
    /// The rows it handed to the simulator's keeping, in order, each whole with its place:
    /// the send's, and no other entry's. Each counts against its limit as a write does.
    pub sent: Vec<Row>,
    /// Every leaving it handed to the simulator's keeping, each as how many rows it had
    /// handed out before it: the send's, only where it asks the end, and last
    /// (`records/briefs/115`, decided 3). Each counts against its limit as a row does.
    pub leaving: Vec<usize>,
    /// For the send, what it read, as the simulator read it before the send ran: the
    /// simulator's note, no part of the system. `None` for every other entry, and where the
    /// simulator could not read it.
    pub send_read: Option<SendRead>,
    /// What each of its pieces touched, in the order they ran: in the simulator's tests
    /// alone, which hold each piece to its domain's row.
    #[cfg(test)]
    pub(crate) touched: Vec<crate::touched::Touched>,
}

impl Outcome {
    /// Whether this is a send whose handing out of its rows gave back the end asked: by
    /// `period`'s own value, which only the send makes. After it no entry runs.
    pub fn asks_the_end(&self) -> bool {
        matches!(self.did, Did::Send(sending) if sending.end == Some(true))
    }
}
