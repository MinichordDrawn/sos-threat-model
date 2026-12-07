//! The step: `records/briefs/139`, decided 3, and what to build, 2, a test for each
//! sentence of it.

use super::*;
use crate::input::END_KEY;
use Across::{Left, Right};
use UpDown::{Down, Up};

/// A state in the middle of a game: the paddles in the middle, the ball far from every
/// wall and paddle.
fn middle() -> Bonk {
    at(6, 6, (30, 7), Right, Down, (2, 3))
}

/// The ball's cell: its column of the court and its row.
fn ball(state: &Bonk) -> (usize, usize) {
    (state.column().court_column(), state.row().get())
}

#[test]
fn w_and_s_move_the_left_paddle_up_and_down_one_row() {
    assert_eq!(middle().next(&keys(b"w")).left().top(), 5);
    assert_eq!(middle().next(&keys(b"s")).left().top(), 7);
    assert_eq!(middle().next(&keys(b"w")).right().top(), 6);
    assert_eq!(middle().next(&keys(b"s")).right().top(), 6);
}

#[test]
fn o_and_l_move_the_right_paddle_up_and_down_one_row() {
    assert_eq!(middle().next(&keys(b"o")).right().top(), 5);
    assert_eq!(middle().next(&keys(b"l")).right().top(), 7);
    assert_eq!(middle().next(&keys(b"o")).left().top(), 6);
    assert_eq!(middle().next(&keys(b"l")).left().top(), 6);
}

#[test]
fn a_paddle_at_the_top_wall_stays_on_up_and_at_the_bottom_wall_on_down() {
    let top = at(0, 0, (30, 7), Right, Down, (0, 0));
    let bottom = at(13, 13, (30, 7), Right, Down, (0, 0));
    assert_eq!(top.next(&keys(b"w")).left().top(), 0);
    assert_eq!(top.next(&keys(b"o")).right().top(), 0);
    assert_eq!(bottom.next(&keys(b"s")).left().top(), 13);
    assert_eq!(bottom.next(&keys(b"l")).right().top(), 13);
    // And each moves away from its wall.
    assert_eq!(top.next(&keys(b"s")).left().top(), 1);
    assert_eq!(bottom.next(&keys(b"o")).right().top(), 12);
}

/// Every byte but Bonk's five keys does nothing, the end key and the capitals among them.
#[test]
fn every_other_byte_the_end_key_among_them_does_nothing() {
    let without = middle().next(&Input::NONE);
    for byte in u8::MIN..=u8::MAX {
        if b"wsoln".contains(&byte) {
            continue;
        }
        assert_eq!(middle().next(&keys(&[byte])), without, "{byte:#04x}");
    }
    assert_eq!(middle().next(&keys(&[END_KEY; 16])), without);
    assert_eq!(middle().next(&keys(b"WSOLN")), without);
}

#[test]
fn n_begins_a_new_game_at_any_time() {
    let new = Bonk::START.next(&Input::NONE);
    assert_eq!(middle().next(&keys(b"n")), new);
    let late = at(0, 13, (2, 15), Left, Up, (8, 7));
    assert_eq!(late.next(&keys(b"n")), new);
    // Keys after it act on the new game.
    assert_eq!(middle().next(&keys(b"wnsso")).left().top(), 8);
    assert_eq!(middle().next(&keys(b"wnsso")).right().top(), 5);
}

#[test]
fn the_ball_moves_one_cell_each_way() {
    assert_eq!(ball(&middle().next(&Input::NONE)), (31, 8));
    let other = at(6, 6, (30, 7), Left, Up, (0, 0));
    let after = other.next(&Input::NONE);
    assert_eq!(ball(&after), (29, 6));
    assert_eq!((after.across(), after.updown()), (Left, Up));
    // The start moves too: towards the left, up, from the court's column thirty-eight.
    assert_eq!(ball(&Bonk::START.next(&Input::NONE)), (37, 7));
}

#[test]
fn the_ball_turns_at_the_top_and_the_bottom_row() {
    let top = at(6, 6, (30, 0), Right, Up, (0, 0)).next(&Input::NONE);
    assert_eq!((ball(&top), top.updown()), ((31, 1), Down));
    let bottom = at(6, 6, (30, 15), Left, Down, (0, 0)).next(&Input::NONE);
    assert_eq!((ball(&bottom), bottom.updown()), ((29, 14), Up));
}

