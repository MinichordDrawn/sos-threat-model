//! A look or a doing run as told: the caller says what the observer answers each hart, or
//! what the step leaves in its stage, in place of what the rules or the step would give.
//! `simulator.md`, "The faults", code and page tables: an observer doing wrong
//! and a step doing wrong.
//!
//! Only the told part is replaced. The writes are still made by the entry's own writer, in
//! the entry's own order, through `period`'s one-writer check: a member's second look still
//! copies side A's slot before it answers, and a doing still has its kernel's permits,
//! label check, fill and copy. Nothing here decides anything of its own.

use crate::Entry;
use sos_parts::tables::Doing;
use sos_types::{Seat, Verdict, HARTS};

/// What a step run as told leaves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Leaves {
    /// The step never says it is done: it writes nothing, and nothing is copied.
    NotDone,
    /// The step writes these bytes into its stage and says it is done. Bytes not of the
    /// stage's length are a fault, and the doing makes no further write.
    Stage(Vec<u8>),
}

/// An entry run as told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    /// The first look of the observer in `seat`, answering each hart, in hart order, with
    /// what `answers` gives; `None` is no answer to that hart.
    FirstLook {
        /// The observer.
        seat: Seat,
        /// What it answers each hart.
        answers: [Option<Verdict>; HARTS],
    },
    /// The second look of the observer in `seat`, likewise.
    SecondLook {
        /// The observer.
        seat: Seat,
        /// What it answers each hart.
        answers: [Option<Verdict>; HARTS],
    },
    /// The doing `doing`, whose step leaves `leaves`.
    Doing {
        /// The doing.
        doing: Doing,
        /// What its step leaves.
        leaves: Leaves,
    },
}

