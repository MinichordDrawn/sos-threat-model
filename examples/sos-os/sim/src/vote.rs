//! A hart's vote, as an entry. `protocol.md`, "One period", step 5, and "Why a vote".
//!
//! The entry is `period`'s, [`sos_period::vote`], run over the simulator's store. These are
//! the simulator's tests of it.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::outcome::{Did, Ended, Limit, Voted, Write};
    use crate::testing::tests::at;
    use crate::{Entry, Phase};
    use sos_parts::map::{Name, Writer};
    use sos_types::{First, Hart, Round, Say, Second, Tick, Verdict, Vote, OBSERVERS, VOTE_LEN};

    #[test]
    fn a_hart_votes_on_its_own_eight_answers_and_writes_its_vote_to_each_hart_in_order() {
        let mut machine = at(0, Phase::Vote);
        let now = Tick::new(1);
        let clear = Verdict::Clear { round: Round::ZERO };
        let first = First::new(now, clear).encode();
        let second = Second::new(now, clear).encode();
        let vote = Vote::new(now, Say::Yes { round: Round::ZERO });
        for hart in Hart::ALL {
            let outcome = machine.run(Entry::Vote(hart), Limit::Whole);
            assert_eq!(outcome.ended, Ended::Whole, "{hart:?}");
            assert_eq!(
                outcome.did,
                Did::Vote(Voted {
                    first: Some([first; OBSERVERS]),
                    second: Some([second; OBSERVERS]),
                    vote: Some(vote),
                }),
                "{hart:?}"
            );
            let want: Vec<Write> = Hart::ALL
                .map(|copy| Write {
                    by: Writer::Kernel(hart),
                    name: Name::Vote { by: hart, copy },
                    before: vec![0; VOTE_LEN],
                    after: vote.encode().to_vec(),
                })
                .to_vec();
            assert_eq!(outcome.writes, want, "{hart:?}");
        }
    }
}
