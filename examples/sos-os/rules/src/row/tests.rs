//! The status's rows, held to every status the types can hold.

extern crate alloc;

use super::*;
use crate::program::read::Whose;
use crate::status::{permitted_for, status_of, Lower, Stopped};
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};
use sos_types::program;
use sos_types::{FixedId, PartId, StepId, FIXED_IDS, PART_IDS, STEP_IDS};

const MAX: Round = Round::new(u64::MAX);

/// The rows of a status, at the width the status needs.
type Rows = [[u8; STATUS_COLUMNS]; STATUS_ROWS];

/// How many findings [`findings`] gives: rounds differ, a label and a part for two parts
/// and five instances, a fixed thing and its reference for two ids, and five for two steps.
const FINDINGS: usize = 1 + 2 * 5 * 2 + 2 * 2 + 2 * (2 + 3);

/// Every finding, each id at both ends of its range and with every instance and side, each
/// once.
fn findings() -> [Finding; FINDINGS] {
    let parts = [PartId::new(0).unwrap(), PartId::new(PART_IDS - 1).unwrap()];
    let steps = [StepId::new(0).unwrap(), StepId::new(STEP_IDS - 1).unwrap()];
    let fixed = [
        FixedId::new(0).unwrap(),
        FixedId::new(FIXED_IDS - 1).unwrap(),
    ];
    let mut all = [Finding::RoundsDiffer; FINDINGS];
    let mut n = 1;
    let mut put = |finding| {
        all[n] = finding;
        n += 1;
    };
    for part in parts {
        for instance in Instance::ALL {
            put(Finding::WrongLabel(part, instance));
            put(Finding::PartDiffers(part, instance));
        }
    }
    for id in fixed {
        put(Finding::FixedDiffers(id));
        put(Finding::ReferenceDiffers(id));
    }
    for step in steps {
        for side in Side::ALL {
            put(Finding::ResultMissing(step, side));
        }
        put(Finding::ResultsDiffer(step));
        put(Finding::NotAValue(step));
        put(Finding::NotAllowed(step));
    }
    assert_eq!(n, FINDINGS);
    all
}

/// Every reason four answers can give, with the largest rounds.
fn answer_reasons() -> Vec<AnswerReason> {
    let mut all = Vec::new();
    for seat in Seat::ALL {
        all.push(AnswerReason::NotThere(seat));
        all.push(AnswerReason::OtherPeriod(seat));
        for finding in findings() {
            all.push(AnswerReason::Found(seat, finding));
        }
        if seat != Seat::Coordinator {
            all.push(AnswerReason::OtherRound {
                seat,
                round: MAX,
                coordinator: Round::new(u64::MAX - 1),
            });
        }
    }
    all
}

/// The longest name a program may have.
const LONGEST: &[u8] = b"counter";

/// Every reason a program shown has no permit at H0's send.
fn stoppeds() -> Vec<Stopped> {
    let mut all = vec![
        Stopped::Kernel,
        Stopped::NotHeld,
        Stopped::Label,
        Stopped::NoProgram,
    ];
    all.extend(Seat::ALL.map(|seat| Stopped::Answer(Whose::Ring(seat))));
    all.extend(Third::ALL.map(|member| Stopped::Answer(Whose::Member(member))));
    all
}

/// Every reading of who has the lower screen, a program's at the longest name and round.
fn lowers() -> Vec<Lower> {
    let mut all = vec![
        Lower::Menu,
        Lower::Program {
            name: LONGEST,
            held: Some(program::Round::new(u64::MAX)),
            stopped: None,
        },
    ];
    for stopped in stoppeds() {
        all.push(Lower::Program {
            name: LONGEST,
            held: Some(program::Round::new(u64::MAX)),
            stopped: Some(stopped),
        });
        all.push(Lower::Program {
            name: LONGEST,
            held: None,
            stopped: Some(stopped),
        });
    }
    all
}

