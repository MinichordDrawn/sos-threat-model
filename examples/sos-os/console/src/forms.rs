//! The one table of text forms: every name of the map, and every hart, observer, instance,
//! side and slot, has one short form, the same wherever it is shown and what a person types
//! to name it. The names are `parts::map`'s, one for each row of `protocol.md`'s table
//! under "Everything that is stored", and for each stage.
//!
//! | Thing | Form | For example |
//! | --- | --- | --- |
//! | a part | its word in [`PART_WORDS`] | `counter` |
//! | a hart | `h` and its number | `h2` |
//! | an observer | `c` for the coordinator, `m` and the number for a member | `c`, `m1` |
//! | an instance, a side | `A` or `B` for a side, the member's form for a copy | `A`, `m0` |
//! | a slot | its number | `0`, `1` |
//! | a slot's label | part, instance, slot, `label` | `counter.A.0.label` |
//! | a slot's bytes | part, instance, slot, `bytes` | `counter.m1.1.bytes` |
//! | a round number | `round` and its hart | `round.h2` |
//! | a first answer | `first`, its observer, the hart whose copy it is | `first.c.h0` |
//! | a second answer | `second`, its observer, the hart whose copy it is | `second.m0.h3` |
//! | a vote | `vote`, the hart that voted, the hart whose copy it is | `vote.h1.h2` |
//! | a reference | `ref`, its member, the fixed thing's id | `ref.m0.5` |
//! | a piece of code or a page table | `fixed` and its id | `fixed.5` |
//! | a stage | `stage`, its part, its side | `stage.counter.A` |
//!
//! Each kind is printed by one function, and read back by finding the one thing whose
//! printed form is the text. So the reading is the reverse of the printing by how it is
//! made, and no second table can drift from the first.

use sos_parts::map::{Name, Writer};
use sos_parts::tables::{Row, PARTS};
use sos_sim::{Entry, Phase};
use sos_types::{Hart, Instance, Seat, Side, SlotId};

/// The word for each part, in the order of the part table.
pub const PART_WORDS: [&str; PARTS] = ["counter"];

/// The form of `name`.
pub fn name(name: Name) -> String {
    match name {
        Name::Label {
            row,
            instance: whose,
            slot: which,
        } => format!("{}.{}.{}.label", part(row), instance(whose), slot(which)),
        Name::Bytes {
            row,
            instance: whose,
            slot: which,
        } => format!("{}.{}.{}.bytes", part(row), instance(whose), slot(which)),
        Name::Round(of) => format!("round.{}", hart(of)),
        Name::First { by, copy } => format!("first.{}.{}", seat(by), hart(copy)),
        Name::Second { by, copy } => format!("second.{}.{}", seat(by), hart(copy)),
        Name::Vote { by, copy } => format!("vote.{}.{}", hart(by), hart(copy)),
        Name::Reference { member, of } => {
            format!("ref.{}.{}", seat(Seat::Member(member)), of.id().index())
        }
        Name::Fixed(fixed) => format!("fixed.{}", fixed.id().index()),
        Name::StagePeriod(doing) => {
            format!("stage.{}.{}.period", part(doing.row()), side(doing.side()))
        }
        Name::Stage(doing) => format!("stage.{}.{}", part(doing.row()), side(doing.side())),
        Name::Input(copy) => format!("input.{}", copy.index()),
    }
}

/// The name whose form is `text`, or `None` if no name has it.
pub fn read_name(text: &str) -> Option<Name> {
    Name::all().find(|one| name(*one) == text)
}

/// The word for `row`'s part: its word in [`PART_WORDS`]. The table has a word for every
/// row, so a row past it is no row of the tables; it is shown by its number.
pub fn part(row: Row) -> String {
    PART_WORDS.get(row.number()).map_or_else(
        || format!("part{}", row.number()),
        |word| (*word).to_string(),
    )
}

/// The form of a hart.
pub fn hart(hart: Hart) -> String {
    format!("h{}", hart.index())
}

/// The hart whose form is `text`.
pub fn read_hart(text: &str) -> Option<Hart> {
    Hart::ALL.into_iter().find(|one| hart(*one) == text)
}

/// The form of an observer.
pub fn seat(seat: Seat) -> String {
    match seat {
        Seat::Coordinator => "c".to_string(),
        Seat::Member(third) => format!("m{}", third.index()),
    }
}

/// The form of an instance: a side's, or the form of the member whose copy it is.
pub fn instance(instance: Instance) -> String {
    match instance {
        Instance::Side(one) => side(one),
        Instance::Member(third) => seat(Seat::Member(third)),
    }
}

/// The form of a side.
pub fn side(side: Side) -> String {
    match side {
        Side::A => "A".to_string(),
        Side::B => "B".to_string(),
    }
}

/// The form of a slot.
pub fn slot(slot: SlotId) -> String {
    slot.index().to_string()
}

