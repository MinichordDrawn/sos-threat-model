//! The rows: `records/briefs/139`, decided 4, and what to build, 3; `records/briefs/150`,
//! decided 2, the court in the middle of the screen.

use super::*;
use crate::screen::lower::LOWER_ROWS;
use crate::screen::row::prints;
use crate::screen::shown::{STATUS, VALUE};
use crate::screen::{COLUMNS, ROWS};
use Across::{Left, Right};
use UpDown::{Down, Up};

/// `n` spaces.
fn spaces(n: usize) -> alloc::string::String {
    " ".repeat(n)
}

/// The keys' line, written out here apart from the code.
fn keys_line() -> alloc::string::String {
    alloc::format!(
        "   left: w up, s down{}right: o up, l down{}n: a new game{}",
        spaces(8),
        spaces(8),
        spaces(11)
    )
}

/// The start's eighteen rows, written out here apart from the code: the scores nought, the
/// paddles over the court's rows six to eight, and the ball in row eight, column forty of
/// the screen, moving up and to the left. The court is in the middle of the screen: a
/// space, a wall, the paddles' columns and the ball's seventy-four, a wall and a space.
#[test]
fn the_start_is_drawn_as_written_here() {
    let blank = alloc::format!(" |{}| ", spaces(76));
    let paddles = alloc::format!(" |#{}#| ", spaces(74));
    let mut want = alloc::vec![alloc::format!(
        "   left 0{}first to 9 wins{}0 right  ",
        spaces(23),
        spaces(24)
    )];
    want.extend(core::iter::repeat_n(blank.clone(), 6));
    want.extend(core::iter::repeat_n(paddles, 2));
    want.push(alloc::format!(" |#{}\\{}#| ", spaces(37), spaces(36)));
    want.extend(core::iter::repeat_n(blank, 7));
    want.push(keys_line());
    assert_eq!(text(&Bonk::START), want);
}

/// A state in the middle of a game, three to five, written out here apart from the code:
/// the left paddle over rows two to four, the right over ten to twelve, and the ball in row
/// four, column fifty-nine of the screen, the court's fifty-seven, moving up and to the
/// right.
#[test]
fn a_state_in_the_middle_of_a_game_is_drawn_as_written_here() {
    let state = at(2, 10, (57, 4), Right, Up, (3, 5));
    let blank = alloc::format!(" |{}| ", spaces(76));
    let left = alloc::format!(" |#{}| ", spaces(75));
    let right = alloc::format!(" |{}#| ", spaces(75));
    let mut want = alloc::vec![alloc::format!(
        "   left 3{}first to 9 wins{}5 right  ",
        spaces(23),
        spaces(24)
    )];
    want.extend(core::iter::repeat_n(blank.clone(), 2));
    want.extend(core::iter::repeat_n(left, 2));
    want.push(alloc::format!(" |#{}/{}| ", spaces(56), spaces(18)));
    want.extend(core::iter::repeat_n(blank.clone(), 5));
    want.extend(core::iter::repeat_n(right, 3));
    want.extend(core::iter::repeat_n(blank, 3));
    want.push(keys_line());
    assert_eq!(text(&state), want);
}

/// States to draw: the start, one won, and many drawn by a seed.
fn states() -> alloc::vec::Vec<Bonk> {
    let mut draw = Draw(0x0139_D2A3_0139_D2A3);
    let mut states = alloc::vec![
        Bonk::START,
        at(0, 13, (39, 8), Left, Up, (9, 4)),
        at(13, 0, (1, 0), Right, Down, (0, 9)),
        at(0, 0, (74, 15), Right, Up, (5, 5)),
    ];
    states.extend((0..2_000).map(|_| Bonk::read(&draw.bytes())));
    states
}

