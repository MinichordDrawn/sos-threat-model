//! What a run keeps, as plain data: for every period, the four round numbers at the start
//! of the record phase and at its end, the eight answers each vote entry read, what each
//! look found, every user piece not entered, every write of every repair slice, what each
//! drain did, and the stored things the judge holds to the page at the period's end; and
//! the piece an owner doing wrong did wrong in. `simulator.md`, "How a run is judged": the
//! simulator's note of its own, which is no part of the system. `records/briefs/104`,
//! decided 7: the note gains what each drain did, not made and why, or what it was
//! answered and what it wrote. `records/briefs/114`: it gains every entry that ran, in
//! order, and the run the last period it was given, by which the judge sees where a run
//! ended.

use crate::outcome::{Counted, Drained, Ended, SendRead, Write};
use crate::{Entry, Piece};
use sos_parts::map::Name;
use sos_parts::screen::row::Row;
use sos_types::{Hart, Round, Tick, Verdict, ANSWER_LEN, HARTS, OBSERVERS};

/// What one look found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    /// A look by the rules: its verdict, or `None` if it stopped before it had one.
    Verdict(Option<Verdict>),
    /// A look as told: what it gave each hart, in hart order; `None` is no answer.
    Told([Option<Verdict>; HARTS]),
    /// A look not entered: its observer's code or page table did not equal two or more of
    /// the references just before it, and it wrote nothing.
    NotEntered,
}

/// The eight answers a vote entry read: its hart's own copies, in seat order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Read {
    /// The hart that voted.
    pub hart: Hart,
    /// The four first answers.
    pub first: [[u8; ANSWER_LEN]; OBSERVERS],
    /// The four second answers.
    pub second: [[u8; ANSWER_LEN]; OBSERVERS],
}

/// One send of a period, as the run keeps it: what it read, by the simulator's own reading
/// before it ran, the limit the simulator ran its entry with, the rows it handed out, in
/// order, each whole with its place, and where it handed out the leaving.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sends {
    /// What it read, or `None` where the simulator could not read it.
    pub read: Option<SendRead>,
    /// The limit of writes its entry was run with, which each row counts against: the
    /// simulator's own, never what the send returned, and the one the store counted
    /// against, as the entry's outcome kept it, since no other can be said
    /// (`records/briefs/116-handback.md`, break A3).
    pub limit: Counted,
    /// The rows it handed out.
    pub sent: Vec<Row>,
    /// Every leaving it handed out, each as how many rows it had handed out before it
    /// (`records/briefs/115`, decided 3).
    pub leaving: Vec<usize>,
}

/// What one drain did, as the run keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drains {
    /// Not made: its hart had stopped, and it did not run.
    NotRun,
    /// Not begun: its hart was slow, its in slice lost or its drain not let begin, and it
    /// did not run. What was typed stays in the device (`edge.md`, the table's row "H0 is
    /// slow").
    NotBegun,
    /// It ran: what it read of the third copy and what the way in answered, which say
    /// whether it was made and why not; every copy it wrote, in order, with the bytes
    /// written; and how it ended.
    Ran {
        /// What it read and what it was answered.
        drained: Drained,
        /// Each copy it wrote, in order, and its bytes after.
        wrote: Vec<(Name, Vec<u8>)>,
        /// How it ended: whole, ended early at its limit, or stopped.
        ended: Ended,
    },
}

/// What a run keeps of one period.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// The period.
    pub period: Tick,
    /// The four round numbers at the start of the record phase, in hart order.
    pub record_start: [Round; HARTS],
    /// The four round numbers at the end of the record phase.
    pub record_end: [Round; HARTS],
    /// For every vote entry that read its answers, what it read.
    pub read: Vec<Read>,
    /// What each look that ran found, in the order they ran.
    pub looks: Vec<(Entry, Found)>,
    /// Every user piece the comparison did not let in, in the order they were met: a
    /// look's, a step's, or a member's step 4.
    pub not_entered: Vec<Piece>,
    /// Every write of every repair slice, in order.
    pub repair: Vec<Write>,
    /// Every send that ran: what it read, and the rows it handed out.
    pub sends: Vec<Sends>,
    /// What the period's drain did, or that it did not run.
    pub drains: Vec<Drains>,
    /// Every entry that ran, whole or not, in the order it ran: the simulator's own list,
    /// by which the judge sees that no entry follows a send that asks the end.
    pub ran: Vec<Entry>,

    /// At the period's end: every round number, every slot's label and bytes, every
    /// reference, every piece of code and page table, and the three input copies, from
    /// which the judge takes the period's input, each with its place's name.
    pub end: Vec<(Name, Vec<u8>)>,
    /// What every piece of the period touched, in the order they ran: in the simulator's
    /// tests alone, which hold each piece to its domain's row.
    #[cfg(test)]
    pub(crate) touched: Vec<crate::touched::Touched>,
}

impl Note {
    /// The bytes `name` held at the period's end, if they were kept.
    pub fn at_end(&self, name: Name) -> Option<&[u8]> {
        self.end
            .iter()
            .find(|(kept, _)| *kept == name)
            .map(|(_, bytes)| bytes.as_slice())
    }
}

/// One step of the fault's period, in the order it was taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// An entry was run, whole or not.
    Ran(Entry),
    /// The fault landed between entries.
    Landed,
    /// The entry just run was the one an owner doing wrong does wrong in, and its change
    /// landed in this piece of it, just after the comparison let the piece in.
    DidWrong(Piece),
}

/// Everything one run gives back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// The fault's period.
    pub fault_period: Tick,
    /// The phase of the fault's period in which the fault landed.
    pub lands_in: crate::Phase,
    /// Every period from period 1, in order.
    pub periods: Vec<Note>,
    /// The last period the run was given to try: it ends there, or earlier, right after a
    /// send that asks the end (`records/briefs/114`, decided 2).
    pub last: Tick,
    /// The fault's period, step by step.
    pub order: Vec<Step>,
}

impl Run {
    /// The piece an owner doing wrong did wrong in, if its change landed in one.
    pub fn wrong_in(&self) -> Option<Piece> {
        self.order.iter().find_map(|step| match step {
            Step::DidWrong(piece) => Some(*piece),
            Step::Ran(_) | Step::Landed => None,
        })
    }

    /// Whether the run ended at a send, by the simulator's own list of what ran: its last
    /// period cut right after its send, which the trial does only where that send asked the
    /// end. The judge holds that it asked by its own reading.
    pub fn ended_at_a_send(&self) -> bool {
        self.periods
            .last()
            .is_some_and(|note| note.ran.last() == Some(&Entry::Send))
    }

    /// How many of its periods are whole: all of them, but the last where the run ended at
    /// a send, since that period, cut right after its send, records nothing and so is none
    /// of the periods a rule of coming back looks over (`records/briefs/144`, "What to
    /// build", 3).
    pub fn whole_periods(&self) -> usize {
        self.periods
            .len()
            .saturating_sub(usize::from(self.ended_at_a_send()))
    }

    /// Whether an owner that did wrong in its piece was then not entered, at a later
    /// entry of the run: a user piece of the same owner that the comparison did not let in,
    /// from the fault's period on. Before the change landed nothing of that owner differed
    /// from the references, as there is one fault, so none of its pieces not entered in the
    /// fault's period came before it.
    pub fn not_entered_after_wrong(&self) -> bool {
        let Some(wrong) = self.wrong_in() else {
            return false;
        };
        self.periods
            .iter()
            .skip_while(|note| note.period != self.fault_period)
            .flat_map(|note| &note.not_entered)
            .any(|piece| piece.domain() == wrong.domain())
    }
}
