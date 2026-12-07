//! The menu as drawn, held to `records/briefs/141`, decided 5, and `records/briefs/150`,
//! decided 6.

extern crate alloc;

use super::*;
use alloc::string::String;
use alloc::vec::Vec;

/// The menu's rows as text, each without the spaces at its end.
fn texts<const P: usize>(cells: &LowerCells) -> Vec<String> {
    cells
        .iter()
        .map(|row| {
            let text: String = row.iter().map(|cell| char::from(cell.get())).collect();
            String::from(text.trim_end())
        })
        .collect()
}

/// The lines of a menu of one program, `bonk`, with the mark on `mark`.
fn one(mark: Choice<1>) -> Vec<String> {
    texts::<1>(&cells(mark, &[b"bonk".as_slice()]))
}

#[test]
fn the_first_row_says_sos_os_and_each_choice_is_a_mark_and_its_name_in_the_table_s_order() {
    let drawn = one(Choice::FIRST);
    assert_eq!(drawn[0], "SOS OS");
    assert_eq!(drawn[1], "");
    assert!(drawn[2].starts_with("> bonk"));
    assert!(drawn[3].starts_with("> exit"));
    for row in &drawn[4..] {
        assert_eq!(row, "", "every other lower row is spaces");
    }
    assert_eq!(drawn.len(), LOWER_ROWS);
}

/// `records/briefs/150`, decided 6: a blank row between the title and the choices.
#[test]
fn the_row_after_the_title_is_spaces_and_the_choices_follow_it() {
    for mark in Choice::<1>::all() {
        let drawn = cells(mark, &[b"bonk".as_slice()]);
        assert!(drawn[1].iter().all(|cell| cell.get() == b' '), "{mark:?}");
        assert_eq!(texts::<1>(&drawn)[0], "SOS OS");
        assert!(texts::<1>(&drawn)[2].starts_with("> bonk"), "{mark:?}");
        assert!(texts::<1>(&drawn)[3].starts_with("> exit"), "{mark:?}");
    }
}

#[test]
fn the_choice_the_mark_is_on_is_drawn_apart_from_the_others() {
    assert_eq!(one(Choice::FIRST)[2..4], ["> bonk <", "> exit"]);
    assert_eq!(one(Choice::Exit)[2..4], ["> bonk", "> exit <"]);
}

#[test]
fn a_menu_of_two_programs_names_both_and_then_exit() {
    let second = Choice::Program(ProgramAt::<2>::new(1).unwrap());
    let drawn = texts::<2>(&cells(second, &[b"counter".as_slice(), b"bonk"]));
    assert_eq!(
        drawn[..6],
        ["SOS OS", "", "> counter", "> bonk <", "> exit", ""]
    );
    assert_eq!(menu_rows::<2>(), 5);
}

/// Every send sends the menu's rows: the title's, the blank one and the choices'. With one
/// program they are four, as many as a send's first rows.
#[test]
fn the_menu_s_rows_are_the_title_s_the_blank_one_and_the_choices_and_fit_a_send_s_first_rows() {
    let rows: Vec<usize> = rows::<1>().map(|row| row.index()).collect();
    assert_eq!(rows, [0, 1, 2, 3]);
    assert_eq!(menu_rows::<1>(), 4);
    assert_eq!(menu_rows::<1>(), crate::screen::lower::CHANGED_A_SEND);
}

#[test]
fn a_name_s_bytes_that_do_not_print_are_drawn_as_dots() {
    let drawn = texts::<1>(&cells(Choice::Exit, &[b"b\x07nk".as_slice()]));
    assert_eq!(drawn[2], "> b.nk");
}