/// Every gate.
fn gates() -> Vec<Gate> {
    let mut all: Vec<Gate> = [
        Sides::Agree,
        Sides::NotLabelled,
        Sides::Differ,
        Sides::NotAValue,
    ]
    .into_iter()
    .map(|sides| permitted_for(MAX, sides))
    .collect();
    all.extend(
        lowers()
            .into_iter()
            .map(|lower| permitted_for(MAX, Sides::Agree).with_lower(lower)),
    );
    all.extend(
        answer_reasons()
            .into_iter()
            .map(|reason| Gate::refused(Reason::Answer(reason))),
    );
    all.push(Gate::refused(Reason::NotHeld {
        round: MAX,
        held: MAX,
    }));
    all
}

/// Every reading of the period before.
fn befores() -> Vec<Before> {
    let mut votes = Vec::new();
    for hart in Hart::ALL {
        votes.push(VotesReason::NotThere(hart));
        votes.push(VotesReason::OtherPeriod(hart));
        votes.push(VotesReason::No(hart));
        if hart != Hart::H0 {
            votes.push(VotesReason::OtherRound {
                hart,
                round: MAX,
                h0: MAX,
            });
        }
    }
    let seconds: Vec<Result<Round, AnswerReason>> = core::iter::once(Ok(MAX))
        .chain(answer_reasons().into_iter().map(Err))
        .collect();
    let mut all = vec![Before::Yes { round: MAX }];
    for votes in votes {
        for seconds in &seconds {
            all.push(Before::Not {
                votes,
                seconds: *seconds,
            });
        }
    }
    all
}

/// The rows of the status of `period`, `gate` and `before`.
fn rows_of(period: u64, gate: Gate, before: Before) -> Rows {
    status_rows(&status_of(Tick::new(period), gate, before))
}

/// Row `row` as text.
fn text(rows: &Rows, row: usize) -> String {
    String::from_utf8(rows[row].to_vec()).unwrap()
}

/// `records/briefs/141`, decided 6: the status's rows say who has the lower screen, the menu
/// or a program by its name and its round, and where it has no permit whose answer stopped
/// it, inside the status's four rows.
#[test]
fn the_status_says_who_has_the_lower_screen_and_whose_answer_stopped_a_program() {
    let with = |lower: Lower| {
        rows_of(
            7,
            permitted_for(Round::new(3), Sides::Agree).with_lower(lower),
            Before::Yes {
                round: Round::new(2),
            },
        )
    };
    let menu = with(Lower::Menu);
    assert_eq!(
        text(&menu, 0).trim_end(),
        "status of period 00000000000000000007 lower: menu"
    );
    assert_eq!(
        text(&menu, 1).trim_end(),
        "permit for 00000000000000000003, sides agree"
    );
    let bonk = with(Lower::Program {
        name: b"bonk",
        held: Some(program::Round::new(5)),
        stopped: None,
    });
    assert_eq!(
        text(&bonk, 0).trim_end(),
        "status of period 00000000000000000007 lower: bonk round 00000000000000000005"
    );
    let stopped = with(Lower::Program {
        name: b"bonk",
        held: Some(program::Round::new(5)),
        stopped: Some(Stopped::Answer(Whose::Member(Third::One))),
    });
    assert_eq!(text(&stopped, 0), text(&bonk, 0));
    assert_eq!(
        text(&stopped, 1).trim_end(),
        "permit for 00000000000000000003, sides agree; stopped: OS member 1"
    );
    let none = with(Lower::Program {
        name: b"counter",
        held: None,
        stopped: Some(Stopped::NoProgram),
    });
    assert_eq!(
        text(&none, 0).trim_end(),
        "status of period 00000000000000000007 lower: counter"
    );
    assert_eq!(
        text(&none, 1).trim_end(),
        "permit for 00000000000000000003, sides agree; stopped: no program"
    );
}

/// Who has the lower screen is read from the kernel's value as the two sides agree on it:
/// a permit whose sides do not agree, and no permit, say nothing of it.
#[test]
fn only_a_permit_whose_sides_agree_says_who_has_the_lower_screen() {
    for sides in [Sides::NotLabelled, Sides::Differ, Sides::NotAValue] {
        let gate = permitted_for(Round::new(3), sides).with_lower(Lower::Menu);
        assert_eq!(gate, permitted_for(Round::new(3), sides));
    }
    let refused = Gate::refused(Reason::NotHeld {
        round: MAX,
        held: MAX,
    });
    assert_eq!(refused.with_lower(Lower::Menu), refused);
    let rows = rows_of(1, refused, Before::Yes { round: MAX });
    assert!(!text(&rows, 0).contains("lower"));
}