/// Beside the left paddle, moving to it, with the paddle over the row it is in, the row it
/// moves to, or both: it turns, and moves one cell away from the paddle.
#[test]
fn the_ball_turns_at_the_left_paddle_the_corners_among_it() {
    // (paddle's top, ball's row, its way up or down)
    let turns = [
        (6, 7, Down),   // over both rows
        (8, 7, Down),   // over the row it moves to: the paddle's top corner
        (4, 6, Down),   // over the row it is in: the paddle's bottom corner, leaving
        (8, 11, Up),    // over the row it moves to: the bottom corner
        (0, 0, Up),     // at the top wall: it turns there too, onto the paddle
        (13, 15, Down), // at the bottom wall
    ];
    for (paddle, row, updown) in turns {
        let after = at(paddle, 6, (1, row), Left, updown, (0, 0)).next(&Input::NONE);
        assert_eq!(after.across(), Right, "{paddle} {row} {updown:?}");
        assert_eq!(
            after.column().court_column(),
            2,
            "{paddle} {row} {updown:?}"
        );
        assert_eq!(
            (after.left_score().get(), after.right_score().get()),
            (0, 0)
        );
    }
}

#[test]
fn the_ball_turns_at_the_right_paddle_the_corners_among_it() {
    let turns = [(6, 7, Up), (4, 7, Up), (8, 10, Up), (4, 3, Down)];
    for (paddle, row, updown) in turns {
        let after = at(6, paddle, (74, row), Right, updown, (0, 0)).next(&Input::NONE);
        assert_eq!(after.across(), Left, "{paddle} {row} {updown:?}");
        assert_eq!(
            after.column().court_column(),
            73,
            "{paddle} {row} {updown:?}"
        );
        assert_eq!(
            (after.left_score().get(), after.right_score().get()),
            (0, 0)
        );
    }
}

/// The ball, in the court's row `row` and moving `came` up or down, beside the paddle at the
/// side `side`, whose top row is `top`, and moving to it, the other paddle in the middle: a
/// period on, it has turned away from the paddle into the column beside it, no point
/// scored, and it is in the row `row_after` moving `way` up or down.
/// `records/briefs/150`, decided 3.
fn leaves(
    side: Across,
    top: usize,
    (row, came): (usize, UpDown),
    (row_after, way): (usize, UpDown),
) {
    let (before, column, across) = match side {
        Left => (at(top, 6, (1, row), Left, came, (0, 0)), 2, Right),
        Right => (at(6, top, (74, row), Right, came, (0, 0)), 73, Left),
    };
    let after = before.next(&Input::NONE);
    let at = alloc::format!("{side:?} paddle at {top}, ball in {row} came {came:?}");
    assert_eq!(
        (after.left_score(), after.right_score()),
        (Score::NONE, Score::NONE),
        "{at}"
    );
    assert_eq!(
        (after.across(), after.column().court_column()),
        (across, column),
        "{at}"
    );
    assert_eq!(
        (after.row().get(), after.updown()),
        (row_after, way),
        "{at}"
    );
}

/// Met in the paddle's row above its middle, the ball leaves going up, whichever way it
/// came. The paddle covers rows six to eight; its middle is seven.
#[test]
fn a_ball_met_above_a_paddle_s_middle_row_leaves_going_up() {
    for side in [Left, Right] {
        for came in [Up, Down] {
            leaves(side, 6, (6, came), (5, Up));
        }
    }
}

/// Met in the paddle's middle row, the ball keeps the way it had.
#[test]
fn a_ball_met_in_a_paddle_s_middle_row_keeps_its_way() {
    for side in [Left, Right] {
        leaves(side, 6, (7, Up), (6, Up));
        leaves(side, 6, (7, Down), (8, Down));
    }
}

/// Met in the paddle's row below its middle, the ball leaves going down, whichever way it
/// came.
#[test]
fn a_ball_met_below_a_paddle_s_middle_row_leaves_going_down() {
    for side in [Left, Right] {
        for came in [Up, Down] {
            leaves(side, 6, (8, came), (9, Down));
        }
    }
}

/// Met corner to corner, the ball in the row next to a paddle's end and moving onto it, it
/// is above or below the paddle's middle as its row is: off the top end it leaves going
/// up, off the bottom end going down.
#[test]
fn a_ball_met_corner_to_corner_leaves_up_off_the_top_end_and_down_off_the_bottom() {
    for side in [Left, Right] {
        leaves(side, 6, (5, Down), (4, Up));
        leaves(side, 6, (9, Up), (10, Down));
    }
}

