//! Whole games: `records/briefs/139`, what to build, 4.

use super::*;
use crate::screen::row::prints;
use alloc::vec::Vec;
use Across::{Left, Right};

/// The keys that take `paddle` to the top row `to`, as many as `most` of them: `up` for
/// each row up, `down` for each row down.
fn towards(paddle: Paddle, to: usize, (up, down): (u8, u8), most: usize) -> Vec<u8> {
    let top = paddle.top();
    let (key, rows) = if to < top {
        (up, top - to)
    } else {
        (down, to - top)
    };
    core::iter::repeat_n(key, rows.min(most)).collect()
}

/// The script's keys for one period, with `loser` the player who is to lose this point:
/// the other player's paddle follows the ball's row, at most three rows a period, and the
/// loser's goes to the wall away from the ball, at most thirteen.
fn script(state: &Bonk, loser: Across) -> Input {
    let row = state.row().get();
    let follow = row.saturating_sub(1).min(COURT_ROWS - PADDLE_LEN);
    let away = if row >= COURT_ROWS / 2 {
        0
    } else {
        COURT_ROWS - PADDLE_LEN
    };
    let (left_to, right_to) = match loser {
        Left => (away, follow),
        Right => (follow, away),
    };
    let (left_most, right_most) = match loser {
        Left => (13, 3),
        Right => (3, 13),
    };
    let mut typed = towards(state.left(), left_to, (b'w', b's'), left_most);
    typed.extend(towards(state.right(), right_to, (b'o', b'l'), right_most));
    keys(&typed)
}

/// A game played from the start by the script, to nine: the winner of each point is the
/// script's, the score after each point is the tally of the winners so far, and the game
/// ends at the seventeenth point, nine to eight. The ball then stays.
#[test]
fn a_game_played_by_a_script_goes_to_nine_with_the_score_after_each_point() {
    let winners = [
        Right, Left, Left, Right, Left, Right, Right, Left, Right, Left, Left, Right, Right, Left,
        Right, Left, Right,
    ];
    let mut state = Bonk::START;
    let mut tally = (0, 0);
    let mut points = winners.iter();
    let mut winner = points.next().copied();
    let mut periods = 0;
    while let Some(now) = winner {
        let after = state.next(&script(&state, now.turned()));
        holds_inside(&after);
        let before = state.left_score().get() + state.right_score().get();
        let scored = after.left_score().get() + after.right_score().get();
        if scored != before {
            assert_eq!(scored, before + 1, "one point at a time");
            match now {
                Left => tally.0 += 1,
                Right => tally.1 += 1,
            }
            assert_eq!(
                (after.left_score().get(), after.right_score().get()),
                tally,
                "after point {scored}"
            );
            winner = points.next().copied();
        }
        state = after;
        periods += 1;
        assert!(periods < 20_000, "the game did not end");
    }
    assert_eq!(tally, (8, 9));
    assert!(state.won());
    assert_eq!(state.next(&Input::NONE), state);
    assert_eq!(state.next(&script(&state, Left)).column(), state.column());
}

/// A state drawn by a seed, stepped thousands of times by keys drawn by the seed: every
/// state is inside the court and every row prints.
#[test]
fn thousands_of_drawn_steps_keep_every_state_inside_and_every_row_printing() {
    for seed in [0x0139_0139_0139_0139, 0xB0_4C, 0xFFFF_0000_1234_5678] {
        let mut draw = Draw(seed);
        let mut state = Bonk::read(&draw.bytes());
        let mut seen = (false, false, false);
        for _ in 0..5_000 {
            let after = state.next(&draw.keys());
            holds_inside(&after);
            for row in after.rows() {
                assert!(row.iter().all(|cell| prints(cell.get())));
            }
            seen.0 |= after.won();
            seen.1 |= after.column() != state.column();
            seen.2 |= after.left_score() != state.left_score()
                || after.right_score() != state.right_score();
            state = after;
        }
        // The run was a game: the ball moved and points were scored.
        assert!(seen.1 && seen.2, "{seed:#x}: {seen:?}");
    }
}