#[test]
fn a_program_s_longest_name_and_round_and_every_whose_are_shown_whole() {
    for stopped in stoppeds() {
        let lower = Lower::Program {
            name: LONGEST,
            held: Some(program::Round::new(u64::MAX)),
            stopped: Some(stopped),
        };
        let rows = rows_of(
            1,
            permitted_for(MAX, Sides::Agree).with_lower(lower),
            Before::Yes { round: MAX },
        );
        assert!(text(&rows, 0)
            .trim_end()
            .ends_with(&format!("lower: counter round {:020}", u64::MAX)));
        let whose = match stopped {
            Stopped::Kernel => String::from("kernel"),
            Stopped::NotHeld => String::from("round not held"),
            Stopped::Label => String::from("label"),
            Stopped::NoProgram => String::from("no program"),
            Stopped::Answer(Whose::Ring(Seat::Coordinator)) => String::from("coordinator"),
            Stopped::Answer(Whose::Ring(Seat::Member(member))) => {
                format!("member {}", member.index())
            }
            Stopped::Answer(Whose::Member(member)) => format!("OS member {}", member.index()),
        };
        assert!(
            text(&rows, 1)
                .trim_end()
                .ends_with(&format!("; stopped: {whose}")),
            "{stopped:?}"
        );
    }
}

#[test]
fn a_status_s_rows_are_laid_out_as_written_here() {
    let rows = rows_of(
        7,
        permitted_for(Round::new(3), Sides::Agree),
        Before::Yes {
            round: Round::new(2),
        },
    );
    let want = [
        "status of period 00000000000000000007",
        "permit for 00000000000000000003, sides agree",
        "before: all yes for 00000000000000000002",
        "",
    ];
    for (row, want) in want.iter().enumerate() {
        assert_eq!(text(&rows, row), format!("{want:<80}"), "{row}");
    }
    let rows = rows_of(
        12,
        Gate::refused(Reason::Answer(AnswerReason::OtherRound {
            seat: Seat::Member(Third::Two),
            round: Round::new(5),
            coordinator: Round::new(4),
        })),
        Before::Not {
            votes: VotesReason::No(Hart::H2),
            seconds: Err(AnswerReason::Found(
                Seat::Member(Third::One),
                Finding::ResultMissing(StepId::new(0).unwrap(), Side::B),
            )),
        },
    );
    let want = [
        "status of period 00000000000000000012",
        "member 2 clear for 00000000000000000005, coordinator for 00000000000000000004",
        "before: H2 no",
        "member 1 found result missing, step 000, side B",
    ];
    for (row, want) in want.iter().enumerate() {
        assert_eq!(text(&rows, row), format!("{want:<80}"), "{row}");
    }
}

#[test]
fn the_status_takes_four_rows_of_eighty_columns() {
    assert_eq!((STATUS_ROWS, STATUS_COLUMNS), (4, 80));
}

#[test]
fn every_field_lies_inside_one_row_of_the_status_and_no_two_fields_share_a_cell() {
    for (n, field) in FIELDS.iter().enumerate() {
        assert!(
            field.row < STATUS_ROWS && field.end() <= STATUS_COLUMNS,
            "{field:?}"
        );
        assert!(field.width > 0, "{field:?}");
        for other in FIELDS.iter().skip(n + 1) {
            let apart = field.row != other.row
                || field.end() <= other.column
                || other.end() <= field.column;
            assert!(apart, "{field:?} {other:?}");
        }
    }
}

