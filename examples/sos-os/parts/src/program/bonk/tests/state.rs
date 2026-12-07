//! The state and its bytes: `records/briefs/139`, decided 2, and what to build, 1.

use super::*;
use sos_types::PATTERN;

/// Many runs of bytes drawn by a seed, and the pattern, all nought and all `0xFF`: each is
/// a state, and every field of it is inside the court.
#[test]
fn every_run_of_bytes_is_a_state_with_every_field_inside_the_court() {
    let mut draw = Draw(0x0B0C_4B0C_1390_0139);
    let mut runs = alloc::vec![[PATTERN; STATE_LEN], [0; STATE_LEN], [0xFF; STATE_LEN]];
    runs.extend((0..20_000).map(|_| draw.bytes()));
    for bytes in runs {
        holds_inside(&Bonk::read(&bytes));
    }
}

/// `read` of `encode` of a state is that state, for drawn states and the start.
#[test]
fn read_of_encode_of_a_state_is_that_state() {
    let mut draw = Draw(0x5EED_0000_0000_0139);
    let mut states = alloc::vec![Bonk::START];
    states.extend((0..20_000).map(|_| Bonk::read(&draw.bytes())));
    for state in states {
        assert_eq!(Bonk::read(&state.encode()), state);
    }
}

/// Each byte is read by its field's own function: its remainder by the field's count, and
/// a way by its lowest bit. Written out here apart from the code.
#[test]
fn each_byte_is_brought_inside_by_its_remainder_and_a_way_by_its_lowest_bit() {
    let state = Bonk::read(&[200, 13, 255, 17, 6, 3, 10, 19]);
    assert_eq!(state.left().top(), 200 % 14);
    assert_eq!(state.right().top(), 13);
    assert_eq!(state.column().court_column(), 255 % 74 + 1);
    assert_eq!(state.row().get(), 1);
    assert_eq!(state.across(), Across::Left);
    assert_eq!(state.updown(), UpDown::Down);
    assert_eq!(state.left_score().get(), 0);
    assert_eq!(state.right_score().get(), 9);
}

/// The bytes in the order the module says: paddles, the ball's column less one and row,
/// its ways, the scores.
#[test]
fn the_bytes_are_the_paddles_the_ball_its_ways_and_the_scores_in_that_order() {
    let state = at(2, 11, (40, 5), Across::Right, UpDown::Down, (3, 7));
    assert_eq!(state.encode(), [2, 11, 39, 5, 1, 1, 3, 7]);
    // The start's column: the right of the seventy-four's two middle ones, thirty-seven
    // from nought, stored as itself.
    assert_eq!(Bonk::START.encode(), [6, 6, 37, 8, 0, 0, 0, 0]);
}

/// The pattern the stage is filled with is a state a game goes on from, not one that is
/// over.
#[test]
fn the_pattern_is_a_state_a_game_goes_on_from() {
    let state = Bonk::read(&[PATTERN; STATE_LEN]);
    assert!(!state.won());
    assert_ne!(state.next(&Input::NONE), state);
}
