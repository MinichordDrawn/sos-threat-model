//! A hart's record, as an entry. `protocol.md`, "One period", step 6.
//!
//! The entry is `period`'s, [`sos_period::record`], run over the simulator's store. These
//! are the simulator's tests of it.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::outcome::{Did, Ended, Limit, Recorded, Write};
    use crate::testing::tests::at;
    use crate::{Entry, Phase};
    use sos_parts::map::{Name, Writer};
    use sos_types::{Hart, Round, Say, Tick, Vote, HARTS};

    #[test]
    fn a_hart_that_reads_four_yes_votes_sets_its_round_number_to_the_next() {
        let mut machine = at(0, Phase::Record);
        let vote = Vote::new(Tick::new(1), Say::Yes { round: Round::ZERO }).encode();
        for hart in Hart::ALL {
            let outcome = machine.run(Entry::Record(hart), Limit::Whole);
            assert_eq!(outcome.ended, Ended::Whole, "{hart:?}");
            assert_eq!(
                outcome.did,
                Did::Record(Recorded {
                    votes: Some([vote; HARTS]),
                    set: Some(Round::new(1)),
                }),
                "{hart:?}"
            );
            assert_eq!(
                outcome.writes,
                vec![Write {
                    by: Writer::Kernel(hart),
                    name: Name::Round(hart),
                    before: Round::ZERO.encode().to_vec(),
                    after: Round::new(1).encode().to_vec(),
                }],
                "{hart:?}"
            );
        }
    }

    #[test]
    fn a_record_ended_at_every_count_gives_back_the_number_set_only_when_written() {
        let before = at(0, Phase::Record);
        for hart in Hart::ALL {
            let whole = before.clone().run(Entry::Record(hart), Limit::Whole);
            for count in 0..=whole.writes.len() {
                let outcome = before
                    .clone()
                    .run(Entry::Record(hart), Limit::Writes(count));
                let Did::Record(recorded) = outcome.did else {
                    unreachable!("a record gives back a record");
                };
                let written = outcome
                    .writes
                    .iter()
                    .find(|write| write.name == Name::Round(hart))
                    .map(|write| Round::decode(&write.after.clone().try_into().unwrap()));
                assert_eq!(recorded.set, written, "{hart:?} {count}");
            }
        }
    }
}
