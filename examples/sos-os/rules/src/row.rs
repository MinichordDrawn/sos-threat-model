//! The status's rows: a total function of the status, laid out by data said once here,
//! every number at a fixed width. `edge.md`, "Output": each row is worked out whole, every
//! cell a printing byte, a number shown at a fixed width; "The send": the status row says
//! the period, the gate and the period before. `records/briefs/100`, decided 3: the status
//! takes whole rows of the screen, from the first down, and which part of it lies in which
//! row, and at which column, is data beside this function.
//!
//! The layout is [`FIELDS`]: each field a row of the status, a column, a width, and what it
//! shows. A field's words are written from its first cell and the rest of it is spaces, so
//! the cells past what is written are spaces. Every field lies inside one row, so no number
//! is cut in two by a row's end; the tests hold every status the types can hold to leave
//! the last cell of each field of words a space, so no field's words are cut, and every
//! number is written at its whole width. The writing drops a byte past its field rather
//! than fail, so the function is total. What the rows show is step 6's to settle: a field
//! moved or widened is a change to the table alone.
//!
//! The rows are cells, as bytes, of any width the caller names: the screen's width is
//! `parts`' data, and `parts` makes each a row of the screen at its place. No row is made
//! from text written into a buffer by a formatter: each field is its words and numbers laid
//! into its cells.

use crate::gate::Reason;
use crate::program::read::Whose;
use crate::read::AnswerReason;
use crate::record::VotesReason;
use crate::status::{Before, Gate, Lower, Sides, Status, Stopped, NAME_LEN};
use sos_types::{
    Finding, Hart, Instance, Round, Seat, Side, Third, Tick, FIXED_IDS, PART_IDS, STEP_IDS,
};

/// The width of every period and round: twenty digits, the most a 64-bit number has.
const NUMBER: usize = 20;

/// The words before the period, on the status's first row.
const PERIOD_WORDS: &[u8] = b"status of period ";

/// The words before the votes of the period before, on the status's third row.
const BEFORE_WORDS: &[u8] = b"before: ";

/// The words before who has the lower screen, on the status's first row.
const LOWER_WORDS: &[u8] = b"lower: ";

/// The words between a program's name and its round, on the status's first row.
const ROUND_WORDS: &[u8] = b" round ";

/// The words before whose answer stopped the program shown, after a permit.
const STOPPED_WORDS: &[u8] = b"; stopped: ";

/// What one field of the status shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shows {
    /// These words, as they are.
    Words(&'static [u8]),
    /// The send's period, at its fixed width.
    Period,
    /// The gate: the permit and the sides, or the reason.
    Gate,
    /// The votes of the period before: all yes for a round, or the reason.
    Votes,
    /// The second answers of the period before, where the votes were not all yes; spaces
    /// where they were.
    Seconds,
    /// Who has the lower screen, where the gate is a permit whose sides agree; spaces
    /// otherwise. `records/briefs/141`, decided 6.
    Lower,
}

/// One field of the status: which of its rows, from 0, at which column, how many cells, and
/// what it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Field {
    row: usize,
    column: usize,
    width: usize,
    shows: Shows,
}

impl Field {
    /// A field of `words`, at `row` and `column`, exactly as wide as the words.
    const fn words(row: usize, column: usize, words: &'static [u8]) -> Field {
        Field {
            row,
            column,
            width: words.len(),
            shows: Shows::Words(words),
        }
    }

    /// The column just past this field.
    const fn end(&self) -> usize {
        self.column.saturating_add(self.width)
    }
}

