//! The walk of the console's README, as a test: boot, one period, one byte of side A's
//! slot for the round changed by hand, a period that finds it and puts it right, and a
//! period that records the round. `protocol.md`, "One fault at a time", the first row: a
//! side's slot for `r` changed before the first look. The text is held to the machine's
//! own outcomes, from a second machine run beside the console with `Machine::clean_period`.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::command::Command;
    use crate::console::{Console, Reply};
    use crate::forms;
    use crate::report::tests::{joined, said};
    use sos_parts::map::{Name, Writer};
    use sos_sim::{Did, Entry, Looked, Outcome, Recorded};
    use sos_types::{Hart, Round, Verdict};

    /// What each hart's record set, as the machine gave it back.
    fn set(outcomes: &[Outcome]) -> Vec<(Hart, Option<Round>)> {
        outcomes
            .iter()
            .filter_map(|outcome| match (outcome.entry, outcome.did) {
                (Entry::Record(hart), Did::Record(Recorded { set, .. })) => Some((hart, set)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_byte_of_side_a_s_slot_is_found_by_all_four_put_right_and_the_round_then_recorded() {
        let mut console = Console::boot().unwrap();
        let text = console.apply(Command::Period);
        assert_eq!(
            joined(&text)[0],
            "period 1: round 1 recorded by h0 h1 h2 h3"
        );

        // Round 1 is held, so side A's slot for the round is slot 1.
        let Reply::Show(poked) = console.enter("poke counter.A.1.bytes 0 ff") else {
            unreachable!()
        };
        assert!(poked.contains("01 -> ff"), "{poked}");

        let mut beside = console.machine().clone();
        let outcomes = beside.clean_period().unwrap();
        let text = console.apply(Command::Period);
        assert_eq!(console.machine(), &beside);
        assert_eq!(joined(&text)[0], "period 2: no round recorded", "{text}");
        let mut looks = 0;
        for outcome in &outcomes {
            if let (
                Entry::FirstLook(seat),
                Did::Look(Looked {
                    verdict: Some(verdict),
                }),
            ) = (outcome.entry, outcome.did)
            {
                assert!(matches!(verdict, Verdict::Found(_)), "{seat:?}");
                let words = crate::said::verdict(verdict);
                assert_eq!(said(&text, "first look", &forms::seat(seat)), Some(words));
                looks += 1;
            }
        }
        assert_eq!(looks, 4);
        assert!(set(&outcomes).iter().all(|(_, set)| set.is_none()));
        for hart in Hart::ALL {
            assert_eq!(
                said(&text, "record", &forms::hart(hart)).unwrap(),
                "set nothing"
            );
        }
        let repair = outcomes
            .iter()
            .find(|outcome| outcome.entry == Entry::Repair(Hart::H0))
            .unwrap();
        let written: Vec<String> = repair.writes.iter().map(|w| forms::name(w.name)).collect();
        assert_eq!(written, ["counter.A.1.bytes", "counter.A.1.label"]);
        let lines = joined(&text);
        for write in &repair.writes {
            assert_eq!(write.by, Writer::Kernel(Hart::H0));
            let after = crate::said::bytes(write.name, &write.after);
            let row = format!("h0: wrote {}, now {after}", forms::name(write.name));
            assert!(
                lines.iter().any(|line| line.ends_with(&row)),
                "{row}\n{text}"
            );
        }
        let bytes = forms::read_name("counter.A.1.bytes").unwrap();
        let others = forms::read_name("counter.B.1.bytes").unwrap();
        assert_eq!(
            console.machine().read(bytes),
            console.machine().read(others)
        );

        let outcomes = beside.clean_period().unwrap();
        let text = console.apply(Command::Period);
        assert_eq!(console.machine(), &beside);
        let by: Vec<String> = set(&outcomes)
            .into_iter()
            .filter(|(_, set)| *set == Some(Round::new(2)))
            .map(|(hart, _)| forms::hart(hart))
            .collect();
        assert_eq!(by.len(), 4);
        let header = format!("period 3: round 2 recorded by {}", by.join(" "));
        assert_eq!(joined(&text)[0], header);
        let round = Name::Round(Hart::H3);
        assert_eq!(
            console.machine().read(round).unwrap(),
            Round::new(2).encode()
        );
    }
}
