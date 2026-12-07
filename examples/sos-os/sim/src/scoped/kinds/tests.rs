//! The counts of the lists of a system with a program, worked out by hand
//! (`records/briefs/132`, item 4), and that every index gives its own fault.

use super::*;
use std::collections::HashSet;

/// Clean counts, places between entries of a period with a program, other values of a byte.
const CLEANS: u64 = 3;
/// The clean counts after which the counter, chosen in period 1, is shown in the fault's
/// period: one and two (`records/briefs/138`).
const SHOWN: u64 = 2;
const BETWEEN: u64 = 2048 + 8 + 3 * 255 + 8;

/// The rows H0's send hands out in the fault's period after each clean count, by hand
/// (`records/briefs/141`, decided 5): in period 1 the menu shown, the status's four, the
/// value's two, the menu's four, its title's, a blank one and its choices'
/// (`records/briefs/150`, decided 6), and two of the scan's group, the lower rows 3 to 5,
/// whose first is the menu's last; in period 2 the counter shown, its round 0 from boot
/// with no row changed, the four, the two and the group; in period 3 its round 1, whose
/// first row changed, the four, the two, that row and the group.
const SENT: [u64; 3] = [4 + 2 + 4 + 2, 4 + 2 + 3, 4 + 2 + 1 + 3];
const OTHER: u64 = 255;

/// A program's value, by hand: its state, sixteen bytes, the longest a program of the
/// simulator's says, and its rows, eighteen of eighty (`records/briefs/141`, decided 2).
const VALUE: u64 = 16 + 18 * 80;

/// The rows that changed, by hand: one word (`records/briefs/141`, decided 3).
const CHANGED: u64 = 8;

/// Every byte of a program's stored things, by hand from `programs.md`, "Everything stored
/// for a program": its value's two slots' bytes and rows that changed; four round numbers;
/// four observers' first and second answers to four harts; three members' answers to four
/// harts; four harts' votes to four harts; three members' references of ten fixed things,
/// and the ten; the stage's period, its head of a count and sixteen bytes, and its body.
fn program_bytes_by_hand() -> u64 {
    let answer = 1 + 9 + 8;
    let fixed = 8;
    let bytes =
        2 * VALUE + 2 * CHANGED + 4 * 8 + 2 * 4 * 4 * answer + 3 * 4 * answer + 4 * 4 * answer;
    bytes + 3 * 10 * fixed + 10 * fixed + 8 + (8 + 16) + VALUE
}

/// How many labels the page names for the program's two slots, in the fault's period after
/// `clean` clean periods, by hand from a clean run whose first period chose the counter: it
/// is shown from period 2, so it records from there, and holds round `h`, one below `c` or
/// 0. Before the copy every hart holds round `h`, slot `h mod 2` labelled `h` made in period
/// `c`, or round 0 made in period 0, and the other slot labelled `h - 1` made in `h`, round
/// 0 made in period 0, or `Empty` where `h` is 0; after the copy, made only where the counter
/// is shown in the fault's period, `c` above 0, the other slot is labelled `h + 1` made in
/// `c + 1`; each hart whose record has run there holds `h + 1`. Each slot is set to
/// `Empty` and to each round from one below the harts' round to one above, with period 0, the
/// period before the fault's or the fault's, less the label it holds.
fn labels_by_hand(clean: u64, copied: bool, records: usize) -> u64 {
    let c = clean;
    let shown = c > 0;
    let h = c.saturating_sub(1);
    let (copied, records) = if shown { (copied, records) } else { (false, 0) };
    let bases: Vec<u64> = match records {
        0 | 1 => vec![h],
        2 => vec![h, h + 1],
        _ => vec![h + 1],
    };
    let mut rounds: Vec<u64> = bases
        .iter()
        .flat_map(|base| [base.checked_sub(1), Some(*base), Some(base + 1)])
        .flatten()
        .collect();
    rounds.sort_unstable();
    rounds.dedup();
    let mut periods = vec![0, c, c + 1];
    periods.dedup();
    let named = |round: u64, made: u64| rounds.contains(&round) && periods.contains(&made);
    let each = 1 + u64::try_from(rounds.len() * periods.len()).unwrap();
    let mut all = 0;
    // The period a round was made in: round 0 at boot, period 0; round `r` in period `r + 1`.
    let made = |round: u64| if round == 0 { 0 } else { round + 1 };
    // The slot of round `h`, and the other.
    all += each - u64::from(named(h, made(h)));
    let other_holds = if copied {
        named(h + 1, c + 1)
    } else if h == 0 {
        true
    } else {
        named(h - 1, made(h - 1))
    };
    all += each - u64::from(other_holds);
    all
}