/// The status's layout, the one place it is said: which part of the status lies in which
/// row, at which column, and how wide. Row 0 the period; row 1 the gate; row 2 the votes of
/// the period before; row 3 their second answers where the votes were not all yes. Row 0
/// also says, after the period, who has the lower screen, and the gate's row, after a
/// permit, whose answer stopped the program shown (`records/briefs/141`, decided 6). The
/// gate's and the second answers' fields are wider than the longest reason, an observer
/// clear for another round than the coordinator's, and the votes' than the longest of
/// theirs, a hart's yes for another round than H0's; the lower screen's than a name of
/// [`NAME_LEN`] and a round.
const FIELDS: [Field; 7] = [
    Field::words(0, 0, PERIOD_WORDS),
    Field {
        row: 0,
        column: PERIOD_WORDS.len(),
        width: NUMBER,
        shows: Shows::Period,
    },
    Field {
        row: 0,
        column: PERIOD_WORDS.len() + NUMBER + 1,
        width: LOWER_WORDS.len() + NAME_LEN + ROUND_WORDS.len() + NUMBER + 1,
        shows: Shows::Lower,
    },
    Field {
        row: 1,
        column: 0,
        width: 80,
        shows: Shows::Gate,
    },
    Field::words(2, 0, BEFORE_WORDS),
    Field {
        row: 2,
        column: BEFORE_WORDS.len(),
        width: 72,
        shows: Shows::Votes,
    },
    Field {
        row: 3,
        column: 0,
        width: 80,
        shows: Shows::Seconds,
    },
];

/// How many rows the status takes: one past the last row any field lies in.
pub const STATUS_ROWS: usize = {
    let mut rows = 0;
    let mut fields: &[Field] = &FIELDS;
    while let [field, rest @ ..] = fields {
        if field.row + 1 > rows {
            rows = field.row + 1;
        }
        fields = rest;
    }
    rows
};

/// How many columns the status needs: the column just past the field that reaches
/// furthest. A row of fewer columns would cut it.
pub const STATUS_COLUMNS: usize = {
    let mut columns = 0;
    let mut fields: &[Field] = &FIELDS;
    while let [field, rest @ ..] = fields {
        if field.end() > columns {
            columns = field.end();
        }
        fields = rest;
    }
    columns
};

/// The status's rows, each `COLUMNS` cells: every field of [`FIELDS`] laid into its row at
/// its column, every other cell a space. Total: a field that does not fit `COLUMNS` is left
/// out, which the screen, wide enough for [`STATUS_COLUMNS`], never asks.
pub fn status_rows<const COLUMNS: usize>(status: &Status) -> [[u8; COLUMNS]; STATUS_ROWS] {
    let mut rows = [[b' '; COLUMNS]; STATUS_ROWS];
    for field in &FIELDS {
        let Some(cells) = rows
            .get_mut(field.row)
            .and_then(|row| row.get_mut(field.column..field.end()))
        else {
            continue;
        };
        let mut words = Words { cells, at: 0 };
        match field.shows {
            Shows::Words(text) => words.text(text),
            Shows::Period => words.number(status.period().get(), NUMBER),
            Shows::Gate => words.gate(status.gate()),
            Shows::Votes => match status.before() {
                Before::Yes { round } => {
                    words.text(b"all yes for ");
                    words.round(round);
                }
                Before::Not { votes, .. } => words.votes(votes),
            },
            Shows::Seconds => match status.before() {
                Before::Yes { .. } => {}
                Before::Not { seconds, .. } => words.answers(seconds),
            },
            Shows::Lower => match status.gate() {
                Gate::Permit(permitted) => {
                    if let Some(lower) = permitted.lower() {
                        words.lower(lower);
                    }
                }
                Gate::Reason(_) => {}
            },
        }
    }
    rows
}

/// The period the status's row `row`, from 0, says, read from its `cells`: `Some` only for
/// the row the period lies in, with every field of words in that row as written and the
/// period's cells all digits. What the tool beside the machine finds the machine's first
/// period by.
pub fn period_of(row: usize, cells: &[u8]) -> Option<Tick> {
    let mut period = None;
    for field in FIELDS.iter().filter(|field| field.row == row) {
        let held = cells.get(field.column..field.end())?;
        match field.shows {
            Shows::Words(text) if held == text => {}
            Shows::Period if held.iter().all(u8::is_ascii_digit) => {
                period = held.iter().try_fold(0_u64, |number, digit| {
                    number
                        .checked_mul(10)?
                        .checked_add(u64::from(digit.checked_sub(b'0')?))
                });
            }
            Shows::Words(_) | Shows::Period => return None,
            Shows::Gate | Shows::Votes | Shows::Seconds | Shows::Lower => {}
        }
    }
    period.map(Tick::new)
}

/// How many digits the largest of `count` ids has: each id is shown at that width.
const fn digits(count: usize) -> usize {
    let mut largest = count.saturating_sub(1);
    let mut digits: usize = 1;
    while largest >= 10 {
        largest /= 10;
        digits = digits.saturating_add(1);
    }
    digits
}