#[test]
fn every_status_s_rows_are_printing_bytes_and_every_field_of_words_ends_in_a_space() {
    let gates = gates();
    let befores = befores();
    assert!(gates.len() > 100 && befores.len() > 1_000);
    for gate in &gates {
        for before in &befores {
            let rows = rows_of(u64::MAX, *gate, *before);
            for row in &rows {
                assert!(
                    row.iter().all(|byte| (0x20..0x7F).contains(byte)),
                    "{}",
                    String::from_utf8_lossy(row)
                );
            }
            for field in &FIELDS {
                let cells = &rows[field.row][field.column..field.end()];
                let written = match field.shows {
                    Shows::Words(text) => {
                        assert_eq!(cells, text);
                        continue;
                    }
                    Shows::Period => {
                        assert_eq!(cells, b"18446744073709551615");
                        continue;
                    }
                    Shows::Gate | Shows::Votes => true,
                    Shows::Seconds => matches!(before, Before::Not { .. }),
                    Shows::Lower => {
                        matches!(gate, Gate::Permit(permitted) if permitted.lower().is_some())
                    }
                };
                assert_eq!(cells[field.width - 1], b' ', "{field:?} {cells:?}");
                assert_eq!(cells[0] != b' ', written, "{field:?} {cells:?}");
            }
        }
    }
}

/// The longest text of each field is shown whole, to its last cell. For the gate's field and
/// the second answers': an observer clear for another round than the coordinator's, with the
/// largest rounds, the coordinator itself among them, which the types hold and the gate's
/// function never gives (`records/briefs/102-handback.md`, part 1): its text fills all
/// eighty cells, and is whole. For the votes' field: a hart's yes for another round than
/// H0's. The break of step 3's check (part 7, break 5), the votes' field forty wide, cuts
/// H0's round, and is caught here.
#[test]
fn the_longest_text_of_every_field_of_words_is_shown_whole() {
    let second = u64::MAX - 1;
    for seat in Seat::ALL {
        let reason = AnswerReason::OtherRound {
            seat,
            round: MAX,
            coordinator: Round::new(second),
        };
        let who = match seat {
            Seat::Coordinator => String::from("coordinator"),
            Seat::Member(member) => format!("member {}", member.index()),
        };
        let said = format!(
            "{who} clear for {:020}, coordinator for {second:020}",
            u64::MAX
        );
        let rows = rows_of(
            1,
            Gate::refused(Reason::Answer(reason)),
            Before::Not {
                votes: VotesReason::No(Hart::H1),
                seconds: Err(reason),
            },
        );
        assert_eq!(text(&rows, 1).trim_end(), said);
        assert_eq!(text(&rows, 3).trim_end(), said);
        if seat == Seat::Coordinator {
            assert_eq!(said.len(), STATUS_COLUMNS);
        }
    }
    for (hart, name) in [(Hart::H1, "H1"), (Hart::H2, "H2"), (Hart::H3, "H3")] {
        let rows = rows_of(
            1,
            permitted_for(MAX, Sides::Agree),
            Before::Not {
                votes: VotesReason::OtherRound {
                    hart,
                    round: MAX,
                    h0: Round::new(second),
                },
                seconds: Ok(MAX),
            },
        );
        assert_eq!(
            text(&rows, 2).trim_end(),
            format!(
                "before: {name} yes for {:020}, H0 for {second:020}",
                u64::MAX
            )
        );
    }
}

#[test]
fn the_second_answers_row_is_spaces_where_the_votes_were_all_yes() {
    for gate in gates() {
        let rows = rows_of(1, gate, Before::Yes { round: MAX });
        assert!(rows[3].iter().all(|byte| *byte == b' '));
    }
}

#[test]
fn every_number_is_at_its_fixed_width_whole() {
    for (period, round) in [(1, 0), (10, 99), (u64::MAX, u64::MAX)] {
        let rows = rows_of(
            period,
            permitted_for(Round::new(round), Sides::Differ),
            Before::Yes {
                round: Round::new(round),
            },
        );
        assert_eq!(
            text(&rows, 0).trim_end(),
            format!("status of period {period:020}")
        );
        assert_eq!(
            text(&rows, 1).trim_end(),
            format!("permit for {round:020}, sides differ")
        );
        assert_eq!(
            text(&rows, 2).trim_end(),
            format!("before: all yes for {round:020}")
        );
    }
    let last = FixedId::new(FIXED_IDS - 1).unwrap();
    let rows = rows_of(
        1,
        Gate::refused(Reason::Answer(AnswerReason::Found(
            Seat::Coordinator,
            Finding::FixedDiffers(last),
        ))),
        Before::Yes { round: MAX },
    );
    assert_eq!(
        text(&rows, 1).trim_end(),
        format!("coordinator found fixed differs, {}", FIXED_IDS - 1)
    );
    let step = StepId::new(STEP_IDS - 1).unwrap();
    let rows = rows_of(
        1,
        Gate::refused(Reason::Answer(AnswerReason::Found(
            Seat::Coordinator,
            Finding::NotAllowed(step),
        ))),
        Before::Yes { round: MAX },
    );
    assert_eq!(
        text(&rows, 1).trim_end(),
        format!("coordinator found not allowed, step {}", STEP_IDS - 1)
    );
}