/// The label changes of the stored kind, by hand: at every place between entries, for each
/// clean count.
fn stored_labels_by_hand() -> u64 {
    let mut all = 0;
    for clean in 0..CLEANS {
        for place in ScopedBetween::all() {
            let doing = Scoped::Program(ProgramEntry::Doing);
            let copied = place.phase() > Phase::Work || place.has_run(doing);
            let records = if place.phase() > Phase::Record {
                4
            } else {
                Hart::ALL
                    .into_iter()
                    .filter(|hart| place.has_run(Scoped::Program(ProgramEntry::Record(*hart))))
                    .count()
            };
            all += labels_by_hand(clean, copied, records);
        }
    }
    all
}

/// The count of each kind of the program's, by hand.
fn by_hand(kind: ScopedKind) -> u64 {
    let code = 2 * 8 * OTHER;
    let answers = 4_u64.pow(4);
    match kind {
        ScopedKind::Kernel(kind) => List::new(kind).unwrap().count(),
        // Every byte of every stored thing but a label, at every place between entries.
        ScopedKind::ProgramStored => CLEANS * BETWEEN * program_bytes_by_hand() * OTHER,
        // Each label of the value's two slots, as the page says of a label, at every place
        // between entries.
        ScopedKind::ProgramLabel => stored_labels_by_hand(),
        // The stage's period, head and body, at the two places inside the doing, where the
        // counter is shown in the fault's period.
        ScopedKind::ProgramStage => SHOWN * 2 * (8 + 24 + VALUE) * OTHER,
        // A byte of the step's code or of its page table, between the fill and the step's
        // entry, where the counter is shown in the fault's period.
        ScopedKind::ProgramStepCode => SHOWN * 2 * 8 * OTHER,
        // In the doing's step, leaving each of four things, where the counter is shown in
        // the fault's period.
        ScopedKind::ProgramWrongStep => SHOWN * code * 4,
        // Each of four observers, in its first look or its second, each answer to each hart,
        // each set of the ring's other three looks run before its own.
        ScopedKind::ProgramWrongObserver => CLEANS * 4 * code * 2 * answers * 8,
        // Each of three members, each answer to each hart, each set of the other two
        // members' entries run before its own.
        ScopedKind::ProgramWrongAbout => CLEANS * 3 * code * answers * 4,
        // The program's entries' writes in a clean period: the OS members' four answers
        // each, the ring's four first and four second answers each, the doing's seven (the
        // fill's body, head and period, the step's body, the copy's bytes, rows that changed
        // and label), four votes from each hart, one round number from each record, and no
        // repair write. In period 1 the counter is not shown: the doing writes nothing and
        // no record does.
        ScopedKind::ProgramEndsEarly => {
            (3 * 4 + 4 * 4 + 4 * 4 + 4 * 4) + SHOWN * (3 * 4 + 4 * 4 + 7 + 4 * 4 + 4 * 4 + 4)
        }
        // Each entry of the hart's, of both scopes, after each count of its writes or whole;
        // a repair of either scope after none or whole; H0's drain not begun or whole. Every
        // combination but all whole. The kernel's factors are the kernel's list's. In period
        // 1, the counter not shown, the doing and the records write nothing: each whole alone.
        // H0's send ends after each count of its rows or runs whole, and its rows are
        // `SENT`'s, the lower screen's among them (`records/briefs/141`).
        ScopedKind::Slow => {
            let [menu, boot, stepped] = SENT.map(|rows| rows + 1);
            let h0 = |send| (2 * 5 * 6 * send * 5 * 5 * 2 * 2) * (5 * 5 * 5 * 2 * 2) - 1;
            let h1 = (5 * 7 * 5 * 2 * 2) * (5 * 5 * 5 * 5 * 2 * 2) - 1;
            // The doing's seven writes: after each of none to six, or whole.
            let h2 = (5 * 6 * 7 * 5 * 2 * 2) * (5 * 5 * 8 * 5 * 5 * 2 * 2) - 1;
            let h0_hidden = (2 * 5 * 6 * menu * 5 * 5 * 2 * 2) * (5 * 5 * 5 * 2) - 1;
            let h1_hidden = (5 * 7 * 5 * 2 * 2) * (5 * 5 * 5 * 5 * 2) - 1;
            let h2_hidden = (5 * 6 * 7 * 5 * 2 * 2) * (5 * 5 * 5 * 5 * 2) - 1;
            h0(boot)
                + h0(stepped)
                + SHOWN * (h1 + h2 + h1)
                + (h0_hidden + h1_hidden + h2_hidden + h1_hidden)
        }
        // Six edges for each hart, and inside each of its entries after each count: the
        // kernel's 71 writes and the send's rows, `SENT`'s, the drain's copies among the 71,
        // and the program's 71, the copy's rows that changed among them; in period 1, the
        // counter not shown, 60.
        ScopedKind::Stops => CLEANS * (4 * 6 + 71) + SENT.iter().sum::<u64>() + 60 + SHOWN * 71,
    }
}

