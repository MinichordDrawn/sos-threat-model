//! What stored bytes say, in words: each name's bytes decoded with the decoders of `types`
//! and of the part, and a finding, a verdict and a vote by the names `types` gives them.
//! `design.md`, "The types": a typed value exists only after `decode`. So a value is shown
//! decoded where there is a decoder, and as hex where there is not.
//!
//! Bytes that do not decode are shown as bytes and marked so. Nothing here stands in a
//! default for bytes that are not a value, and nothing here decides anything: it only
//! reads.

use crate::forms;
use sos_parts::fixed::Fixed;
use sos_parts::kernel_part::{KernelPart, KERNEL_PART_LEN};
use sos_parts::map::Name;
use sos_parts::screen::row::Row as ScreenRow;
use sos_parts::tables::{Row, PARTS};
use sos_types::{
    Finding, First, FixedId, Label, Part, PartId, Round, Say, Second, StepId, Tick, Verdict, Vote,
    PATTERN,
};

/// What a part's bytes are, in words, or `None` if they are not a value: one decoder for
/// each part, in the order of the part table.
pub type PartValue = fn(&[u8]) -> Option<String>;

/// The decoder of each part's value, in the order of the part table.
pub const PART_VALUES: [PartValue; PARTS] = [counter];

/// The counter's value, from its bytes.
fn counter(bytes: &[u8]) -> Option<String> {
    let bytes = <&[u8; KERNEL_PART_LEN]>::try_from(bytes).ok()?;
    KernelPart::decode(bytes).map(|value| value.counter().get().to_string())
}

/// What the bytes at `name` say: decoded where `types` or the part has a decoder, and
/// otherwise, or where they do not decode, as hex.
pub fn bytes(name: Name, bytes: &[u8]) -> String {
    let words = match name {
        Name::Bytes { row, .. } => return value(row, bytes),
        Name::Stage(doing) => return value(doing.row(), bytes),
        Name::Reference { .. } | Name::Fixed(_) | Name::Input(_) => return hex(bytes),

        Name::Label { .. } => array(bytes)
            .and_then(|form| Label::decode(&form))
            .map(label),
        Name::Round(_) => array(bytes).map(|form| Round::decode(&form).get().to_string()),
        Name::StagePeriod(_) => {
            array(bytes).map(|form| format!("filled in period {}", Tick::decode(&form).get()))
        }
        Name::First { .. } => array(bytes)
            .and_then(|form| First::decode(&form))
            .map(|answer| said(answer.tick(), &verdict(answer.verdict()))),
        Name::Second { .. } => array(bytes)
            .and_then(|form| Second::decode(&form))
            .map(|answer| said(answer.tick(), &verdict(answer.verdict()))),
        Name::Vote { .. } => array(bytes)
            .and_then(|form| Vote::decode(&form))
            .map(|vote| said(vote.tick(), &say(vote.say()))),
    };
    words.unwrap_or_else(|| format!("{} (does not decode)", hex(bytes)))
}

/// What a slot's or a stage's bytes say: the part's value, or, where they are not one,
/// the bytes, marked as the pattern where they are it throughout.
pub fn value(row: Row, bytes: &[u8]) -> String {
    let Some(decoder) = PART_VALUES.get(row.number()) else {
        return hex(bytes);
    };
    match decoder(bytes) {
        Some(value) => format!("value {value}"),
        None if !bytes.is_empty() && bytes.iter().all(|byte| *byte == PATTERN) => {
            format!("{} (the pattern, not a value)", hex(bytes))
        }
        None => format!("{} (not a value)", hex(bytes)),
    }
}

/// A label, decoded.
pub fn label(label: Label) -> String {
    match label {
        Label::Empty => "empty".to_string(),
        Label::For { round, made } => {
            format!("round {}, made in period {}", round.get(), made.get())
        }
    }
}

/// What an answer or a vote made in period `made` says.
fn said(made: Tick, what: &str) -> String {
    format!("period {}, {what}", made.get())
}

/// `bytes` as an array of `N`, or `None` if they are not `N` long.
fn array<const N: usize>(bytes: &[u8]) -> Option<[u8; N]> {
    <[u8; N]>::try_from(bytes).ok()
}