#[test]
fn no_two_statuses_the_page_tells_apart_give_the_same_rows() {
    // The period, the gate and the period before each lie in fields of their own, so two
    // statuses give the same rows only if they agree in all three. Each is held apart here
    // over every value the tests go through, the other two held still.
    let before = Before::Yes { round: MAX };
    let gate = Gate::refused(Reason::NotHeld {
        round: MAX,
        held: MAX,
    });
    let gates = gates();
    let by_gate: BTreeSet<Rows> = gates.iter().map(|gate| rows_of(1, *gate, before)).collect();
    assert_eq!(by_gate.len(), gates.len());
    let befores = befores();
    let by_before: BTreeSet<Rows> = befores
        .iter()
        .map(|before| rows_of(1, gate, *before))
        .collect();
    assert_eq!(by_before.len(), befores.len());
    let periods = [0, 1, 2, 9, 10, 99, 100, u64::MAX - 1, u64::MAX];
    let by_period: BTreeSet<Rows> = periods
        .iter()
        .map(|period| rows_of(*period, gate, before))
        .collect();
    assert_eq!(by_period.len(), periods.len());
    // And a change of one leaves the other two's fields as they were.
    let one = rows_of(5, gates[3], befores[40]);
    let other = rows_of(6, gates[90], befores[2000]);
    for field in &FIELDS {
        let cells = |rows: &Rows| rows[field.row][field.column..field.end()].to_vec();
        let mixed = match field.shows {
            Shows::Words(_) => continue,
            Shows::Period => rows_of(5, gates[90], befores[2000]),
            Shows::Gate | Shows::Lower => rows_of(6, gates[3], befores[2000]),
            Shows::Votes | Shows::Seconds => rows_of(6, gates[90], befores[40]),
        };
        assert_eq!(cells(&mixed), cells(&one), "{field:?}");
        // Who has the lower screen is the gate's, and spaces for both gates here: the gates'
        // rows, it among them, are held apart above.
        if field.shows != Shows::Lower {
            assert_ne!(cells(&one), cells(&other), "{field:?}");
        }
    }
}

#[test]
fn rows_wider_than_the_status_needs_are_spaces_past_it() {
    let status = status_of(Tick::new(3), gates()[7], befores()[33]);
    let narrow: Rows = status_rows(&status);
    let wide: [[u8; STATUS_COLUMNS + 9]; STATUS_ROWS] = status_rows(&status);
    for (narrow, wide) in narrow.iter().zip(&wide) {
        assert_eq!(&wide[..STATUS_COLUMNS], narrow);
        assert!(wide[STATUS_COLUMNS..].iter().all(|byte| *byte == b' '));
    }
}

#[test]
fn the_period_is_read_back_from_the_status_s_first_row_and_from_no_other() {
    for period in [0, 1, 6, 12_345, u64::MAX] {
        let rows = rows_of(period, gates()[0], befores()[0]);
        assert_eq!(period_of(0, &rows[0]), Some(Tick::new(period)));
        for (row, cells) in rows.iter().enumerate().skip(1) {
            assert_eq!(period_of(row, cells), None, "{row}");
        }
        let mut words = rows[0];
        words[3] = b'X';
        assert_eq!(period_of(0, &words), None);
        let mut digits = rows[0];
        digits[PERIOD_WORDS.len() + 4] = b' ';
        assert_eq!(period_of(0, &digits), None);
        assert_eq!(
            period_of(0, &rows[0][..PERIOD_WORDS.len() + NUMBER - 1]),
            None
        );
    }
}
