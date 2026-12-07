//! Every tag in the crate, held apart. Built only for tests. `design.md`, "The types": one
//! changed byte is one fault, so no one changed bit may turn one tag into another that can
//! stand in the same place.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

extern crate std;

use crate::{answer, finding, label, program, verdict, vote, PATTERN};

/// How many bits apart two tags of one place must be, and every tag from each fill.
const APART: u32 = 4;

/// The three fills a byte of memory may hold that nobody wrote as a tag.
const FILLS: [u8; 3] = [0x00, 0xFF, PATTERN];

fn bits_apart(a: u8, b: u8) -> u32 {
    (a ^ b).count_ones()
}

/// Every pair of tags in one place is at least four bits apart.
fn held_apart(place: &str, tags: &[(&str, u8)]) {
    for (i, (name, tag)) in tags.iter().enumerate() {
        for (other, other_tag) in &tags[i + 1..] {
            assert!(
                bits_apart(*tag, *other_tag) >= APART,
                "{place}: {name} {tag:#04x} and {other} {other_tag:#04x}"
            );
        }
    }
}

/// Every tag given is at least four bits from each fill.
fn apart_from_fills(place: &str, tags: &[(&str, u8)]) {
    for (name, tag) in tags {
        for fill in FILLS {
            assert!(
                bits_apart(*tag, fill) >= APART,
                "{place}: {name} {tag:#04x} and the fill {fill:#04x}"
            );
        }
    }
}

#[test]
fn every_tag_is_four_bits_from_every_tag_of_its_place_and_from_the_fills() {
    // The first byte of every stored form: a label's, an answer's and a vote's. Answers
    // and votes have one length, and a label's tag is held to them too. These are the
    // four kinds of `spaces.md`, "A write that is cut part-way", that begin with a tag no
    // other kind uses.
    let first_bytes = [
        ("label for a round", label::FOR),
        ("first answer", answer::FIRST),
        ("second answer", answer::SECOND),
        ("vote", vote::VOTE),
    ];
    held_apart(
        "first byte",
        &[
            ("empty label", label::EMPTY),
            first_bytes[0],
            first_bytes[1],
            first_bytes[2],
            first_bytes[3],
        ],
    );
    apart_from_fills("first byte", &first_bytes);
    // An empty label's tag is zero by design: a slot never written is all zero. It is
    // held from the other two fills.
    assert_eq!(label::EMPTY, 0x00);
    for fill in [0xFF, PATTERN] {
        assert!(bits_apart(label::EMPTY, fill) >= APART);
    }

    // A verdict's tag, inside an answer.
    let verdict = [("clear", verdict::CLEAR), ("found", verdict::FOUND)];
    held_apart("verdict", &verdict);
    apart_from_fills("verdict", &verdict);

    // A say's tag, inside a vote.
    let say = [("yes", vote::YES), ("no", vote::NO)];
    held_apart("say", &say);
    apart_from_fills("say", &say);
}

#[test]
fn a_program_s_tags_are_four_bits_from_every_tag_of_either_scope_and_from_the_fills() {
    // A program's first bytes stand in places of their own, but a write of one scope can
    // land in the other's place (`programs.md`, "Where a program's pages lie"), so each is
    // held apart from every first byte of both scopes.
    let program = [
        ("a program's label for a round", program::LABEL),
        ("a program's first answer", program::FIRST),
        ("a program's second answer", program::SECOND),
        ("an OS member's answer about a program", program::ABOUT),
        ("a program's vote", program::VOTE),
    ];
    let mut every = std::vec![
        ("empty label", label::EMPTY),
        ("label for a round", label::FOR),
        ("first answer", answer::FIRST),
        ("second answer", answer::SECOND),
        ("vote", vote::VOTE),
    ];
    every.extend(program);
    held_apart("first byte of either scope", &every);
    apart_from_fills("a program's first byte", &program);
}

#[test]
fn the_finding_tags_are_only_different_from_each_other_and_not_zero() {
    // No rule acts on which finding it was, so a finding's tag is held to less: it is
    // not zero, and no two kinds share one. One bit may turn one kind into another.
    let tags = [
        finding::ROUNDS_DIFFER,
        finding::WRONG_LABEL,
        finding::PART_DIFFERS,
        finding::FIXED_DIFFERS,
        finding::REFERENCE_DIFFERS,
        finding::RESULT_MISSING,
        finding::RESULTS_DIFFER,
        finding::NOT_A_VALUE,
        finding::NOT_ALLOWED,
    ];
    for (i, tag) in tags.iter().enumerate() {
        assert_ne!(*tag, 0, "finding tag {i}");
        for other in &tags[i + 1..] {
            assert_ne!(tag, other, "finding tag {i}");
        }
    }
}
