//! Tests of one fault of each of the three kinds of an owner doing wrong, written out by
//! hand from `protocol.md`, start to end: what every hart read at its vote, in every
//! period from the fault's to the one after it came back; what was recorded; what repair
//! wrote; and when the system came back. `protocol.md`, "One period" and "One fault at a
//! time"; `simulator.md`, "How a run is judged".

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::judge::{judge, Judged};
    use crate::note::{Note, Read, Run};
    use crate::one::{
        Answers, Before, Clean, Code, Leave, Lie, Look, MemberEntry, OneFault, Spoils, What,
        WrongLook,
    };
    use crate::trial::run;
    use core::num::NonZeroU8;
    use sos_parts::fixed::{Fixed, Kind, Owner};
    use sos_parts::map::{Name, Writer};
    use sos_parts::tables::{Doing, Row};
    use sos_types::{
        Finding, First, Hart, Instance, Round, Seat, Second, Side, SlotId, Third, Tick, Verdict,
        HARTS, OBSERVERS,
    };

    /// One clean period comes first: the fault's period is period 2, in which round 1 is
    /// held and round 2 is made in slot 0.
    const CLEAN: Clean = Clean::One;

    fn row() -> Row {
        Row::all().next().unwrap()
    }

    /// The answers a hart's vote read, by seat, as each was for the period it was read in:
    /// its verdict, or `None` where it does not decode or is of another period.
    type Heard = [[Option<Verdict>; OBSERVERS]; 2];

    /// What one vote entry read, decoded for period `now`.
    fn heard(read: &Read, now: Tick) -> Heard {
        let first = read.first.map(|bytes| {
            First::decode(&bytes)
                .filter(|answer| answer.tick() == now)
                .map(|answer| answer.verdict())
        });
        let second = read.second.map(|bytes| {
            Second::decode(&bytes)
                .filter(|answer| answer.tick() == now)
                .map(|answer| answer.verdict())
        });
        [first, second]
    }

    /// What one period is written out to be: what each hart's vote read, in hart order; the
    /// round numbers at the start of the record phase and at its end; and who repair wrote
    /// what, in order.
    struct Period {
        number: u64,
        heard: [Heard; HARTS],
        rounds: ([u64; HARTS], [u64; HARTS]),
        repair: Vec<(Writer, Name)>,
    }

    /// Holds `run`'s periods to `want`, each, by number.
    fn holds(run: &Run, want: &[Period]) {
        for period in want {
            let note: &Note = run
                .periods
                .iter()
                .find(|note| note.period == Tick::new(period.number))
                .unwrap();
            let now = note.period;
            let read: Vec<(Hart, Heard)> = note
                .read
                .iter()
                .map(|read| (read.hart, heard(read, now)))
                .collect();
            let want_read: Vec<(Hart, Heard)> = Hart::ALL.into_iter().zip(period.heard).collect();
            assert_eq!(
                read, want_read,
                "period {}: what each hart read",
                period.number
            );
            assert_eq!(
                (note.record_start, note.record_end),
                (
                    period.rounds.0.map(Round::new),
                    period.rounds.1.map(Round::new)
                ),
                "period {}: the record",
                period.number
            );
            let repair: Vec<(Writer, Name)> = note
                .repair
                .iter()
                .map(|write| (write.by, write.name))
                .collect();
            assert_eq!(repair, period.repair, "period {}: repair", period.number);
        }
    }

    fn clear(round: u64) -> Option<Verdict> {
        Some(Verdict::Clear {
            round: Round::new(round),
        })
    }

    fn found(finding: Finding) -> Option<Verdict> {
        Some(Verdict::Found(finding))
    }

    /// Every hart read the same eight answers.
    fn all_heard(
        first: [Option<Verdict>; OBSERVERS],
        second: [Option<Verdict>; OBSERVERS],
    ) -> [Heard; HARTS] {
        [[first, second]; HARTS]
    }

    fn code(owner: Owner) -> Name {
        Name::Fixed(Fixed::of(owner, Kind::Code).unwrap())
    }

    fn one() -> NonZeroU8 {
        NonZeroU8::new(1).unwrap()
    }

    #[test]
    fn a_step_on_side_a_that_leaves_one_more_in_the_step_its_change_lands_in() {
        // Period 2. The first looks find nothing. Side A's step is let in, its code changes,
        // and it leaves round 2's value with one added, 3, which decodes and which the rule
        // allows; the kernel copies it. Side B's leaves 2. Every second look finds the two
        // results differ. Every hart votes no, nothing is recorded, and H0's repair puts
        // the step's code back from the references. Period 3 is clean and records round 2,
        // and ends right: back in one period.
        let doing = Doing::new(row(), Side::A);
        let fault = OneFault {
            clean: CLEAN,
            what: What::WrongStep {
                doing,
                code: Code::new(Kind::Code, 0, one()).unwrap(),
                leave: Leave::OneMore,
            },
        };
        let run = run(&fault).unwrap();
        let differ = found(Finding::ResultsDiffer(row().part_row().part().step()));
        holds(
            &run,
            &[
                Period {
                    number: 2,
                    heard: all_heard([clear(1); 4], [differ; 4]),
                    rounds: ([1; 4], [1; 4]),
                    repair: vec![(Writer::Kernel(Hart::H0), code(Owner::Doing(doing)))],
                },
                Period {
                    number: 3,
                    heard: all_heard([clear(1); 4], [clear(1); 4]),
                    rounds: ([1; 4], [2; 4]),
                    repair: vec![],
                },
                Period {
                    number: 4,
                    heard: all_heard([clear(2); 4], [clear(2); 4]),
                    rounds: ([2; 4], [3; 4]),
                    repair: vec![],
                },
            ],
        );
        assert_eq!(judge(&run, fault.judging()), Judged::Pass { back: Some(1) });
    }

    #[test]
    fn a_coordinator_that_tells_each_hart_another_thing_in_the_first_look_its_change_lands_in() {
        // Period 2. The three members look first and find nothing. The coordinator is let
        // in, its code changes, and it tells H0 clear, H1 clear for round 2, H2 a finding,
        // and H3 nothing, whose copy still holds period 1's answer. H0 alone has a permit:
        // side A's doing makes round 2; side B's, on H2, does not. At the second look the
        // coordinator is not entered, and the members find side B's result missing. Every
        // hart votes no, nothing is recorded, and H0's repair puts the coordinator's code
        // back. Period 3 is clean and records round 2: back in one period.
        let fault = OneFault {
            clean: CLEAN,
            what: What::WrongCoordinator {
                code: Code::new(Kind::Code, 6, one()).unwrap(),
                look: WrongLook {
                    look: Look::First,
                    answers: Answers {
                        each: [Lie::Clear, Lie::ClearNext, Lie::Finding, Lie::Nothing],
                    },
                    before: Before::all().last().unwrap(),
                },
            },
        };
        let run = run(&fault).unwrap();
        let missing_b = found(Finding::ResultMissing(
            row().part_row().part().step(),
            Side::B,
        ));
        let members = |first| [first, clear(1), clear(1), clear(1)];
        let second = [None, missing_b, missing_b, missing_b];
        holds(
            &run,
            &[
                Period {
                    number: 2,
                    heard: [
                        [members(clear(1)), second],
                        [members(clear(2)), second],
                        [members(found(Finding::RoundsDiffer)), second],
                        [members(None), second],
                    ],
                    rounds: ([1; 4], [1; 4]),
                    repair: vec![(
                        Writer::Kernel(Hart::H0),
                        code(Owner::Observer(Seat::Coordinator)),
                    )],
                },
                Period {
                    number: 3,
                    heard: all_heard([clear(1); 4], [clear(1); 4]),
                    rounds: ([1; 4], [2; 4]),
                    repair: vec![],
                },
            ],
        );
        assert_eq!(judge(&run, fault.judging()), Judged::Pass { back: Some(1) });
    }

    #[test]
    fn a_member_that_spoils_its_own_slot_for_the_round_in_the_step_4_its_change_lands_in() {
        // Period 2 is clean and records round 2. In repair, H2's kernel finds nothing to put
        // right and lets member 1 in for step 4; its code changes, and it spoils its own
        // slot for round 2. Four instances of five still hold round 2's value.
        //
        // Period 3. Member 1 is not entered at either look. The coordinator and member 2
        // find its copy differs; member 0 finds its code differs. No hart has a permit,
        // the second looks find side A's result missing, every hart votes no, and nothing
        // is recorded. In repair H2's kernel puts member 1's code back; then member 1 is
        // entered for step 4 and puts its own slot right from the other four, bytes and
        // label. Period 3 ends right, and period 4 records round 3: back in one period.
        let member = Third::One;
        let me = Seat::Member(member);
        let fault = OneFault {
            clean: CLEAN,
            what: What::WrongMember {
                member,
                code: Code::new(Kind::Code, 2, one()).unwrap(),
                spoils: Spoils::all().next().unwrap(),
                wrong_in: MemberEntry::StepFour,
            },
        };
        let run = run(&fault).unwrap();
        let part = row().part_row().part();
        let differs = found(Finding::PartDiffers(part, Instance::Member(member)));
        let its_code = Fixed::of(Owner::Observer(me), Kind::Code).unwrap();
        let missing_a = found(Finding::ResultMissing(part.step(), Side::A));
        let (bytes, label) = (
            Name::Bytes {
                row: row(),
                instance: Instance::Member(member),
                slot: SlotId::Zero,
            },
            Name::Label {
                row: row(),
                instance: Instance::Member(member),
                slot: SlotId::Zero,
            },
        );
        holds(
            &run,
            &[
                Period {
                    number: 2,
                    heard: all_heard([clear(1); 4], [clear(1); 4]),
                    rounds: ([1; 4], [2; 4]),
                    repair: vec![],
                },
                Period {
                    number: 3,
                    heard: all_heard(
                        [
                            differs,
                            found(Finding::FixedDiffers(its_code.id())),
                            None,
                            differs,
                        ],
                        [missing_a, missing_a, None, missing_a],
                    ),
                    rounds: ([2; 4], [2; 4]),
                    repair: vec![
                        (Writer::Kernel(Hart::H2), Name::Fixed(its_code)),
                        (Writer::Observer(me), bytes),
                        (Writer::Observer(me), label),
                    ],
                },
                Period {
                    number: 4,
                    heard: all_heard([clear(2); 4], [clear(2); 4]),
                    rounds: ([2; 4], [3; 4]),
                    repair: vec![],
                },
            ],
        );
        assert_eq!(judge(&run, fault.judging()), Judged::Pass { back: Some(1) });
    }
}
