//! What a small thing that is not there is, to each reader. `harts.md`, "A copy out of more
//! than one word is made twice, and the two must agree": if they differ, the thing is read
//! as not there; for an answer or a vote that is one that is absent, and for a slot it is a
//! slot that does not hold its round. For a stage's bytes it is a result that is missing,
//! which the doing says where it reads them.
//!
//! The rules read an answer, a vote and a slot as bytes, and are never told how memory was
//! read. So a thing not there is handed to them as bytes no writer writes and no kind
//! decodes: the pattern throughout, which `types` holds four bits from every tag. An
//! answer or a vote of the pattern names no round and no period, so it is absent to the
//! gate, the vote, the record and to `once`; a slot labelled with the pattern names no
//! round, and is the same as no slot, itself included. The tests below hold each to the
//! rule that reads it.

use crate::carry::pattern_of;
use crate::read::Out;
use sos_rules::view::SlotView;
use sos_types::{ANSWER_LEN, LABEL_LEN, PATTERN, VOTE_LEN};

/// The bytes of an answer that is absent.
const ABSENT_ANSWER: [u8; ANSWER_LEN] = [PATTERN; ANSWER_LEN];

/// The bytes of a vote that is absent.
const ABSENT_VOTE: [u8; VOTE_LEN] = [PATTERN; VOTE_LEN];

/// The label of a slot not there.
static NO_LABEL: [u8; LABEL_LEN] = [PATTERN; LABEL_LEN];

/// An answer copied out, or one that is absent where it is not there.
pub(crate) const fn answer(out: Out<[u8; ANSWER_LEN]>) -> [u8; ANSWER_LEN] {
    match out {
        Out::There(bytes) => bytes,
        Out::NotThere => ABSENT_ANSWER,
    }
}

/// A vote copied out, or one that is absent where it is not there.
pub(crate) const fn vote(out: Out<[u8; VOTE_LEN]>) -> [u8; VOTE_LEN] {
    match out {
        Out::There(bytes) => bytes,
        Out::NotThere => ABSENT_VOTE,
    }
}

/// A slot not there, whose bytes are `size` long: one that does not hold its round, nor
/// any, and is the same as no slot. `None` for bytes longer than the largest part, which the
/// part table never gives.
pub(crate) fn slot(size: usize) -> Option<SlotView<'static>> {
    Some(SlotView::new(&NO_LABEL, pattern_of(size)?))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use sos_parts::map::Name;
    use sos_parts::tables::Row;
    use sos_rules::once::{self, Once};
    use sos_rules::{record, vote as rule};
    use sos_types::{
        First, Instance, Label, Round, Say, Second, Side, SlotId, Tick, Verdict, Vote, HARTS,
        OBSERVERS,
    };

    const NOW: Tick = Tick::new(7);

    fn clear() -> Verdict {
        Verdict::Clear {
            round: Round::new(3),
        }
    }

    #[test]
    fn an_answer_or_a_vote_not_there_decodes_as_nothing() {
        let (answer, vote) = (answer(Out::NotThere), vote(Out::NotThere));
        assert_eq!(First::decode(&answer), None);
        assert_eq!(Second::decode(&answer), None);
        assert_eq!(Vote::decode(&vote), None);
    }

    #[test]
    fn a_thing_there_is_its_bytes() {
        let first = First::new(NOW, clear()).encode();
        assert_eq!(answer(Out::There(first)), first);
        let said = Vote::new(NOW, Say::No).encode();
        assert_eq!(vote(Out::There(said)), said);
    }

    #[test]
    fn a_look_whose_last_answer_is_not_there_is_made() {
        assert_eq!(once::first(NOW, &answer(Out::NotThere)), Once::Make);
        assert_eq!(once::second(NOW, &answer(Out::NotThere)), Once::Make);
    }

    #[test]
    fn one_answer_not_there_is_a_vote_of_no_and_one_vote_not_there_records_nothing() {
        let firsts = [First::new(NOW, clear()).encode(); OBSERVERS];
        let seconds = [Second::new(NOW, clear()).encode(); OBSERVERS];
        let yes = rule::vote(NOW, &firsts, &seconds);
        assert_eq!(
            yes.say(),
            Say::Yes {
                round: Round::new(3)
            }
        );
        for k in 0..OBSERVERS {
            let mut absent = firsts;
            absent[k] = answer(Out::NotThere);
            assert_eq!(rule::vote(NOW, &absent, &seconds).say(), Say::No, "{k}");
            let mut absent = seconds;
            absent[k] = answer(Out::NotThere);
            assert_eq!(rule::vote(NOW, &firsts, &absent).say(), Say::No, "{k}");
        }
        let votes = [yes.encode(); HARTS];
        assert_eq!(record::record(NOW, &votes), Some(Round::new(4)));
        for k in 0..HARTS {
            let mut absent = votes;
            absent[k] = vote(Out::NotThere);
            assert_eq!(record::record(NOW, &absent), None, "{k}");
        }
    }

    #[test]
    fn a_slot_not_there_holds_no_round_and_is_the_same_as_no_slot_itself_included() {
        let row = Row::all().next().unwrap();
        let name = Name::Bytes {
            row,
            instance: Instance::Side(Side::A),
            slot: SlotId::Zero,
        };
        let not_there = slot(name.place().length()).unwrap();
        assert_eq!(not_there.bytes().len(), name.place().length());
        assert_eq!(not_there.label(), None);
        for round in [0, 1, 3, u64::MAX] {
            assert!(!not_there.names_round(Round::new(round)));
            assert!(!not_there.names_round_and_period(Round::new(round), NOW));
        }
        assert!(!not_there.same(&not_there));
        let label = Label::For {
            round: Round::new(3),
            made: NOW,
        }
        .encode();
        let there = SlotView::new(&label, not_there.bytes());
        assert!(!there.same(&not_there) && !not_there.same(&there));
    }
}
