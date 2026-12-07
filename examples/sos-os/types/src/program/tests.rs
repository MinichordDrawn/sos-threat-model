//! The tests of a program's types: each has one byte form, its own tags, and a write cut
//! part-way is of its period only whole, as the kernel's are.

use super::*;
use crate::{check, Tick, ANSWER_LEN, LABEL_LEN, ROUND_LEN, VOTE_LEN};

/// Some rounds, from both ends.
const ROUNDS: [Round; 5] = [
    Round::ZERO,
    Round::new(1),
    Round::new(2),
    Round::new(0x0102_0304_0506_0708),
    Round::new(u64::MAX),
];

fn some_findings() -> [Finding; 7] {
    let first = FixedId::new(0).unwrap();
    let last = FixedId::new(FIXED - 1).unwrap();
    [
        Finding::RoundsDiffer,
        Finding::WrongLabel,
        Finding::ResultMissing,
        Finding::FixedDiffers(first),
        Finding::FixedDiffers(last),
        Finding::ReferenceDiffers(first),
        Finding::ReferenceDiffers(last),
    ]
}

fn some_verdicts() -> [Verdict; 9] {
    let [f0, f1, f2, f3, f4, f5, f6] = some_findings();
    [
        Verdict::Clear { round: Round::ZERO },
        Verdict::Clear {
            round: Round::new(u64::MAX),
        },
        Verdict::Found(f0),
        Verdict::Found(f1),
        Verdict::Found(f2),
        Verdict::Found(f3),
        Verdict::Found(f4),
        Verdict::Found(f5),
        Verdict::Found(f6),
    ]
}

/// Every verdict in each period across the carries.
fn across<T>(make: fn(Tick, Verdict) -> T) -> std::vec::Vec<T> {
    let mut all = std::vec::Vec::new();
    for tick in check::PERIODS_ACROSS_CARRIES {
        for verdict in some_verdicts() {
            all.push(make(tick, verdict));
        }
    }
    all
}

extern crate std;