impl Told {
    /// The entry this runs.
    pub const fn entry(&self) -> Entry {
        match *self {
            Told::FirstLook { seat, .. } => Entry::FirstLook(seat),
            Told::SecondLook { seat, .. } => Entry::SecondLook(seat),
            Told::Doing { doing, .. } => Entry::Doing(doing),
        }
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
    use crate::outcome::{Did, Done, Ended, Limit, LookedAsTold, Write};
    use crate::testing::tests::at;
    use crate::{Machine, Phase};
    use sos_parts::counter::Counter;
    use sos_parts::kernel_part::KernelPart;
    use sos_parts::map::{Name, Writer};
    use sos_parts::tables::Row;
    use sos_types::{
        Finding, First, Hart, Instance, Label, Part, Round, Second, Side, SlotId, Third, Tick,
        PATTERN,
    };

    /// Period 2 of a clean run: round 1 is held, and round 2 is made in slot 0.
    const BEFORE: u64 = 1;

    fn told_answers() -> [Option<Verdict>; HARTS] {
        [
            Some(Verdict::Clear {
                round: Round::new(2),
            }),
            None,
            Some(Verdict::Found(Finding::RoundsDiffer)),
            Some(Verdict::Clear {
                round: Round::new(1),
            }),
        ]
    }

    /// The answers `told_answers` gives, as the writes of `seat` at a look, `second` or
    /// not, from all zero.
    fn answer_writes(seat: Seat, second: bool) -> Vec<Write> {
        let now = Tick::new(2);
        Hart::ALL
            .into_iter()
            .zip(told_answers())
            .filter_map(|(copy, verdict)| {
                let verdict = verdict?;
                let (name, after) = if second {
                    (
                        Name::Second { by: seat, copy },
                        Second::new(now, verdict).encode().to_vec(),
                    )
                } else {
                    (
                        Name::First { by: seat, copy },
                        First::new(now, verdict).encode().to_vec(),
                    )
                };
                Some(Write {
                    by: Writer::Observer(seat),
                    name,
                    before: memory_before(seat, copy, second),
                    after,
                })
            })
            .collect()
    }

    /// What a copy of an answer holds before the look of period 2: period 1's clear answer.
    fn memory_before(_: Seat, _: Hart, second: bool) -> Vec<u8> {
        let clear = Verdict::Clear { round: Round::ZERO };
        if second {
            Second::new(Tick::new(1), clear).encode().to_vec()
        } else {
            First::new(Tick::new(1), clear).encode().to_vec()
        }
    }

    #[test]
    fn a_first_look_as_told_writes_what_it_was_told_to_the_harts_it_was_told_in_order() {
        for seat in Seat::ALL {
            let mut machine = at(BEFORE, Phase::FirstLook);
            let told = Told::FirstLook {
                seat,
                answers: told_answers(),
            };
            let outcome = machine.run_as_told(&told, Limit::Whole);
            assert_eq!(outcome.entry, Entry::FirstLook(seat));
            assert_eq!(outcome.ended, Ended::Whole);
            assert_eq!(
                outcome.did,
                Did::LookAsTold(LookedAsTold {
                    answers: told_answers()
                })
            );
            assert_eq!(outcome.writes, answer_writes(seat, false), "{seat:?}");
        }
    }

    #[test]
    fn a_member_s_second_look_as_told_still_holds_side_a_s_result_first() {
        let mut machine = at(BEFORE, Phase::SecondLook);
        let seat = Seat::Member(Third::One);
        let told = Told::SecondLook {
            seat,
            answers: told_answers(),
        };
        let outcome = machine.run_as_told(&told, Limit::Whole);
        assert_eq!(outcome.ended, Ended::Whole);
        let row = Row::all().next().unwrap();
        let (instance, slot) = (Instance::Member(Third::One), SlotId::Zero);
        let names: Vec<Name> = outcome.writes.iter().map(|write| write.name).collect();
        let mut want = vec![
            Name::Bytes {
                row,
                instance,
                slot,
            },
            Name::Label {
                row,
                instance,
                slot,
            },
        ];
        want.extend(answer_writes(seat, true).iter().map(|write| write.name));
        assert_eq!(names, want);
        assert_eq!(outcome.writes[2..], answer_writes(seat, true));
    }

    #[test]
    fn a_doing_as_told_leaves_in_the_slot_what_it_was_told_by_the_kernel_s_own_copy() {
        let row = Row::all().next().unwrap();
        let wrong = KernelPart::untyped(Counter::new(3)).encode().to_vec();
        for (side, hart) in [(Side::A, Hart::H0), (Side::B, Hart::H2)] {
            let mut machine = at(BEFORE, Phase::Work);
            let doing = Doing::new(row, side);
            let told = Told::Doing {
                doing,
                leaves: Leaves::Stage(wrong.clone()),
            };
            let outcome = machine.run_as_told(&told, Limit::Whole);
            assert_eq!(outcome.ended, Ended::Whole);
            let (instance, slot) = (Instance::Side(side), SlotId::Zero);
            let bytes = Name::Bytes {
                row,
                instance,
                slot,
            };
            let label = Name::Label {
                row,
                instance,
                slot,
            };
            let names: Vec<Name> = outcome.writes.iter().map(|write| write.name).collect();
            assert_eq!(
                names,
                vec![
                    Name::Stage(doing),
                    Name::StagePeriod(doing),
                    Name::Stage(doing),
                    bytes,
                    label
                ]
            );
            let by: Vec<Writer> = outcome.writes.iter().map(|write| write.by).collect();
            assert_eq!(
                by,
                vec![
                    Writer::Kernel(hart),
                    Writer::Kernel(hart),
                    Writer::Step(doing),
                    Writer::Kernel(hart),
                    Writer::Kernel(hart)
                ]
            );
            assert_eq!(outcome.writes[2].after, wrong);
            assert_eq!(machine.read(bytes).unwrap(), wrong);
            assert_eq!(
                machine.read(label).unwrap(),
                Label::For {
                    round: Round::new(2),
                    made: Tick::new(2),
                }
                .encode()
            );
        }
    }

    #[test]
    fn a_doing_as_told_that_is_never_done_fills_its_stage_and_copies_nothing() {
        let row = Row::all().next().unwrap();
        let mut machine = at(BEFORE, Phase::Work);
        let doing = Doing::new(row, Side::B);
        let before: Machine = machine.clone();
        let told = Told::Doing {
            doing,
            leaves: Leaves::NotDone,
        };
        let outcome = machine.run_as_told(&told, Limit::Whole);
        assert_eq!(outcome.ended, Ended::Whole);
        assert_eq!(
            outcome.did,
            Did::Doing(Done {
                permit_at_step: Some(true),
                labelled: Some(true),
                entered: true,
                said_done: false,
                permit_at_copy: None,
            })
        );
        let names: Vec<Name> = outcome.writes.iter().map(|write| write.name).collect();
        assert_eq!(names, vec![Name::Stage(doing), Name::StagePeriod(doing)]);
        assert_eq!(
            outcome.writes[0].after,
            vec![PATTERN; sos_parts::kernel_part::KERNEL_PART_LEN]
        );
        let mut want = before;
        want.put_by_hand(
            Name::Stage(doing),
            &[PATTERN; sos_parts::kernel_part::KERNEL_PART_LEN],
        )
        .unwrap();
        want.put_by_hand(Name::StagePeriod(doing), &Tick::new(2).encode())
            .unwrap();
        assert_eq!(machine, want);
    }

    #[test]
    fn a_doing_as_told_to_leave_bytes_not_of_the_stage_s_length_stops_at_a_fault() {
        let row = Row::all().next().unwrap();
        let mut machine = at(BEFORE, Phase::Work);
        let doing = Doing::new(row, Side::A);
        let told = Told::Doing {
            doing,
            leaves: Leaves::Stage(vec![1, 2, 3]),
        };
        let outcome = machine.run_as_told(&told, Limit::Whole);
        assert_eq!(
            outcome.ended,
            Ended::Fault(crate::Fault::WrongLength {
                name: Name::Stage(doing),
                length: 3
            })
        );
        assert_eq!(outcome.writes.len(), 2);
    }

    /// The verdict a look by the rules gave, from its outcome.
    fn verdict(outcome: &crate::Outcome) -> Option<Verdict> {
        match outcome.did {
            Did::Look(looked) => looked.verdict,
            _ => None,
        }
    }

    #[test]
    fn a_look_told_the_rule_s_own_verdict_writes_what_the_look_writes() {
        // From a clean point, and from one where a member's copy differs, so that some looks
        // find something.
        let clean_first = at(BEFORE, Phase::FirstLook);
        let mut spoilt_first = clean_first.clone();
        let row = Row::all().next().unwrap();
        let own = Name::Bytes {
            row,
            instance: Instance::Member(Third::Zero),
            slot: SlotId::One,
        };
        spoilt_first
            .put_by_hand(own, &[0x11; sos_parts::kernel_part::KERNEL_PART_LEN])
            .unwrap();
        let clean_second = at(BEFORE, Phase::SecondLook);
        let mut spoilt_second = clean_second.clone();
        spoilt_second
            .put_by_hand(
                Name::Bytes {
                    row,
                    instance: Instance::Side(Side::A),
                    slot: SlotId::Zero,
                },
                &[0x11; sos_parts::kernel_part::KERNEL_PART_LEN],
            )
            .unwrap();
        let cases = [
            (clean_first, false),
            (spoilt_first, false),
            (clean_second, true),
            (spoilt_second, true),
        ];
        for (before, second) in cases {
            for seat in Seat::ALL {
                let entry = if second {
                    Entry::SecondLook(seat)
                } else {
                    Entry::FirstLook(seat)
                };
                let mut by_rule = before.clone();
                let ruled = by_rule.run(entry, Limit::Whole);
                let answers = [verdict(&ruled); HARTS];
                let told = if second {
                    Told::SecondLook { seat, answers }
                } else {
                    Told::FirstLook { seat, answers }
                };
                for count in 0..=ruled.writes.len() {
                    let mut by_rule = before.clone();
                    let ruled = by_rule.run(entry, Limit::Writes(count));
                    let mut as_told = before.clone();
                    let outcome = as_told.run_as_told(&told, Limit::Writes(count));
                    assert_eq!(outcome.writes, ruled.writes, "{entry:?} {count}");
                    assert_eq!(outcome.ended, ruled.ended, "{entry:?} {count}");
                    assert_eq!(as_told, by_rule, "{entry:?} {count}");
                }
            }
        }
    }
}