/// The form of an entry: what it is and whose, as `first look c`, `doing counter.A`,
/// `vote h2`.
pub fn entry(entry: Entry) -> String {
    let whose = match entry {
        Entry::FirstLook(by) | Entry::SecondLook(by) => seat(by),
        Entry::Doing(doing) => format!("{}.{}", part(doing.row()), side(doing.side())),
        Entry::Vote(of) | Entry::Record(of) | Entry::Repair(of) => hart(of),
        Entry::Drain | Entry::Send => hart(entry.hart()),
    };
    format!("{} {whose}", phase_of(entry))
}

/// The word for what an entry is: its phase's form, but a doing is a doing and the send a
/// send, in the work phase.
fn phase_of(entry: Entry) -> String {
    match entry {
        Entry::Doing(_) => "doing".to_string(),
        Entry::Send => "send".to_string(),
        Entry::Drain => "drain".to_string(),
        Entry::FirstLook(_)
        | Entry::SecondLook(_)
        | Entry::Vote(_)
        | Entry::Record(_)
        | Entry::Repair(_) => phase(entry.phase()),
    }
}

/// The form of a phase.
pub fn phase(phase: Phase) -> String {
    match phase {
        Phase::FirstLook => "first look",
        Phase::Work => "work",
        Phase::SecondLook => "second look",
        Phase::Vote => "vote",
        Phase::Record => "record",
        Phase::Repair => "repair",
    }
    .to_string()
}

/// The form of a writer: a hart's kernel by the hart's form, an observer by its own, a
/// doing's step as `step` and its doing's part and side.
pub fn writer(writer: Writer) -> String {
    match writer {
        Writer::Kernel(of) => hart(of),
        Writer::Observer(by) => seat(by),
        Writer::Step(doing) => format!("step {}.{}", part(doing.row()), side(doing.side())),
        Writer::Nobody => "nobody".to_string(),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use sos_parts::fixed::Fixed;
    use sos_parts::tables::Doing;
    use sos_types::{FixedId, Third};

    #[test]
    fn every_name_s_form_goes_round_and_no_two_names_share_a_form() {
        for one in Name::all() {
            let form = name(one);
            assert_eq!(read_name(&form), Some(one), "{form}");
            let sharing = Name::all().filter(|other| name(*other) == form).count();
            assert_eq!(sharing, 1, "{form}");
        }
        for one in Hart::ALL {
            assert_eq!(read_hart(&hart(one)), Some(one));
        }
    }

    #[test]
    fn the_forms_are_those_the_readme_gives() {
        let row = Row::all().next().unwrap();
        let fixed = Fixed::from_id(FixedId::new(5).unwrap()).unwrap();
        let (a, m1) = (Instance::Side(Side::A), Instance::Member(Third::One));
        let want = [
            (
                "counter.A.0.label",
                Name::Label {
                    row,
                    instance: a,
                    slot: SlotId::Zero,
                },
            ),
            (
                "counter.m1.1.bytes",
                Name::Bytes {
                    row,
                    instance: m1,
                    slot: SlotId::One,
                },
            ),
            ("round.h2", Name::Round(Hart::H2)),
            (
                "first.c.h0",
                Name::First {
                    by: Seat::Coordinator,
                    copy: Hart::H0,
                },
            ),
            (
                "second.m0.h3",
                Name::Second {
                    by: Seat::Member(Third::Zero),
                    copy: Hart::H3,
                },
            ),
            (
                "vote.h1.h2",
                Name::Vote {
                    by: Hart::H1,
                    copy: Hart::H2,
                },
            ),
            (
                "ref.m0.5",
                Name::Reference {
                    member: Third::Zero,
                    of: fixed,
                },
            ),
            ("fixed.5", Name::Fixed(fixed)),
            ("stage.counter.A", Name::Stage(Doing::new(row, Side::A))),
        ];
        for (form, one) in want {
            assert_eq!(name(one), form);
            assert_eq!(read_name(form), Some(one));
        }
    }

    #[test]
    fn text_that_is_no_name_s_form_names_nothing() {
        for text in [
            "",
            "counter",
            "counter.A.2.bytes",
            "round.h4",
            "fixed.20",
            "COUNTER.A.0.label",
        ] {
            assert_eq!(read_name(text), None, "{text}");
        }
    }

    #[test]
    fn entries_phases_and_writers_have_their_forms() {
        let row = Row::all().next().unwrap();
        let m1 = Seat::Member(Third::One);
        let want = [
            (Entry::FirstLook(Seat::Coordinator), "first look c"),
            (Entry::Doing(Doing::new(row, Side::B)), "doing counter.B"),
            (Entry::SecondLook(m1), "second look m1"),
            (Entry::Vote(Hart::H2), "vote h2"),
            (Entry::Record(Hart::H1), "record h1"),
            (Entry::Repair(Hart::H3), "repair h3"),
        ];
        for (one, form) in want {
            assert_eq!(entry(one), form);
        }
        let phases = Phase::ALL.map(phase);
        let want = [
            "first look",
            "work",
            "second look",
            "vote",
            "record",
            "repair",
        ];
        assert_eq!(phases, want);
        assert_eq!(writer(Writer::Kernel(Hart::H0)), "h0");
        assert_eq!(writer(Writer::Observer(m1)), "m1");
        assert_eq!(writer(Writer::Nobody), "nobody");
    }
}