#[test]
fn a_program_s_round_is_a_word_with_the_kernel_s_rules_of_next_and_slot() {
    assert_eq!(Round::new(7).encode(), [7, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(Round::new(7).encode().len(), ROUND_LEN);
    check::byte_form(&ROUNDS, Round::encode, |b| Some(Round::decode(b)));
    assert_eq!(Round::new(41).next(), Some(Round::new(42)));
    assert_eq!(Round::new(u64::MAX).next(), None);
    for round in ROUNDS {
        assert_eq!(round.slot(), crate::Round::new(round.get()).slot());
    }
}

#[test]
fn a_program_s_round_crosses_to_the_kernel_s_round_of_the_same_number_and_back() {
    for round in ROUNDS {
        let kernel = round.as_kernel();
        assert_eq!(kernel.get(), round.get());
        assert_eq!(kernel.encode(), round.encode());
        assert_eq!(Round::of_kernel(kernel), round);
        assert_eq!(kernel.slot(), round.slot());
    }
}

#[test]
fn a_program_s_label_has_one_byte_form_and_empty_is_all_zero() {
    let mut labels = std::vec![Label::Empty];
    for round in ROUNDS {
        for made in check::PERIODS_ACROSS_CARRIES {
            labels.push(Label::For { round, made });
        }
    }
    check::byte_form(&labels, Label::encode, Label::decode);
    assert_eq!(Label::Empty.encode(), [0; LABEL_LEN]);
    check::fills(Label::decode, Some(Label::Empty), None, None);
    let label = Label::For {
        round: Round::new(5),
        made: Tick::new(9),
    };
    assert!(label.names(Round::new(5)));
    assert!(!label.names(Round::new(4)));
    assert!(!Label::Empty.names(Round::ZERO));
}

#[test]
fn a_program_s_finding_has_one_byte_form_and_no_fill_is_one() {
    check::byte_form(&some_findings(), Finding::encode, Finding::decode);
    check::fills(Finding::decode, None, None, None);
    let past = u16::try_from(FIXED).unwrap().to_le_bytes();
    let mut bytes = Finding::FixedDiffers(FixedId::new(0).unwrap()).encode();
    bytes[1] = past[0];
    bytes[2] = past[1];
    assert_eq!(Finding::decode(&bytes), None);
}

#[test]
fn a_program_has_five_pieces_and_ten_fixed_things() {
    assert_eq!((PIECES, FIXED), (5, 10));
    assert_eq!(FixedId::new(FIXED), None);
    assert_eq!(FixedId::new(FIXED - 1).unwrap().index(), FIXED - 1);
}

#[test]
fn each_answer_and_a_vote_of_a_program_has_one_byte_form_of_the_kernel_s_length() {
    let firsts = across(First::new);
    let seconds = across(Second::new);
    let abouts = across(About::new);
    check::byte_form(&firsts, First::encode, First::decode);
    check::byte_form(&seconds, Second::encode, Second::decode);
    check::byte_form(&abouts, About::encode, About::decode);
    let mut votes = std::vec::Vec::new();
    for tick in check::PERIODS_ACROSS_CARRIES {
        votes.push(Vote::new(tick, Say::No));
        for round in ROUNDS {
            votes.push(Vote::new(tick, Say::Yes { round }));
        }
    }
    check::byte_form(&votes, Vote::encode, Vote::decode);
    assert_eq!(firsts[0].encode().len(), ANSWER_LEN);
    assert_eq!(votes[0].encode().len(), VOTE_LEN);
}

#[test]
fn a_program_s_answer_or_vote_cut_part_way_is_of_its_period_only_whole() {
    check::cut_writes(
        &across(First::new),
        First::encode,
        First::decode,
        First::tick,
    );
    check::cut_writes(
        &across(Second::new),
        Second::encode,
        Second::decode,
        Second::tick,
    );
    check::cut_writes(
        &across(About::new),
        About::encode,
        About::decode,
        About::tick,
    );
    let mut votes = std::vec::Vec::new();
    for tick in check::PERIODS_ACROSS_CARRIES {
        votes.push(Vote::new(tick, Say::No));
        votes.push(Vote::new(
            tick,
            Say::Yes {
                round: Round::new(512),
            },
        ));
    }
    check::cut_writes(&votes, Vote::encode, Vote::decode, Vote::tick);
}

#[test]
fn no_kind_of_either_scope_decodes_as_another_kind_of_a_program() {
    let clear = Verdict::Clear {
        round: Round::new(3),
    };
    let kernel_clear = crate::Verdict::Clear {
        round: crate::Round::new(3),
    };
    let now = Tick::new(5);
    let program = [
        First::new(now, clear).encode(),
        Second::new(now, clear).encode(),
        About::new(now, clear).encode(),
        Vote::new(
            now,
            Say::Yes {
                round: Round::new(3),
            },
        )
        .encode(),
    ];
    let kernel = [
        crate::First::new(now, kernel_clear).encode(),
        crate::Second::new(now, kernel_clear).encode(),
        crate::Vote::new(
            now,
            crate::Say::Yes {
                round: crate::Round::new(3),
            },
        )
        .encode(),
    ];
    for (i, bytes) in program.iter().chain(&kernel).enumerate() {
        let decodes = [
            First::decode(bytes).is_some(),
            Second::decode(bytes).is_some(),
            About::decode(bytes).is_some(),
            Vote::decode(bytes).is_some(),
        ];
        let want: [bool; 4] = core::array::from_fn(|kind| kind == i);
        assert_eq!(decodes, want, "form {i}");
    }
    for bytes in kernel {
        assert_eq!(crate::First::decode(&bytes).is_some(), bytes[0] == 0x69);
    }
    for bytes in program {
        assert_eq!(crate::First::decode(&bytes), None);
        assert_eq!(crate::Second::decode(&bytes), None);
        assert_eq!(crate::Vote::decode(&bytes), None);
    }
}

#[test]
fn a_program_s_label_is_not_the_kernel_s_and_back() {
    let label = Label::For {
        round: Round::new(1),
        made: Tick::new(2),
    };
    assert_eq!(crate::Label::decode(&label.encode()), None);
    let kernel = crate::Label::For {
        round: crate::Round::new(1),
        made: Tick::new(2),
    };
    assert_eq!(Label::decode(&kernel.encode()), None);
}