#[test]
fn the_count_of_every_kind_is_the_one_worked_out_by_hand() {
    for kind in ScopedKind::ALL {
        let list = ScopedList::new(kind).unwrap();
        assert_eq!(list.count(), by_hand(kind), "{kind:?}");
    }
}

#[test]
fn the_label_stage_and_step_code_kinds_are_these_counts_and_no_stored_fault_is_in_two_kinds() {
    let count = |kind| ScopedList::new(kind).unwrap().count();
    let whole: Vec<ScopedKind> = ScopedKind::ALL
        .into_iter()
        .filter(|kind| kind.always_whole())
        .collect();
    assert_eq!(
        whole,
        [
            ScopedKind::ProgramLabel,
            ScopedKind::ProgramStage,
            ScopedKind::ProgramStepCode
        ]
    );
    // With the menu the counter is chosen in period 1 and shown from period 2: the labels a
    // fault in period 1 finds are fewer, and the stage and the step's code are not changed
    // inside a doing that neither fills nor steps (`records/briefs/138`). Before it they were
    // 128,412, 73,440 and 12,240. With a value of its state and eighteen rows, and the rows
    // that changed in each slot (`records/briefs/141`), the stage's body is 1,456 bytes
    // where it was 16: the stage's kind was 48,960 before that brief.
    assert_eq!(count(ScopedKind::ProgramLabel), 109_176);
    assert_eq!(count(ScopedKind::ProgramStage), 1_517_760);
    assert_eq!(count(ScopedKind::ProgramStepCode), 8_160);
    // `program-stored` holds every byte but a label: 3,272,247,720 before brief 141, and now
    // the two slots' and the body's rows and the slots' rows that changed besides.
    assert_eq!(count(ScopedKind::ProgramStored), 12_656_153_880);
    assert_eq!(
        12_656_153_880 - 3_272_247_720,
        CLEANS * BETWEEN * OTHER * (3 * (VALUE - 16) + 2 * CHANGED)
    );
    // What each kind holds, by what it changes and where: `program-stored` a byte between
    // entries; `program-label` a label between entries; `program-stage` a byte of the
    // stage inside the doing; `program-step-code` a byte of the step's code or page table
    // inside the doing. No two kinds hold a fault of one sort.
    let sort = |fault: ScopedFault| match fault {
        ScopedFault::Program {
            what: ProgramWhat::Stored { change, at },
            ..
        } => match (change, at) {
            (ProgramChange::Byte(_), ScopedPlace::Between(_)) => "byte between",
            (ProgramChange::Label(_), ScopedPlace::Between(_)) => "label between",
            (ProgramChange::Byte(byte), ScopedPlace::Within(_)) if byte.fixed().is_some() => {
                "code within"
            }
            (ProgramChange::Byte(_), ScopedPlace::Within(_)) => "stage within",
            (ProgramChange::Label(_), ScopedPlace::Within(_)) => "label within",
        },
        _ => "not stored",
    };
    for (kind, want) in [
        (ScopedKind::ProgramStored, "byte between"),
        (ScopedKind::ProgramLabel, "label between"),
        (ScopedKind::ProgramStage, "stage within"),
        (ScopedKind::ProgramStepCode, "code within"),
    ] {
        let list = ScopedList::new(kind).unwrap();
        let count = list.count();
        let mut step = 1_u64;
        while step < count {
            for index in [step - 1, count - step] {
                assert_eq!(sort(list.get(index).unwrap()), want, "{kind:?} {index}");
            }
            step *= 2;
        }
    }
    // Every fault of the step's code is of the step's code or page table, and lands just
    // before the step's entry.
    let list = ScopedList::new(ScopedKind::ProgramStepCode).unwrap();
    for index in 0..list.count() {
        let ScopedFault::Program {
            what:
                ProgramWhat::Stored {
                    change: ProgramChange::Byte(byte),
                    at: ScopedPlace::Within(within),
                },
            ..
        } = list.get(index).unwrap()
        else {
            unreachable!("a stored byte inside the doing")
        };
        assert_eq!(within, ScopedWithin::StageBeforeStep);
        assert_eq!(
            byte.fixed().map(|fixed| fixed.piece()),
            Some(sos_parts::program::Piece::Step)
        );
    }
}

#[test]
fn every_kind_has_a_name_of_its_own_and_is_found_by_it() {
    let names: HashSet<&str> = ScopedKind::ALL.iter().map(|kind| kind.name()).collect();
    assert_eq!(names.len(), ScopedKind::ALL.len());
    for kind in ScopedKind::ALL {
        assert_eq!(ScopedKind::named(kind.name()), Some(kind));
    }
}

