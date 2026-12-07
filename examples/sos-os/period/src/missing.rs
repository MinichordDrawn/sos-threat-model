//! Tests of what each piece does with a small thing that is not there: its two copies
//! differ. `harts.md`, "A copy out of more than one word is made twice, and the two must
//! agree": an answer or a vote that is absent, a slot that does not hold its round, a result
//! that is missing. The plain store gives one name's two copies as differing, and each
//! piece that reads it is run.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::plain::{at, now, Plain, Stop};
    use crate::writes::LAST;
    use crate::{run_piece, Did, End, Filled, Looked, Piece, Recorded, Stepped, Voted};
    use sos_parts::map::{Name, Writer};
    use sos_parts::tables::{Doing, Row};
    use sos_types::{
        Finding, Hart, Instance, Phase, Round, Say, Seat, Side, SlotId, Third, Verdict, Vote,
    };

    /// Clean periods before the piece's: one, so the piece is in period 2, round 1 is held
    /// in slot 1, and round 2 is made in slot 0.
    const BEFORE: u64 = 1;

    /// The slot of the round held.
    const R: SlotId = SlotId::One;

    /// The slot the next round is made in.
    const N: SlotId = SlotId::Zero;

    fn row() -> Row {
        Row::all().next().unwrap()
    }

    fn side_a() -> Doing {
        Doing::new(row(), Side::A)
    }

    /// Runs `piece` over `store` in period 2.
    fn run(store: &mut Plain, piece: Piece) -> crate::Ran<Stop> {
        run_piece(store, now(2), piece)
    }

    /// The vote a vote's piece noted, if it was one and noted one.
    fn vote_of(did: Did) -> Option<Vote> {
        match did {
            Did::Vote(Voted { vote }) => vote,
            _ => None,
        }
    }

    /// The verdict a look's piece noted, if it was one and noted one.
    fn verdict_of(did: Did) -> Option<Verdict> {
        match did {
            Did::Look(Looked { verdict }) => verdict,
            _ => None,
        }
    }

    /// Runs `piece` to move memory on.
    fn go(store: &mut Plain, piece: Piece) {
        let ran = run(store, piece);
        assert!(!matches!(ran.end, End::Stopped(_)), "{piece:?}: {ran:?}");
    }

    #[test]
    fn a_first_answer_not_there_leaves_its_hart_no_permit_and_a_vote_of_no() {
        let doing = side_a();
        let hart = doing.hart();
        for by in Seat::ALL {
            let absent = Name::First { by, copy: hart };
            let mut store = at(BEFORE, Phase::Work).not_there(absent);
            let ran = run(&mut store, Piece::CheckAndFill(doing));
            assert_eq!(ran.end, End::Ends, "{by:?}");
            assert_eq!(
                ran.did,
                Did::CheckAndFill(Filled {
                    permit: Some(false),
                    enters: None
                }),
                "{by:?}"
            );
            assert_eq!(store.writes().count(), 0, "{by:?}");

            let mut store = at(BEFORE, Phase::Vote).not_there(absent);
            let ran = run(&mut store, Piece::Vote(hart));
            let vote = vote_of(ran.did).unwrap();
            assert_eq!(vote.say(), Say::No, "{by:?}");
            assert_eq!(store.writes().count(), 4);
        }
    }

    #[test]
    fn a_second_answer_not_there_is_a_vote_of_no() {
        for by in Seat::ALL {
            let absent = Name::Second { by, copy: Hart::H1 };
            let mut store = at(BEFORE, Phase::Vote).not_there(absent);
            let ran = run(&mut store, Piece::Vote(Hart::H1));
            let vote = vote_of(ran.did).unwrap();
            assert_eq!(vote.say(), Say::No, "{by:?}");
        }
        let mut whole = at(BEFORE, Phase::Vote);
        let vote = vote_of(run(&mut whole, Piece::Vote(Hart::H1)).did).unwrap();
        assert_eq!(
            vote.say(),
            Say::Yes {
                round: Round::new(1)
            }
        );
    }

    #[test]
    fn a_vote_not_there_is_not_counted_and_nothing_is_recorded() {
        for by in Hart::ALL {
            let absent = Name::Vote { by, copy: Hart::H2 };
            let mut store = at(BEFORE, Phase::Record).not_there(absent);
            let ran = run(&mut store, Piece::Record(Hart::H2));
            assert_eq!(ran.did, Did::Record(Recorded { set: None }), "{by:?}");
            assert_eq!(store.writes().count(), 0, "{by:?}");
        }
        let mut whole = at(BEFORE, Phase::Record);
        let ran = run(&mut whole, Piece::Record(Hart::H2));
        assert_eq!(
            ran.did,
            Did::Record(Recorded {
                set: Some(Round::new(2))
            })
        );
    }

    #[test]
    fn a_look_whose_last_answer_is_not_there_is_made_again() {
        for seat in Seat::ALL {
            let mut store = at(BEFORE, Phase::FirstLook);
            go(&mut store, Piece::FirstLook(seat));
            // Made whole: begun again it writes nothing.
            let mut again = store.refusing_after(None);
            go(&mut again, Piece::FirstLook(seat));
            assert_eq!(again.writes().count(), 0, "{seat:?}");
            // Its last answer not there: it is made again, whole.
            let absent = Name::First {
                by: seat,
                copy: LAST,
            };
            let mut store = store.not_there(absent);
            let ran = run(&mut store, Piece::FirstLook(seat));
            assert!(
                matches!(ran.did, Did::Look(Looked { verdict: Some(_) })),
                "{seat:?}"
            );
            assert_eq!(store.writes().count(), 4, "{seat:?}");
        }
    }

    #[test]
    fn a_slot_not_there_holds_no_round_so_neither_the_fill_nor_the_step_goes_on() {
        // The fill looks at the label alone, so it is the label not there that it meets;
        // the step reads the slot whole, and meets either.
        let doing = side_a();
        let row = row();
        let instance = Instance::Side(Side::A);
        let label = Name::Label {
            row,
            instance,
            slot: R,
        };
        let bytes = Name::Bytes {
            row,
            instance,
            slot: R,
        };
        let mut store = at(BEFORE, Phase::Work).not_there(label);
        let ran = run(&mut store, Piece::CheckAndFill(doing));
        assert_eq!(
            ran.did,
            Did::CheckAndFill(Filled {
                permit: Some(true),
                enters: Some(false)
            })
        );
        assert_eq!(store.writes().count(), 0);
        for absent in [label, bytes] {
            let mut filled = at(BEFORE, Phase::Work);
            go(&mut filled, Piece::CheckAndFill(doing));
            let mut store = filled.not_there(absent);
            let ran = run(&mut store, Piece::Step(doing));
            assert_eq!(
                ran.did,
                Did::Step(Stepped {
                    labelled: Some(false),
                    wrote: false
                }),
                "{absent:?}"
            );
            assert_eq!(store.writes().count(), 0, "{absent:?}");
        }
    }

    #[test]
    fn a_stage_not_there_is_a_result_missing_the_step_writes_nothing_and_the_copy_copies_nothing() {
        let doing = side_a();
        let stage = Name::Stage(doing);
        let mut filled = at(BEFORE, Phase::Work);
        go(&mut filled, Piece::CheckAndFill(doing));
        let mut store = filled.not_there(stage);
        let ran = run(&mut store, Piece::Step(doing));
        assert_eq!(ran.end, End::GoesOn);
        assert_eq!(
            ran.did,
            Did::Step(Stepped {
                labelled: Some(true),
                wrote: false
            })
        );
        assert_eq!(store.writes().count(), 0);

        let mut stepped = filled.refusing_after(None);
        go(&mut stepped, Piece::Step(doing));
        let mut store = stepped.not_there(stage);
        let ran = run(&mut store, Piece::Copy(doing));
        assert_eq!(ran.end, End::Ends);
        assert_eq!(store.writes().count(), 0);
    }

    #[test]
    fn a_member_whose_copy_of_side_a_s_result_is_not_there_copies_nothing_and_finds_it_missing() {
        let me = Third::One;
        let row = row();
        let a = Instance::Side(Side::A);
        let absent = Name::Label {
            row,
            instance: a,
            slot: N,
        };
        let mut store = at(BEFORE, Phase::SecondLook).not_there(absent);
        let ran = run(&mut store, Piece::SecondLook(Seat::Member(me)));
        let verdict = verdict_of(ran.did).unwrap();
        assert_eq!(
            verdict,
            Verdict::Found(Finding::ResultMissing(row.part_row().step(), Side::A))
        );
        // Its four answers and nothing of the slot.
        assert_eq!(store.writes().count(), 4);
        assert!(store
            .writes()
            .all(|(by, name)| by == Writer::Observer(Seat::Member(me))
                && matches!(name, Name::Second { .. })));
    }
}