/// Bytes as hex: two digits each, run together, or one byte and its count where every byte
/// is the same.
pub fn hex(bytes: &[u8]) -> String {
    match bytes {
        [first, _, ..] if bytes.iter().all(|byte| byte == first) => {
            format!("{first:02x} x{}", bytes.len())
        }
        _ => bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
    }
}

/// A finding, by the name `types` gives it, with what it names in the console's forms.
pub fn finding(finding: Finding) -> String {
    match finding {
        Finding::RoundsDiffer => "RoundsDiffer".to_string(),
        Finding::WrongLabel(part, whose) => {
            format!("WrongLabel({}, {})", part_id(part), forms::instance(whose))
        }
        Finding::PartDiffers(part, whose) => {
            format!("PartDiffers({}, {})", part_id(part), forms::instance(whose))
        }
        Finding::FixedDiffers(fixed) => format!("FixedDiffers({})", fixed_id(fixed)),
        Finding::ReferenceDiffers(fixed) => format!("ReferenceDiffers({})", fixed_id(fixed)),
        Finding::ResultMissing(step, side) => {
            format!("ResultMissing({}, {})", step_id(step), forms::side(side))
        }
        Finding::ResultsDiffer(step) => format!("ResultsDiffer({})", step_id(step)),
        Finding::NotAValue(step) => format!("NotAValue({})", step_id(step)),
        Finding::NotAllowed(step) => format!("NotAllowed({})", step_id(step)),
    }
}

/// A part's id, as its part's word, or by its number if the scope has no such part.
fn part_id(id: PartId) -> String {
    Row::of(id).map_or_else(|| format!("part {}", id.index()), forms::part)
}

/// A step's id, as the word of the part it makes, or by its number if the scope has no
/// such step.
fn step_id(id: StepId) -> String {
    Row::of(id.part()).map_or_else(|| format!("step {}", id.index()), forms::part)
}

/// A fixed thing's id, as its name's form, or by its number if the scope has no such
/// thing.
fn fixed_id(id: FixedId) -> String {
    Fixed::from_id(id).map_or_else(
        || format!("fixed id {}", id.index()),
        |fixed| forms::name(Name::Fixed(fixed)),
    )
}

/// A verdict: clear for a round, or what was found.
pub fn verdict(verdict: Verdict) -> String {
    match verdict {
        Verdict::Clear { round } => format!("clear for round {}", round.get()),
        Verdict::Found(one) => format!("found {}", finding(one)),
    }
}

/// What a vote says.
pub fn say(say: Say) -> String {
    match say {
        Say::Yes { round } => format!("yes for round {}", round.get()),
        Say::No => "no".to_string(),
    }
}