/// The width a part's or a step's id is shown at.
const PART_DIGITS: usize = digits(if PART_IDS > STEP_IDS {
    PART_IDS
} else {
    STEP_IDS
});

/// The width a fixed thing's id is shown at.
const FIXED_DIGITS: usize = digits(FIXED_IDS);

/// The digits, each at its own value.
const DIGITS: [u8; 10] = *b"0123456789";

/// A field's cells, being written from the first: a byte past the last is dropped.
struct Words<'c> {
    cells: &'c mut [u8],
    at: usize,
}

impl Words<'_> {
    /// One byte, in the next cell, if there is one.
    fn byte(&mut self, byte: u8) {
        if let Some(cell) = self.cells.get_mut(self.at) {
            *cell = byte;
            self.at = self.at.saturating_add(1);
        }
    }

    /// `text`, a byte to a cell.
    fn text(&mut self, text: &[u8]) {
        text.iter().for_each(|byte| self.byte(*byte));
    }

    /// `number` at `width` digits, the first the highest: zeros before it. Every number
    /// shown fits its width, which the widths are worked out to give.
    fn number(&mut self, number: u64, width: usize) {
        let mut shown = [b'0'; NUMBER];
        let mut left = number;
        for cell in shown.iter_mut().rev() {
            let digit = left
                .checked_rem(10)
                .and_then(|digit| usize::try_from(digit).ok());
            *cell = digit
                .and_then(|digit| DIGITS.get(digit))
                .copied()
                .unwrap_or(b'0');
            left = left.checked_div(10).unwrap_or(0);
        }
        let from = NUMBER.saturating_sub(width);
        self.text(shown.get(from..).unwrap_or(&shown));
    }

    /// An id, at `width` digits.
    fn id(&mut self, id: usize, width: usize) {
        self.number(u64::try_from(id).unwrap_or(u64::MAX), width);
    }

    /// A round, at its fixed width.
    fn round(&mut self, round: Round) {
        self.number(round.get(), NUMBER);
    }

    /// The gate: the permit and the sides, or the reason.
    fn gate(&mut self, gate: Gate) {
        match gate {
            Gate::Permit(permitted) => {
                self.text(b"permit for ");
                self.round(permitted.round());
                self.text(b", sides ");
                self.text(match permitted.sides() {
                    Sides::Agree => b"agree",
                    Sides::NotLabelled => b"not labelled",
                    Sides::Differ => b"differ",
                    Sides::NotAValue => b"not a value",
                });
                if let Some(Lower::Program {
                    stopped: Some(stopped),
                    ..
                }) = permitted.lower()
                {
                    self.text(STOPPED_WORDS);
                    self.stopped(stopped);
                }
            }
            Gate::Reason(Reason::Answer(reason)) => self.answer(reason),
            Gate::Reason(Reason::NotHeld { round, held }) => {
                self.text(b"all clear for ");
                self.round(round);
                self.text(b", held ");
                self.round(held);
            }
        }
    }

    /// Who has the lower screen: the menu, or a program by its name and the round H0 holds
    /// of it, where the system has the program.
    fn lower(&mut self, lower: Lower) {
        self.text(LOWER_WORDS);
        match lower {
            Lower::Menu => self.text(b"menu"),
            Lower::Program { name, held, .. } => {
                self.text(name.get(..NAME_LEN).unwrap_or(name));
                if let Some(round) = held {
                    self.text(ROUND_WORDS);
                    self.number(round.get(), NUMBER);
                }
            }
        }
    }

    /// Why H0 sends nothing of the program's rows: whose answer, or what else.
    fn stopped(&mut self, stopped: Stopped) {
        match stopped {
            Stopped::Kernel => self.text(b"kernel"),
            Stopped::NotHeld => self.text(b"round not held"),
            Stopped::Label => self.text(b"label"),
            Stopped::NoProgram => self.text(b"no program"),
            Stopped::Answer(Whose::Ring(seat)) => self.observer(seat),
            Stopped::Answer(Whose::Member(member)) => {
                self.text(b"OS ");
                self.member(member);
            }
        }
    }

    /// Four answers' reading: the round all four are clear for, or the reason.
    fn answers(&mut self, answers: Result<Round, AnswerReason>) {
        match answers {
            Ok(round) => {
                self.text(b"all clear for ");
                self.round(round);
            }
            Err(reason) => self.answer(reason),
        }
    }

    /// Four answers' reason.
    fn answer(&mut self, reason: AnswerReason) {
        match reason {
            AnswerReason::NotThere(seat) => {
                self.observer(seat);
                self.text(b" not there");
            }
            AnswerReason::OtherPeriod(seat) => {
                self.observer(seat);
                self.text(b" of another period");
            }
            AnswerReason::Found(seat, finding) => {
                self.observer(seat);
                self.text(b" found ");
                self.found(finding);
            }
            AnswerReason::OtherRound {
                seat,
                round,
                coordinator,
            } => {
                self.observer(seat);
                self.text(b" clear for ");
                self.round(round);
                self.text(b", coordinator for ");
                self.round(coordinator);
            }
        }
    }

    /// Four votes' reason.
    fn votes(&mut self, reason: VotesReason) {
        match reason {
            VotesReason::NotThere(hart) => {
                self.hart(hart);
                self.text(b" not there");
            }
            VotesReason::OtherPeriod(hart) => {
                self.hart(hart);
                self.text(b" of another period");
            }
            VotesReason::No(hart) => {
                self.hart(hart);
                self.text(b" no");
            }
            VotesReason::OtherRound { hart, round, h0 } => {
                self.hart(hart);
                self.text(b" yes for ");
                self.round(round);
                self.text(b", H0 for ");
                self.round(h0);
            }
        }
    }

    /// An observer, by its seat.
    fn observer(&mut self, seat: Seat) {
        match seat {
            Seat::Coordinator => self.text(b"coordinator"),
            Seat::Member(member) => self.member(member),
        }
    }

    /// A member, by its number.
    fn member(&mut self, member: Third) {
        self.text(match member {
            Third::Zero => b"member 0",
            Third::One => b"member 1",
            Third::Two => b"member 2",
        });
    }

    /// A hart.
    fn hart(&mut self, hart: Hart) {
        self.text(match hart {
            Hart::H0 => b"H0",
            Hart::H1 => b"H1",
            Hart::H2 => b"H2",
            Hart::H3 => b"H3",
        });
    }

    /// A side.
    fn side(&mut self, side: Side) {
        self.text(match side {
            Side::A => b"side A",
            Side::B => b"side B",
        });
    }

    /// An instance: a side or a member.
    fn instance(&mut self, instance: Instance) {
        match instance {
            Instance::Side(side) => self.side(side),
            Instance::Member(member) => self.member(member),
        }
    }

    /// A finding, and all it names, each id at its fixed width.
    fn found(&mut self, finding: Finding) {
        match finding {
            Finding::RoundsDiffer => self.text(b"rounds differ"),
            Finding::WrongLabel(part, instance) => {
                self.text(b"wrong label, part ");
                self.id(part.index(), PART_DIGITS);
                self.text(b", ");
                self.instance(instance);
            }
            Finding::PartDiffers(part, instance) => {
                self.text(b"part differs, part ");
                self.id(part.index(), PART_DIGITS);
                self.text(b", ");
                self.instance(instance);
            }
            Finding::FixedDiffers(fixed) => {
                self.text(b"fixed differs, ");
                self.id(fixed.index(), FIXED_DIGITS);
            }
            Finding::ReferenceDiffers(fixed) => {
                self.text(b"reference differs, ");
                self.id(fixed.index(), FIXED_DIGITS);
            }
            Finding::ResultMissing(step, side) => {
                self.text(b"result missing, step ");
                self.id(step.index(), PART_DIGITS);
                self.text(b", ");
                self.side(side);
            }
            Finding::ResultsDiffer(step) => {
                self.text(b"results differ, step ");
                self.id(step.index(), PART_DIGITS);
            }
            Finding::NotAValue(step) => {
                self.text(b"not a value, step ");
                self.id(step.index(), PART_DIGITS);
            }
            Finding::NotAllowed(step) => {
                self.text(b"not allowed, step ");
                self.id(step.index(), PART_DIGITS);
            }
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
