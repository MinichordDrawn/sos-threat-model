//! Tests of `edge.md`'s table "One fault at a time, at the edge", the rows that speak of an
//! input copy, of the drain or of a stage's period, each run as a fault from boot with input
//! typed in every period, and judged. `records/briefs/105`, "What to build", stage 2: each
//! row has a test here that does what the row says, named beside the row in its comment.
//! Two rows are made otherwise, as their comments say: the third copy made no copy with the
//! in slice begun again, by hand, since no kind of fault begins an entry again; and the
//! step's entry for a page, as a byte of the step's page table. The fault run puts in
//! every fault of these kinds at every place; these hold what follows.
//!
//! And the end (`records/briefs/114`): the rows that speak of it, "Any hart stops", "H0
//! stops", the end on one side's bytes alone, typed in a period that records nothing, typed
//! twice, a side's slot changed so that it reads set where it was not typed and unset where
//! it was, and H0's send cut short or its out slice lost where the end would be asked
//! (`records/briefs/122`, item 5).

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::change::{ByteChange, Change};
    use crate::judge::{judge, Judged};
    use crate::note::{Drains, Note, Run};
    use crate::one::{Clean, OneFault, StopAt, What};
    use crate::outcome::Limit;
    use crate::place::{Between, Place, Within};
    use crate::state::{input, recorded, States};
    use crate::trial::run_typed;
    use crate::{Entry, Machine, Phase, Typed};
    use core::num::NonZeroU8;
    use sos_parts::input::{CopyId, Input};
    use sos_parts::kernel_part::KernelPart;
    use sos_parts::map::Name;
    use sos_parts::tables::Doing;
    use sos_types::{Hart, Part, Round, Tick};

    /// The fault's period in every run here: one clean period before it.
    const FAULT: u64 = 2;

    /// Two bytes typed in every period, different in each: what the device holds when
    /// that period's drain asks.
    fn typed_apart() -> Typed {
        Typed::given((1..=12_u8).map(|p| vec![b'a' + p, b'0' + p]).collect())
    }

    /// The same two bytes typed in every period.
    fn typed_alike() -> Typed {
        Typed::given(vec![b"xy".to_vec(); 12])
    }

    /// What `typed` puts in the device in `period`.
    fn bytes_of(typed: &Typed, period: u64) -> Vec<u8> {
        typed.in_period(Tick::new(period)).to_vec()
    }

    /// A stored change of `name`'s byte `at` by `turn`, landing at `at_place`, after one
    /// clean period.
    fn stored(name: Name, at: usize, turn: u8, at_place: Place) -> OneFault {
        OneFault {
            clean: Clean::One,
            what: What::Stored {
                change: Change::Byte(
                    ByteChange::new(name, at, NonZeroU8::new(turn).unwrap()).unwrap(),
                ),
                at: at_place,
            },
        }
    }

    /// The place right after the fault's period's drain, before any look.
    fn after_drain() -> Place {
        Place::Between(Between::new(Phase::FirstLook, &[Entry::Drain]).unwrap())
    }

    /// The note of `period`.
    fn note(run: &Run, period: u64) -> &Note {
        run.periods
            .iter()
            .find(|note| note.period == Tick::new(period))
            .unwrap()
    }

    /// Whether the drain of the period `note` keeps found it made already, and so did
    /// nothing.
    fn drain_made_already(note: &Note) -> bool {
        matches!(note.drains.first(), Some(Drains::Ran { drained, .. }) if drained.made == Some(true))
    }

    /// `S` of `round` in the run, after its last period.
    fn state(run: &Run, round: u64) -> Option<KernelPart> {
        let states = States::of_run(&run.periods);
        KernelPart::decode(&states.last()?.of(Round::new(round))?)
    }

    /// The value after `inputs`, one round each from the start.
    fn value_of(inputs: &[Vec<u8>]) -> KernelPart {
        inputs.iter().fold(KernelPart::START, |value, bytes| {
            value.next(&Input::of(bytes).unwrap()).unwrap()
        })
    }

    /// Holds `run` to passing, coming back in one period.
    fn passes(run: &Run, fault: &OneFault) {
        assert_eq!(judge(run, fault.judging()), Judged::Pass { back: Some(1) });
    }

    /// Row "One byte of an input copy | after the drain": the other two equal each other and
    /// are taken, on both sides; the next drain writes the copy whole.
    #[test]
    fn one_byte_of_a_copy_after_the_drain_leaves_the_other_two_taken_on_both_sides() {
        let typed = typed_apart();
        for id in CopyId::ALL {
            for at in [0, 8, 9, 23, 24, 31] {
                // Turned by 0x80, so the third copy's period does not come to name the next
                // period, which is the row below's fault.
                let fault = stored(Name::Input(id), at, 0x80, after_drain());
                let run = run_typed(&fault, &typed).unwrap();
                assert_eq!(
                    recorded(note(&run, FAULT)),
                    Some(Round::new(2)),
                    "{id:?} {at}"
                );
                let want = value_of(&[bytes_of(&typed, 1), bytes_of(&typed, 2)]);
                assert_eq!(state(&run, 2), Some(want), "{id:?} {at}");
                // The next drain wrote all three whole and alike.
                let next = note(&run, FAULT + 1);
                let copies: Vec<&[u8]> = CopyId::ALL
                    .map(|id| next.at_end(Name::Input(id)).unwrap())
                    .to_vec();
                assert!(copies.iter().all(|copy| *copy == copies[0]), "{id:?} {at}");
                passes(&run, &fault);
            }
        }
    }

    /// Row "The third copy's period, turned to this period | before the drain": the drain is
    /// not made, no two copies of this period agree, the steps write nothing and nothing is
    /// recorded; what was typed stays in the device and the next period drains it.
    #[test]
    fn the_third_copy_s_period_turned_to_this_one_before_the_drain_records_nothing_and_keeps_the_keys(
    ) {
        let typed = typed_apart();
        let turn = u8::try_from(1 ^ FAULT).unwrap();
        let fault = stored(
            Name::Input(CopyId::Third),
            24,
            turn,
            Place::Between(Between::edge(Phase::FirstLook)),
        );
        let run = run_typed(&fault, &typed).unwrap();
        let this = note(&run, FAULT);
        assert!(drain_made_already(this));
        assert_eq!(input(this), None);
        assert_eq!(recorded(this), None);
        // The next period drains what was typed in both, and records round 2 from it.
        let next = note(&run, FAULT + 1);
        let both = [bytes_of(&typed, FAULT), bytes_of(&typed, FAULT + 1)].concat();
        assert_eq!(input(next), Input::of(&both));
        assert_eq!(recorded(next), Some(Round::new(2)));
        assert_eq!(state(&run, 2), Some(value_of(&[bytes_of(&typed, 1), both])));
        passes(&run, &fault);
    }

    /// Row "The third copy's period, turned to the next period | after the drain": this
    /// period takes the first two copies; the next has no drain, and nothing is recorded in
    /// it; the period after drains.
    #[test]
    fn the_third_copy_s_period_turned_to_the_next_after_the_drain_takes_two_now_and_costs_the_next()
    {
        let typed = typed_apart();
        let turn = u8::try_from(FAULT ^ (FAULT + 1)).unwrap();
        let fault = stored(Name::Input(CopyId::Third), 24, turn, after_drain());
        let run = run_typed(&fault, &typed).unwrap();
        assert_eq!(recorded(note(&run, FAULT)), Some(Round::new(2)));
        assert_eq!(
            state(&run, 2),
            Some(value_of(&[bytes_of(&typed, 1), bytes_of(&typed, 2)]))
        );
        let next = note(&run, FAULT + 1);
        assert!(drain_made_already(next));
        assert_eq!(recorded(next), None);
        let after = note(&run, FAULT + 2);
        let both = [bytes_of(&typed, FAULT + 1), bytes_of(&typed, FAULT + 2)].concat();
        assert_eq!(input(after), Input::of(&both));
        assert_eq!(recorded(after), Some(Round::new(3)));
        passes(&run, &fault);
    }

    /// Row "The drain ends early, and H0 goes on | after no copy, one or two": after two,
    /// those two are taken; after fewer, nothing is recorded.
    #[test]
    fn a_drain_ended_after_two_copies_is_taken_and_after_fewer_records_nothing() {
        let typed = typed_apart();
        for after in 0..=2 {
            let fault = OneFault {
                clean: Clean::One,
                what: What::EndsEarly {
                    entry: Entry::Drain,
                    after,
                },
            };
            let run = run_typed(&fault, &typed).unwrap();
            let this = note(&run, FAULT);
            if after == 2 {
                assert_eq!(recorded(this), Some(Round::new(2)));
                assert_eq!(
                    state(&run, 2),
                    Some(value_of(&[bytes_of(&typed, 1), bytes_of(&typed, 2)]))
                );
            } else {
                assert_eq!(recorded(this), None, "{after}");
                // What the cut drain took from the device is gone.
                assert_eq!(
                    input(note(&run, FAULT + 1)),
                    Input::of(&bytes_of(&typed, 3))
                );
            }
            passes(&run, &fault);
        }
    }

    /// Row "H0 is slow, and its in slice is lost or its drain may not begin | a period": no
    /// drain; no copy is of this period, and nothing is recorded; what was typed stays in the
    /// device. Made by running a period with every entry but the drain.
    #[test]
    fn a_period_whose_drain_is_not_made_records_nothing_and_the_keys_stay_in_the_device() {
        let mut machine = Machine::boot().unwrap();
        machine.clean_period().unwrap();
        machine.tick().unwrap();
        machine.type_in(b"kept");
        for entry in crate::schedule() {
            if entry != Entry::Drain {
                machine.run(entry, Limit::Whole);
            }
        }
        let held = |machine: &Machine, hart| {
            Round::decode(&machine.read(Name::Round(hart)).unwrap().try_into().unwrap())
        };
        assert!(Hart::ALL
            .iter()
            .all(|hart| held(&machine, *hart) == Round::new(1)));
        assert_eq!(machine.device().held(), b"kept");
        // The next period drains them and records.
        machine.clean_period().unwrap();
        assert!(Hart::ALL
            .iter()
            .all(|hart| held(&machine, *hart) == Round::new(2)));
        assert!(machine.device().held().is_empty());
    }

    /// The same row, as the fault run's kind `slow` makes it (`records/briefs/108-handback.md`,
    /// part 2): every slow H0 whose drain does not run whole has it not begun, with every
    /// other entry whole; no copy is of this period, nothing is recorded, and what was
    /// typed stays in the device, so the next period drains both periods' bytes.
    #[test]
    fn a_slow_h0_of_the_fault_run_has_its_drain_not_begun_and_the_keys_stay_in_the_device() {
        use crate::kinds::{FaultKind, List};
        use crate::one::Cut;
        let list = List::new(FaultKind::Slow).unwrap();
        let typed = typed_apart();
        let mut met = 0;
        for index in 0..list.count() {
            let fault = list.get(index).unwrap();
            let What::Slow { hart, cuts } = &fault.what else {
                unreachable!("a slow hart")
            };
            let drain_cut = cuts
                .iter()
                .any(|(entry, cut)| *entry == Entry::Drain && *cut != Cut::Whole);
            let rest_whole = cuts
                .iter()
                .all(|(entry, cut)| *entry == Entry::Drain || *cut == Cut::Whole);
            if *hart != Hart::H0 || fault.clean != Clean::One || !drain_cut || !rest_whole {
                continue;
            }
            met += 1;
            let run = run_typed(&fault, &typed).unwrap();
            let this = note(&run, FAULT);
            assert_eq!(this.drains, [Drains::NotBegun], "{cuts:?}");
            assert_eq!(input(this), None, "{cuts:?}");
            assert_eq!(recorded(this), None, "{cuts:?}");
            let both = [bytes_of(&typed, FAULT), bytes_of(&typed, FAULT + 1)].concat();
            assert_eq!(input(note(&run, FAULT + 1)), Input::of(&both), "{cuts:?}");
            passes(&run, &fault);
        }
        assert_eq!(met, 1);
    }

    /// Row "H0 stops inside the drain | after any copy": its first look is never made, so no
    /// hart has a permit and nothing is taken; no work after.
    #[test]
    fn h0_stopped_inside_the_drain_after_any_copy_leaves_no_work_after() {
        for after in 0..=3 {
            let fault = OneFault {
                clean: Clean::One,
                what: What::Stops {
                    hart: Hart::H0,
                    at: StopAt::Inside {
                        entry: Entry::Drain,
                        after,
                    },
                },
            };
            let run = run_typed(&fault, &typed_apart()).unwrap();
            for note in run.periods.iter().filter(|note| note.period.get() >= FAULT) {
                assert_eq!(recorded(note), None, "{after} {:?}", note.period);
            }
            assert_eq!(judge(&run, fault.judging()), Judged::Pass { back: None });
        }
    }

    /// Row "The third copy, made no copy of this period | after the drain, with the in slice
    /// begun again": the firmware is asked again and all three copies are written over; what
    /// the first drain took is gone, though the period may record. No kind of fault begins
    /// an entry again, so the row is made by hand: the drain run, its third copy made no
    /// copy, and the drain run again before the rest of the period.
    #[test]
    fn the_third_copy_made_no_copy_and_the_drain_begun_again_asks_again_and_writes_all_three() {
        let mut machine = Machine::boot().unwrap();
        machine.clean_period().unwrap();
        machine.tick().unwrap();
        machine.type_in(b"first");
        let first = machine.run(Entry::Drain, Limit::Whole);
        assert_eq!(first.writes.len(), 3);
        // A count of 255 is no copy.
        let third = Name::Input(CopyId::Third);
        let mut no_copy = machine.read(third).unwrap().to_vec();
        no_copy[0] = 0xFF;
        machine.put_by_hand(third, &no_copy).unwrap();
        machine.type_in(b"second");
        let again = machine.run(Entry::Drain, Limit::Whole);
        let crate::Did::Drain(drained) = again.did else {
            unreachable!("a drain")
        };
        assert_eq!(drained.made, Some(false));
        assert_eq!(drained.answered, Some(6));
        let wrote: Vec<Name> = again.writes.iter().map(|write| write.name).collect();
        assert_eq!(wrote, CopyId::ALL.map(Name::Input));
        for entry in crate::schedule() {
            if entry != Entry::Drain {
                machine.run(entry, Limit::Whole);
            }
        }
        let held = Round::decode(
            &machine
                .read(Name::Round(Hart::H0))
                .unwrap()
                .try_into()
                .unwrap(),
        );
        assert_eq!(held, Round::new(2));
        // Round 2's value took the second drain's bytes alone: the first's are gone.
        let slot = machine
            .read(Name::Bytes {
                row: sos_parts::tables::Row::all().next().unwrap(),
                instance: sos_types::Instance::Side(sos_types::Side::A),
                slot: held.slot(),
            })
            .unwrap();
        let want = value_of(&[Vec::new(), b"second".to_vec()]);
        assert_eq!(KernelPart::decode(&slot.try_into().unwrap()), Some(want));
        assert!(machine.device().held().is_empty());
    }

    /// Row "The step's entry for a copy's page, or for its stage's period's page | before its
    /// piece is entered": the piece is not entered, by the comparison before every entry. In
    /// the simulator a page table is bytes compared and copied, so the entry is one byte of
    /// the step's page table, changed before the work phase: the step is not entered, its
    /// side's result is missing and nothing is recorded; repair puts the table back. The
    /// row's second case, changed while the step runs, needs the address spaces of the
    /// machine: the simulator's step reads no page through a table, and the kind
    /// `wrong-step` puts a change in while it runs, doing wrong as `protocol.md` names.
    #[test]
    fn the_step_s_page_table_changed_before_its_piece_is_not_entered_and_nothing_is_recorded() {
        use sos_parts::fixed::{Fixed, Kind, Owner};
        let typed = typed_apart();
        for doing in Doing::all() {
            let table = Fixed::of(Owner::Doing(doing), Kind::PageTable).unwrap();
            for at in [0, 7] {
                let fault = stored(
                    Name::Fixed(table),
                    at,
                    0x01,
                    Place::Between(Between::edge(Phase::Work)),
                );
                let run = run_typed(&fault, &typed).unwrap();
                let this = note(&run, FAULT);
                assert!(
                    this.not_entered.contains(&crate::Piece::Step(doing)),
                    "{doing:?} {at}"
                );
                assert_eq!(recorded(this), None, "{doing:?} {at}");
                passes(&run, &fault);
            }
        }
    }

    /// Row "A stage's period | after its fill, before the step has read it": the step finds no
    /// copy of that period and writes nothing; that side's result is missing.
    #[test]
    fn a_stage_s_period_changed_after_its_fill_leaves_that_side_s_result_missing() {
        let typed = typed_apart();
        for doing in Doing::all() {
            for turn in [
                0x80,
                u8::try_from(FAULT ^ (FAULT - 1)).unwrap(),
                u8::try_from(FAULT ^ (FAULT + 1)).unwrap(),
            ] {
                let fault = stored(
                    Name::StagePeriod(doing),
                    0,
                    turn,
                    Place::Within(Within::StageBeforeStep(doing)),
                );
                let run = run_typed(&fault, &typed).unwrap();
                assert_eq!(recorded(note(&run, FAULT)), None, "{doing:?} {turn}");
                passes(&run, &fault);
            }
        }
    }

    // The end (`edge.md`, "The end"; `records/briefs/114`, "What to build", 1): the rows of
    // the table that speak of it, and the cases the table does not have. The fault's period
    // is period 2, and the eight periods after it are 3 to 10. Where the end is typed after
    // the fault and the run ends after those eight, every rule is judged; where the end is
    // asked inside them, rule 3 cannot be held, since the run ends before it could come back,
    // and these tests hold that rule 3 alone fails, at the run's last period.

    /// The period at whose send the run ended, if it ended by the end: its last period, cut
    /// right after its send.
    fn ended_at(run: &Run) -> Option<u64> {
        let last = run.periods.last()?;
        (last.ran.last() == Some(&Entry::Send)).then_some(last.period.get())
    }

    /// The end key typed in `period`, after the bytes `typed_apart` types in every period.
    fn apart_with_end(period: u64) -> Typed {
        typed_apart().with_end(Tick::new(period))
    }

    /// A fault that changes nothing, landing at the first look's edge of period 2.
    fn nothing() -> OneFault {
        OneFault {
            clean: Clean::One,
            what: What::Stored {
                change: Change::Byte(ByteChange::none(Name::Round(Hart::H1), 0)),
                at: Place::Between(Between::edge(Phase::FirstLook)),
            },
        }
    }

    /// How many rows each send of the periods from `from` on handed out.
    fn rows_from(run: &Run, from: u64) -> Vec<usize> {
        run.periods
            .iter()
            .filter(|note| note.period.get() >= from)
            .flat_map(|note| note.sends.iter().map(|send| send.sent.len()))
            .collect()
    }

    /// With no fault, the end typed in period 10 is recorded in round 10, and period 11's
    /// send asks it: the run ends there, every rule judged.
    #[test]
    fn with_no_fault_the_end_typed_ends_the_run_at_the_next_send_and_every_rule_holds() {
        let run = run_typed(&nothing(), &apart_with_end(10)).unwrap();
        assert!(state(&run, 10).unwrap().end());
        assert!(!state(&run, 9).unwrap().end());
        assert_eq!(ended_at(&run), Some(11));
        assert_eq!(rows_from(&run, 11), [WHOLE]);
        passes(&run, &nothing());
    }

    /// How many rows a send hands out whole with the menu shown, in the periods these tests
    /// count, 2, 3 and 11, whose groups hold none of the menu's rows: the status's four, the
    /// value's two, the menu's four and the scan's group of three (`records/briefs/141`;
    /// `records/briefs/150`, decided 6).
    const WHOLE: usize = 4 + 2 + 4 + 3;

    /// Row "Any hart stops | after its votes are written": the other three may record that
    /// round; every look after finds the round numbers differ, so H0 never has a permit
    /// again, and the end key no longer ends the run. The end typed in the fault's period is
    /// recorded in round 2 by the other three; no send asks it, and the run has every period
    /// it was given.
    #[test]
    fn any_hart_stopped_after_its_votes_leaves_the_end_recorded_and_never_asked() {
        for hart in [Hart::H1, Hart::H2, Hart::H3] {
            let fault = OneFault {
                clean: Clean::One,
                what: What::Stops {
                    hart,
                    at: StopAt::Edge(Phase::Record),
                },
            };
            let run = run_typed(&fault, &apart_with_end(FAULT)).unwrap();
            assert_eq!(recorded(note(&run, FAULT)), Some(Round::new(2)), "{hart:?}");
            assert!(state(&run, 2).unwrap().end(), "{hart:?}");
            assert_eq!(ended_at(&run), None, "{hart:?}");
            assert_eq!(run.periods.last().unwrap().period, run.last, "{hart:?}");
            assert!(
                rows_from(&run, FAULT + 1).iter().all(|rows| *rows == 4),
                "{hart:?}"
            );
            assert_eq!(judge(&run, fault.judging()), Judged::Pass { back: None });
        }
    }

    /// Row "H0 stops | any time": no drain and no send after. The end typed in period 1 is
    /// recorded in round 1; H0, stopped at the fault's period's start, never sends again, and
    /// the run has every period it was given.
    #[test]
    fn h0_stopped_sends_nothing_after_and_the_end_recorded_before_never_ends_the_run() {
        let fault = OneFault {
            clean: Clean::One,
            what: What::Stops {
                hart: Hart::H0,
                at: StopAt::Edge(Phase::FirstLook),
            },
        };
        let run = run_typed(&fault, &apart_with_end(1)).unwrap();
        assert!(state(&run, 1).unwrap().end());
        assert_eq!(ended_at(&run), None);
        assert_eq!(run.periods.last().unwrap().period, run.last);
        assert!(rows_from(&run, FAULT).is_empty());
        assert_eq!(judge(&run, fault.judging()), Judged::Pass { back: None });
    }

    /// The end on one side's bytes alone: side A's or side B's stage, after its step and
    /// before its copy, has its end word turned from 0 to 1, a value the rule allows. The two
    /// sides differ, nothing is recorded that period, no end is ever asked, and the run has
    /// every period it was given.
    #[test]
    fn the_end_set_on_one_side_s_result_alone_is_never_recorded_or_asked() {
        for doing in Doing::all() {
            let fault = stored(
                Name::Stage(doing),
                END_WORD,
                0x01,
                Place::Within(Within::StageBeforeCopy(doing)),
            );
            let run = run_typed(&fault, &typed_apart()).unwrap();
            assert_eq!(recorded(note(&run, FAULT)), None, "{doing:?}");
            assert_eq!(ended_at(&run), None, "{doing:?}");
            assert_eq!(run.periods.last().unwrap().period, run.last);
            passes(&run, &fault);
        }
    }

    /// The end typed in a period that records nothing: side A's stage's period changed after
    /// its fill, so period 2 records nothing, and the end key it drained is gone. No value
    /// ever has the end, and the run has every period it was given.
    #[test]
    fn the_end_typed_in_a_period_that_records_nothing_is_gone_and_ends_nothing() {
        let doing = Doing::all().next().unwrap();
        let fault = stored(
            Name::StagePeriod(doing),
            0,
            0x80,
            Place::Within(Within::StageBeforeStep(doing)),
        );
        let run = run_typed(&fault, &apart_with_end(FAULT)).unwrap();
        assert_eq!(recorded(note(&run, FAULT)), None);
        assert_eq!(ended_at(&run), None);
        assert_eq!(run.periods.last().unwrap().period, run.last);
        let states = States::of_run(&run.periods);
        for round in 0..=run.last.get() {
            if let Some(bytes) = states.last().unwrap().of(Round::new(round)) {
                assert!(!KernelPart::decode(&bytes).unwrap().end(), "{round}");
            }
        }
        passes(&run, &fault);
    }

    /// The end typed twice: twice in period 10, or once in period 10 and again in 11. Either
    /// way period 11's send asks the end and the run ends there; the second key, drained in
    /// period 11, is taken by no recorded round.
    #[test]
    fn the_end_typed_twice_ends_the_run_once_at_the_first_send_that_asks_it() {
        for typed in [
            apart_with_end(10).with_end(Tick::new(10)),
            apart_with_end(10).with_end(Tick::new(11)),
        ] {
            let run = run_typed(&nothing(), &typed).unwrap();
            assert_eq!(ended_at(&run), Some(11));
            assert_eq!(rows_from(&run, 11), [WHOLE]);
            passes(&run, &nothing());
        }
    }

    /// A byte of side `side`'s slot for the round H0 holds, its end word's first byte,
    /// turned after both doings and before the send.
    fn end_byte_before_the_send(side: sos_types::Side) -> OneFault {
        let doings: Vec<Entry> = Doing::all().map(Entry::Doing).collect();
        stored(
            Name::Bytes {
                row: sos_parts::tables::Row::all().next().unwrap(),
                instance: sos_types::Instance::Side(side),
                slot: Round::new(FAULT - 1).slot(),
            },
            END_WORD,
            0x01,
            Place::Between(Between::new(Phase::Work, &doings).unwrap()),
        )
    }

    /// A byte of a side's slot changed after the first look so that the end reads set where
    /// no end key was typed: the send finds the sides differ, sends the status's rows alone,
    /// and asks nothing; repair puts the slot back, and the run has every period it was
    /// given.
    #[test]
    fn a_side_s_slot_changed_to_read_the_end_where_none_was_typed_asks_nothing() {
        for side in sos_types::Side::ALL {
            let fault = end_byte_before_the_send(side);
            let run = run_typed(&fault, &typed_apart()).unwrap();
            assert_eq!(rows_from(&run, FAULT)[0], 4, "{side:?}");
            assert_eq!(ended_at(&run), None, "{side:?}");
            assert_eq!(run.periods.last().unwrap().period, run.last);
            passes(&run, &fault);
        }
    }

    /// A byte of a side's slot changed after the first look so that the end reads unset where
    /// the end key was typed: the end typed in period 1 is in round 1's value, and period 2's
    /// send, which would ask it, finds the sides differ and asks nothing. Period 2 records
    /// round 2, made from the slots before the change, with the end; period 3's send asks it,
    /// and the run ends there. It ends inside the eight periods after the fault's, so rule
    /// 3 alone fails, at period 3: every other rule, the end's among them, holds.
    #[test]
    fn a_side_s_slot_changed_to_read_no_end_where_it_was_typed_asks_nothing_until_put_back() {
        for side in sos_types::Side::ALL {
            let fault = end_byte_before_the_send(side);
            let run = run_typed(&fault, &apart_with_end(1)).unwrap();
            assert!(state(&run, 1).unwrap().end());
            assert_eq!(rows_from(&run, FAULT), [4, WHOLE], "{side:?}");
            assert_eq!(ended_at(&run), Some(FAULT + 1), "{side:?}");
            assert_eq!(
                judge(&run, fault.judging()),
                Judged::Fail {
                    rule: crate::judge::Rule::ComesBack,
                    period: Tick::new(FAULT + 1)
                },
                "{side:?}"
            );
        }
    }

    /// Row "H0's send ends early, or its out slice is lost | where the end would be asked":
    /// nothing is asked that period. The end typed in period 1 is in round 1's value, and
    /// period 2's send would ask it. Cut after none to all thirteen of its rows, the last
    /// leaving no room for the leaving, it hands out those rows and no leaving and asks
    /// nothing; not begun, as a slow H0's out slice lost, it hands out nothing. Period 3's send
    /// hands out all thirteen rows and the leaving, and the run ends there. It ends inside the eight
    /// periods after the fault's, so rule 3 alone fails, at period 3.
    #[test]
    fn a_send_cut_or_lost_where_the_end_would_be_asked_asks_nothing_and_the_next_send_asks_it() {
        use crate::one::Cut;
        let ends_early = (0..=WHOLE).map(|after| {
            (
                OneFault {
                    clean: Clean::One,
                    what: What::EndsEarly {
                        entry: Entry::Send,
                        after,
                    },
                },
                vec![after],
            )
        });
        let lost = OneFault {
            clean: Clean::One,
            what: What::Slow {
                hart: Hart::H0,
                cuts: vec![(Entry::Send, Cut::NotBegun)],
            },
        };
        for (fault, rows) in ends_early.chain([(lost, Vec::new())]) {
            let run = run_typed(&fault, &apart_with_end(1)).unwrap();
            assert!(state(&run, 1).unwrap().end(), "{fault:?}");
            let this = note(&run, FAULT);
            let sent: Vec<usize> = this.sends.iter().map(|send| send.sent.len()).collect();
            assert_eq!(sent, rows, "{fault:?}");
            assert!(
                this.sends.iter().all(|send| send.leaving.is_empty()),
                "{fault:?}"
            );
            assert_eq!(ended_at(&run), Some(FAULT + 1), "{fault:?}");
            let next = note(&run, FAULT + 1);
            assert_eq!(rows_from(&run, FAULT + 1), [WHOLE], "{fault:?}");
            assert_eq!(next.sends[0].leaving, [WHOLE], "{fault:?}");
            assert_eq!(
                judge(&run, fault.judging()),
                Judged::Fail {
                    rule: crate::judge::Rule::ComesBack,
                    period: Tick::new(FAULT + 1)
                },
                "{fault:?}"
            );
        }
    }

    /// Where the end word of the kernel's part begins: after the counter, its complement,
    /// the count typed and the last thirty-two bytes.
    const END_WORD: usize = 8 + 8 + 8 + 32;

    /// Row "A stage's period, turned to the next period | after the step has read it": the
    /// copy copies nothing and nothing is recorded. In the next period the simulator begins
    /// that doing at its fill, which finds its stage of the period and enters nothing, and
    /// begins no copy without it: the copy of the result made in the period before is begun
    /// only by a call taken for that doing's slice, which only the machine makes, and is
    /// tried in `period` (`taking`, "one case is left"). Here that side's result is missing
    /// in the next period too, whatever was typed, and the period after records with its
    /// own input. Nothing false is recorded either way.
    #[test]
    fn a_stage_s_period_turned_to_the_next_after_its_step_costs_this_period_and_the_next() {
        let turn = u8::try_from(FAULT ^ (FAULT + 1)).unwrap();
        for doing in Doing::all() {
            let fault = stored(
                Name::StagePeriod(doing),
                0,
                turn,
                Place::Within(Within::StageBeforeCopy(doing)),
            );
            for typed in [typed_alike(), typed_apart()] {
                let run = run_typed(&fault, &typed).unwrap();
                assert_eq!(recorded(note(&run, FAULT)), None, "{doing:?}");
                assert_eq!(recorded(note(&run, FAULT + 1)), None, "{doing:?}");
                assert_eq!(recorded(note(&run, FAULT + 2)), Some(Round::new(2)));
                assert_eq!(
                    state(&run, 2),
                    Some(value_of(&[bytes_of(&typed, 1), bytes_of(&typed, 4)]))
                );
                passes(&run, &fault);
            }
        }
    }
}