#[test]
fn every_index_below_the_count_gives_a_fault_and_none_past_it() {
    for kind in ScopedKind::ALL {
        let list = ScopedList::new(kind).unwrap();
        let count = list.count();
        assert!(list.get(0).is_some(), "{kind:?}");
        assert!(list.get(count - 1).is_some(), "{kind:?}");
        assert_eq!(list.get(count), None, "{kind:?}");
    }
}

#[test]
fn no_fault_of_a_small_kind_is_in_its_list_twice() {
    for kind in [
        ScopedKind::ProgramEndsEarly,
        ScopedKind::Stops,
        ScopedKind::ProgramLabel,
        ScopedKind::ProgramStage,
        ScopedKind::ProgramStepCode,
    ] {
        let list = ScopedList::new(kind).unwrap();
        let mut seen = HashSet::new();
        for index in 0..list.count() {
            assert!(
                seen.insert(format!("{:?}", list.get(index).unwrap())),
                "{kind:?}"
            );
        }
    }
}

/// Every index of a list that differs from another in one place of its product moves the
/// fault: no fault is read twice at the steps of a doubling walk over the list.
#[test]
fn no_fault_of_a_large_kind_is_in_its_list_twice_at_any_step_of_any_choice() {
    for kind in [
        ScopedKind::ProgramStored,
        ScopedKind::ProgramWrongStep,
        ScopedKind::ProgramWrongObserver,
        ScopedKind::ProgramWrongAbout,
        ScopedKind::Slow,
    ] {
        let list = ScopedList::new(kind).unwrap();
        let count = list.count();
        let mut seen = HashSet::new();
        let mut step = 1_u64;
        while step < count {
            for index in [step - 1, step, count - step] {
                seen.insert((index, format!("{:?}", list.get(index).unwrap())));
            }
            step *= 2;
        }
        let faults: HashSet<&String> = seen.iter().map(|(_, fault)| fault).collect();
        let indexes: HashSet<u64> = seen.iter().map(|(index, _)| *index).collect();
        assert_eq!(faults.len(), indexes.len(), "{kind:?}");
    }
}

#[test]
fn the_labels_at_a_place_are_those_of_the_place_that_stands_for_its_state() {
    // A sample of every phase's places, for each clean count: the labels worked out where the
    // fault lands are those of the place that stands for its state.
    for clean in Clean::ALL {
        for (index, place) in ScopedBetween::all().into_iter().enumerate() {
            if index % 97 != 0 && place.phase() == Phase::FirstLook {
                continue;
            }
            if index % 7 != 0 {
                continue;
            }
            let here = state_at(clean, ScopedPlace::Between(place)).unwrap();
            let there = standing_for(label_state(place)).unwrap();
            let stands = state_at(clean, ScopedPlace::Between(there)).unwrap();
            assert_eq!(
                labels_at(&here, clean).unwrap(),
                labels_at(&stands, clean).unwrap(),
                "{clean:?} {place:?}"
            );
        }
    }
}

#[test]
fn a_wrong_piece_s_index_reads_each_of_its_choices() {
    let list = ScopedList::new(ScopedKind::ProgramWrongObserver).unwrap();
    let code = 2 * 8 * OTHER;
    // The last index: the last clean count, the last seat, the last byte's last value, the
    // second look, nothing to every hart, every other look before.
    let last = list.get(list.count() - 1).unwrap();
    let ScopedFault::Program { clean, what } = last else {
        unreachable!("a program's fault")
    };
    assert_eq!(clean, Clean::Two);
    let ProgramWhat::WrongObserver {
        seat,
        code: changed,
        look,
        answers,
        before,
    } = what
    else {
        unreachable!("an observer")
    };
    assert_eq!(seat, Seat::Member(Third::Two));
    assert_eq!(
        changed,
        ScopedCode::new(Kind::PageTable, 7, NonZeroU8::new(255).unwrap())
    );
    assert_eq!(look, Look::Second);
    assert_eq!(answers, [Lie::Nothing; 4]);
    assert_eq!(before, Before::all().last().unwrap());
    // One step of the seat moves the seat alone.
    let per_seat = code * 2 * 256 * 8;
    let first = list.get(0).unwrap();
    let next = list.get(per_seat).unwrap();
    let seat_of = |fault: ScopedFault| match fault {
        ScopedFault::Program {
            what: ProgramWhat::WrongObserver { seat, .. },
            ..
        } => seat,
        _ => unreachable!("an observer"),
    };
    assert_eq!(seat_of(first), Seat::Coordinator);
    assert_eq!(seat_of(next), Seat::Member(Third::Zero));
}