#[test]
fn the_lower_screen_is_the_screen_s_rows_less_the_kernel_s() {
    assert_eq!(LOWER_ROWS, 18);
    assert_eq!(LOWER_ROWS, ROWS - STATUS.len() - VALUE.len());
    assert_eq!(LOWER_ROWS, 1 + COURT_ROWS + 1);
    // A space and a wall each side of the court.
    assert_eq!(COLUMNS, 2 + COURT_COLUMNS + 2);
    assert_eq!(COURT_COLUMNS, 76);
}

#[test]
fn every_byte_of_the_eighteen_rows_of_eighty_prints() {
    for state in states() {
        let rows = state.rows();
        assert_eq!(rows.len(), 18);
        for row in rows {
            assert_eq!(row.len(), 80);
            assert!(row.iter().all(|cell| prints(cell.get())), "{state:?}");
        }
    }
}

/// The court's rows hold a wall in the second and the second last column, and a space
/// outside each; the paddles stand in the court's first and last columns, the screen's third
/// and third last, over their rows and no other; the ball is in its cell, the one cell of
/// its kind; and every other cell of the court is a space.
#[test]
fn the_walls_the_paddles_and_the_ball_are_where_the_state_says() {
    for state in states() {
        let rows = state.rows();
        let ball = (state.row().get() + 1, state.column().court_column() + 2);
        for (at, row) in rows.iter().enumerate().skip(1).take(COURT_ROWS) {
            let court_row = at - 1;
            for (column, cell) in row.iter().enumerate() {
                let byte = cell.get();
                let want = if column == 0 || column == COLUMNS - 1 {
                    b' '
                } else if column == 1 || column == COLUMNS - 2 {
                    b'|'
                } else if (at, column) == ball {
                    byte
                } else if (column == 2 && state.left().covers(court_row))
                    || (column == COLUMNS - 3 && state.right().covers(court_row))
                {
                    b'#'
                } else {
                    b' '
                };
                assert_eq!(byte, want, "{state:?} at {at}, {column}");
            }
        }
        let mark = rows[ball.0][ball.1].get();
        assert!(mark == b'/' || mark == b'\\', "{state:?}");
    }
}

/// The ball is drawn as the line it moves along: `/` up and right or down and left, `\`
/// up and left or down and right. So each of its ways shows.
#[test]
fn the_ball_is_drawn_as_the_line_it_moves_along() {
    for (across, updown, mark) in [
        (Right, Up, b'/'),
        (Left, Down, b'/'),
        (Left, Up, b'\\'),
        (Right, Down, b'\\'),
    ] {
        let state = at(6, 6, (30, 7), across, updown, (0, 0));
        assert_eq!(state.rows()[8][32].get(), mark);
    }
}

#[test]
fn the_first_row_shows_the_scores_and_the_last_the_keys() {
    let state = at(6, 6, (30, 7), Left, Up, (3, 7));
    let text = text(&state);
    assert_eq!(text[0].as_bytes()[8], b'3');
    assert_eq!(text[0].as_bytes()[71], b'7');
    assert!(text[0].contains("left"));
    assert!(text[0].contains("right"));
    assert!(text[17].contains('w') && text[17].contains('n'));
    assert!(text[0].contains("first to 9"));
    // A game won says so, and how to begin another.
    let won = super::text(&at(6, 6, (30, 7), Left, Up, (3, 9)));
    assert!(won[0].contains("game over") && won[0].contains("n for a new game"));
    assert_eq!(won[0].as_bytes()[71], b'9');
}

/// Two states that differ in one field, any one of the eight, give rows that differ.
#[test]
fn two_states_that_differ_in_one_field_give_rows_that_differ() {
    for state in states() {
        let bytes = state.encode();
        for field in 0..STATE_LEN {
            let mut other = bytes;
            other[field] = other[field].wrapping_add(1);
            let other = Bonk::read(&other);
            let changed: alloc::vec::Vec<usize> = (0..STATE_LEN)
                .filter(|at| other.encode()[*at] != bytes[*at])
                .collect();
            assert_eq!(changed, [field], "{state:?}");
            assert_ne!(state.rows(), other.rows(), "{state:?}, field {field}");
        }
    }
}