/// A ball sent up in the top row turns at the wall as any other does, into the row below
/// it going down; and one sent down in the bottom row into the row above it going up. Both
/// met in a paddle's end row, and both met corner to corner.
#[test]
fn a_ball_sent_up_in_the_top_row_or_down_in_the_bottom_turns_at_the_wall() {
    for side in [Left, Right] {
        leaves(side, 0, (0, Up), (1, Down));
        leaves(side, 1, (0, Up), (1, Down));
        leaves(side, 13, (15, Down), (14, Up));
        leaves(side, 12, (15, Down), (14, Up));
    }
}

/// Past the left paddle, over neither row: a point for the right, and the ball served from
/// the middle towards the left, which lost it, down, since the points so far are one.
#[test]
fn past_the_left_paddle_is_a_point_for_the_right_served_towards_the_left() {
    for (paddle, row, updown) in [(4, 7, Down), (8, 11, Down), (13, 9, Up), (0, 4, Up)] {
        let after = at(paddle, 6, (1, row), Left, updown, (0, 0)).next(&Input::NONE);
        assert_eq!(
            (after.left_score().get(), after.right_score().get()),
            (0, 1)
        );
        assert_eq!(ball(&after), (38, 7), "{paddle} {row} {updown:?}");
        assert_eq!((after.across(), after.updown()), (Left, Down));
    }
}

#[test]
fn past_the_right_paddle_is_a_point_for_the_left_served_towards_the_right() {
    let after = at(6, 0, (74, 9), Right, Down, (0, 0)).next(&Input::NONE);
    assert_eq!(
        (after.left_score().get(), after.right_score().get()),
        (1, 0)
    );
    assert_eq!(ball(&after), (37, 7));
    assert_eq!((after.across(), after.updown()), (Right, Down));
}

/// Up where the points so far, this one counted, are even, from the lower middle row; down
/// where they are odd, from the upper.
#[test]
fn the_serve_is_up_or_down_by_whether_the_points_so_far_are_even_or_odd() {
    let even = at(13, 6, (1, 2), Left, Up, (2, 3)).next(&Input::NONE);
    assert_eq!((even.left_score().get(), even.right_score().get()), (2, 4));
    assert_eq!((ball(&even), even.updown()), ((38, 8), Up));
    let odd = at(13, 6, (1, 2), Left, Up, (2, 2)).next(&Input::NONE);
    assert_eq!((ball(&odd), odd.updown()), ((38, 7), Down));
    let even = at(6, 13, (74, 2), Right, Up, (4, 1)).next(&Input::NONE);
    assert_eq!((ball(&even), even.updown()), ((37, 8), Up));
}

/// The ninth point wins; then the ball stays, the paddles still move, other keys do
/// nothing, and `n` begins a new game.
#[test]
fn at_nine_the_ball_stays_and_only_n_changes_anything_but_the_paddles() {
    let won = at(0, 6, (1, 9), Left, Down, (3, 8)).next(&Input::NONE);
    assert_eq!((won.left_score().get(), won.right_score().get()), (3, 9));
    assert!(won.won());
    for _ in 0..3 {
        assert_eq!(won.next(&Input::NONE), won);
    }
    let moved = won.next(&keys(b"sso"));
    assert_eq!((moved.left().top(), moved.right().top()), (2, 5));
    assert_eq!(ball(&moved), ball(&won));
    assert_eq!(
        (
            moved.across(),
            moved.updown(),
            moved.left_score(),
            moved.right_score()
        ),
        (
            won.across(),
            won.updown(),
            won.left_score(),
            won.right_score()
        )
    );
    assert_eq!(won.next(&keys(&[END_KEY, b'x', b'W'])), won);
    assert_eq!(won.next(&keys(b"n")), Bonk::START.next(&Input::NONE));
    // A left score of nine stops it too.
    let left = at(6, 6, (30, 7), Right, Down, (9, 0));
    assert_eq!(left.next(&Input::NONE), left);
}

/// Sixteen keys in one period act in their order: the same keys in another order end
/// elsewhere where a wall stops some of them.
#[test]
fn sixteen_keys_in_one_period_act_in_their_order() {
    let up_then_down = middle().next(&keys(b"wwwwwwwwssssssss"));
    assert_eq!(up_then_down.left().top(), 8);
    let down_then_up = middle().next(&keys(b"sssssssswwwwwwww"));
    assert_eq!(down_then_up.left().top(), 5);
    let both = middle().next(&keys(b"oooooooolllnwoll"));
    assert_eq!((both.left().top(), both.right().top()), (5, 7));
    assert_eq!((both.left_score().get(), both.right_score().get()), (0, 0));
}