/// What a row of the screen shows: its row's number, from 1 at the top, as the terminal's
/// code names it, and its cells, without the spaces at their end.
pub fn row(row: &ScreenRow) -> String {
    let cells: String = row
        .cells()
        .iter()
        .map(|cell| char::from(cell.get()))
        .collect();
    format!(
        "row {:02}: {}",
        row.place().index().saturating_add(1),
        cells.trim_end()
    )
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use sos_parts::counter::Counter;
    use sos_parts::tables::Doing;
    use sos_sim::Machine;
    use sos_types::{Hart, Instance, Seat, Side, SlotId};

    #[test]
    fn a_row_is_said_by_its_number_from_one_and_its_cells_without_the_spaces_at_their_end() {
        use sos_parts::screen::row::Place;
        let mut cells = [b' '; sos_parts::screen::COLUMNS];
        cells[..5].copy_from_slice(b"a b\x1b ");
        let top = ScreenRow::new(Place::TOP, &cells);
        assert_eq!(row(&top), "row 01: a b.");
        let last = ScreenRow::new(Place::new(23).unwrap(), &[b' '; 80]);
        assert_eq!(row(&last), "row 24: ");
    }

    fn said_at_boot(form: &str) -> String {
        let machine = Machine::boot().unwrap();
        let name = forms::read_name(form).unwrap();
        bytes(name, machine.read(name).unwrap())
    }

    #[test]
    fn memory_at_boot_says_what_the_page_says_it_holds() {
        assert_eq!(
            said_at_boot("counter.A.0.label"),
            "round 0, made in period 0"
        );
        assert_eq!(said_at_boot("counter.m2.0.bytes"), "value 0");
        assert_eq!(said_at_boot("counter.B.1.label"), "empty");
        assert_eq!(said_at_boot("counter.B.1.bytes"), "00 x72 (not a value)");
        assert_eq!(said_at_boot("round.h3"), "0");
        assert_eq!(said_at_boot("first.c.h0"), "00 x18 (does not decode)");
        assert_eq!(said_at_boot("vote.h1.h2"), "00 x18 (does not decode)");
        assert_eq!(said_at_boot("stage.counter.A"), "00 x72 (not a value)");
        assert_eq!(said_at_boot("fixed.5"), "05005a5a5a5a5a5a");
        assert_eq!(said_at_boot("ref.m1.5"), "05005a5a5a5a5a5a");
    }

    #[test]
    fn answers_and_votes_say_their_period_and_what_they_say_by_the_names_types_gives() {
        let row = Row::all().next().unwrap();
        let found = Verdict::Found(Finding::PartDiffers(
            PartId::of::<0>(),
            Instance::Side(Side::A),
        ));
        let first = Name::First {
            by: Seat::Coordinator,
            copy: Hart::H0,
        };
        let second = Name::Second {
            by: Seat::Coordinator,
            copy: Hart::H1,
        };
        let vote = Name::Vote {
            by: Hart::H2,
            copy: Hart::H3,
        };
        let clear = Verdict::Clear {
            round: Round::new(1),
        };
        assert_eq!(
            bytes(first, &First::new(Tick::new(2), found).encode()),
            "period 2, found PartDiffers(counter, A)"
        );
        assert_eq!(
            bytes(second, &Second::new(Tick::new(2), clear).encode()),
            "period 2, clear for round 1"
        );
        assert_eq!(
            bytes(vote, &Vote::new(Tick::new(3), Say::No).encode()),
            "period 3, no"
        );
        let yes = Say::Yes {
            round: Round::new(4),
        };
        assert_eq!(
            bytes(vote, &Vote::new(Tick::new(5), yes).encode()),
            "period 5, yes for round 4"
        );
        let label = Name::Label {
            row,
            instance: Instance::Side(Side::B),
            slot: SlotId::One,
        };
        let mut wrong = Label::Empty.encode();
        wrong[3] = 1;
        let want = format!("00000001{} (does not decode)", "00".repeat(13));
        assert_eq!(bytes(label, &wrong), want);
        let stage = Name::Stage(Doing::new(row, Side::B));
        assert_eq!(
            bytes(stage, &[PATTERN; sos_parts::kernel_part::KERNEL_PART_LEN]),
            "a5 x72 (the pattern, not a value)"
        );
        assert_eq!(
            bytes(stage, &KernelPart::untyped(Counter::new(7)).encode()),
            "value 7"
        );
    }

    #[test]
    fn every_finding_is_named_as_types_names_it() {
        let part = PartId::of::<0>();
        let step = StepId::of::<0>();
        let fixed = FixedId::new(3).unwrap();
        let want = [
            (Finding::RoundsDiffer, "RoundsDiffer"),
            (
                Finding::WrongLabel(part, Instance::Side(Side::B)),
                "WrongLabel(counter, B)",
            ),
            (
                Finding::PartDiffers(part, Instance::Member(sos_types::Third::Two)),
                "PartDiffers(counter, m2)",
            ),
            (Finding::FixedDiffers(fixed), "FixedDiffers(fixed.3)"),
            (
                Finding::ReferenceDiffers(fixed),
                "ReferenceDiffers(fixed.3)",
            ),
            (
                Finding::ResultMissing(step, Side::A),
                "ResultMissing(counter, A)",
            ),
            (Finding::ResultsDiffer(step), "ResultsDiffer(counter)"),
            (Finding::NotAValue(step), "NotAValue(counter)"),
            (Finding::NotAllowed(step), "NotAllowed(counter)"),
            (
                Finding::NotAllowed(StepId::new(9).unwrap()),
                "NotAllowed(step 9)",
            ),
        ];
        for (one, words) in want {
            assert_eq!(finding(one), words);
        }
    }

    #[test]
    fn each_part_s_decoder_reads_its_bytes_at_boot() {
        for row in Row::all() {
            assert!(PART_VALUES[row.number()](row.part_row().start()).is_some());
        }
    }
}
