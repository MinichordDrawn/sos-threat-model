extern crate alloc;

use super::*;
use crate::input::END_KEY;
use alloc::vec;
use alloc::vec::Vec;

/// The keys of the table in `programs.md`, "The menu", written out here apart from the code.
const W: u8 = b'w';
const S: u8 = b's';
const SPACE: u8 = b' ';
const NEWLINE: u8 = b'\n';
const RETURN: u8 = b'\r';

fn at<const P: usize>(place: usize) -> ProgramAt<P> {
    ProgramAt::new(place).unwrap()
}

/// What `keys` make of `shown`, as the step takes a period's keys.
fn taken<const P: usize>(shown: Shown<P>, keys: &[u8]) -> Taken<P> {
    shown.take(keys.iter())
}

#[test]
fn the_choices_are_the_programs_of_the_table_in_its_order_and_then_exit() {
    assert_eq!(Choice::<0>::all().collect::<Vec<_>>(), [Choice::Exit]);
    assert_eq!(
        Choice::<1>::all().collect::<Vec<_>>(),
        [Choice::Program(at(0)), Choice::Exit]
    );
    assert_eq!(
        Choice::<3>::all().collect::<Vec<_>>(),
        [
            Choice::Program(at(0)),
            Choice::Program(at(1)),
            Choice::Program(at(2)),
            Choice::Exit
        ]
    );
    assert_eq!(ProgramAt::<1>::new(1), None, "no place past the table");
    assert_eq!(ProgramAt::<0>::new(0), None, "a table of none has no place");
    assert_eq!(ProgramAt::<1>::all().collect::<Vec<_>>(), [at::<1>(0)]);
}

#[test]
fn at_boot_the_menu_is_shown_its_mark_on_the_first_choice_and_exit_where_there_is_no_program() {
    assert_eq!(Shown::<1>::START, Shown::Menu(Choice::Program(at(0))));
    assert_eq!(Shown::<2>::START, Shown::Menu(Choice::Program(at(0))));
    assert_eq!(Shown::<0>::START, Shown::Menu(Choice::Exit));
}

#[test]
fn w_and_s_move_the_mark_up_and_down_staying_at_the_first_and_the_last_choice() {
    let menu = |choice| Shown::<2>::Menu(choice);
    let (first, second, exit) = (Choice::Program(at(0)), Choice::Program(at(1)), Choice::Exit);
    for (from, key, to) in [
        (first, S, second),
        (second, S, exit),
        (exit, S, exit),
        (exit, W, second),
        (second, W, first),
        (first, W, first),
    ] {
        assert_eq!(
            taken(menu(from), &[key]),
            Taken {
                shown: menu(to),
                end: false
            },
            "{from:?} {key}"
        );
    }
    assert_eq!(taken(menu(first), &[S, S, S, S]).shown, menu(exit));
    assert_eq!(taken(menu(exit), &[W, W, W]).shown, menu(first));
    // With no program, exit is the first and the last choice.
    for key in [W, S] {
        assert_eq!(
            taken(Shown::<0>::START, &[key]),
            Taken {
                shown: Shown::Menu(Choice::Exit),
                end: false
            }
        );
    }
}

#[test]
fn space_newline_and_carriage_return_each_choose_a_program_or_exit() {
    for key in [SPACE, NEWLINE, RETURN] {
        for place in 0..2 {
            assert_eq!(
                taken(Shown::<2>::Menu(Choice::Program(at(place))), &[key]),
                Taken {
                    shown: Shown::Program(at(place)),
                    end: false
                },
                "{key} {place}"
            );
        }
        assert_eq!(
            taken(Shown::<2>::Menu(Choice::Exit), &[key]),
            Taken {
                shown: Shown::Menu(Choice::Exit),
                end: true
            },
            "{key}"
        );
        assert!(taken(Shown::<0>::START, &[key]).end, "{key}");
    }
}

#[test]
fn the_end_key_in_the_menu_chooses_exit_wherever_the_mark_is() {
    for choice in Choice::<2>::all() {
        assert_eq!(
            taken(Shown::Menu(choice), &[END_KEY]),
            Taken {
                shown: Shown::Menu(choice),
                end: true
            },
            "{choice:?}"
        );
    }
    assert!(taken(Shown::<0>::START, &[END_KEY]).end);
}

#[test]
fn any_other_key_does_nothing_in_the_menu() {
    let acting = [W, S, SPACE, NEWLINE, RETURN, END_KEY];
    for key in (0..=u8::MAX).filter(|key| !acting.contains(key)) {
        for choice in Choice::<2>::all() {
            assert_eq!(
                taken(Shown::Menu(choice), &[key]),
                Taken {
                    shown: Shown::Menu(choice),
                    end: false
                },
                "{key} {choice:?}"
            );
        }
    }
}

#[test]
fn with_a_program_shown_the_end_key_shows_the_menu_its_mark_on_that_program_and_any_other_does_nothing(
) {
    for place in 0..2 {
        let shown = Shown::<2>::Program(at(place));
        assert_eq!(
            taken(shown, &[END_KEY]),
            Taken {
                shown: Shown::Menu(Choice::Program(at(place))),
                end: false
            }
        );
        for key in (0..=u8::MAX).filter(|key| *key != END_KEY) {
            assert_eq!(taken(shown, &[key]), Taken { shown, end: false }, "{key}");
        }
    }
}

#[test]
fn after_a_key_that_changes_what_is_shown_the_rest_of_the_period_s_keys_are_left_alone() {
    let shown = Shown::<1>::Program(at(0));
    let menu = Shown::<1>::Menu(Choice::Program(at(0)));
    // Two end keys with a program shown show the menu and do not end the run.
    assert_eq!(
        taken(shown, &[END_KEY, END_KEY]),
        Taken {
            shown: menu,
            end: false
        }
    );
    assert_eq!(taken(shown, &[b'a', END_KEY, S, SPACE]).shown, menu);
    // A program chosen: what follows is that program's, the end key among it.
    assert_eq!(
        taken(menu, &[SPACE, END_KEY, END_KEY]),
        Taken { shown, end: false }
    );
    assert_eq!(taken(menu, &[b'x', SPACE, S, SPACE]).shown, shown);
    // A key that moves the mark, or chooses exit, changes no more than the mark or the end,
    // and the keys after it are taken.
    assert_eq!(
        taken(menu, &[S, W, S, SPACE]),
        Taken {
            shown: Shown::Menu(Choice::Exit),
            end: true
        }
    );
    assert_eq!(taken(menu, &[END_KEY, SPACE]), Taken { shown, end: true });
    assert_eq!(
        taken(menu, &[]),
        Taken {
            shown: menu,
            end: false
        }
    );
}

/// Every value, by the page's words, apart from the code: the menu with its mark on each
/// choice, and each program.
fn every<const P: usize>() -> Vec<Shown<P>> {
    let mut all: Vec<Shown<P>> = Choice::<P>::all().map(Shown::Menu).collect();
    all.extend(ProgramAt::<P>::all().map(Shown::Program));
    all
}

#[test]
fn every_value_reads_back_as_itself_and_every_other_run_of_bytes_is_no_value() {
    assert_eq!(SHOWN_LEN, 8);
    assert_eq!(every::<1>().len(), 3);
    for value in every::<1>() {
        assert_eq!(
            Shown::<1>::decode(&value.encode()),
            Some(value),
            "{value:?}"
        );
    }
    // The menu is kind 1 and a program kind 2, then the choice's or the program's place,
    // then zeros.
    assert_eq!(Shown::<1>::START.encode(), [1, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(
        Shown::<1>::Menu(Choice::Exit).encode(),
        [1, 1, 0, 0, 0, 0, 0, 0]
    );
    assert_eq!(
        Shown::<1>::Program(at(0)).encode(),
        [2, 0, 0, 0, 0, 0, 0, 0]
    );
    let mut values = 0;
    for kind in 0..=u8::MAX {
        for place in 0..=u8::MAX {
            let form = [kind, place, 0, 0, 0, 0, 0, 0];
            let is = matches!((kind, place), (1, 0 | 1) | (2, 0));
            assert_eq!(Shown::<1>::decode(&form).is_some(), is, "{form:?}");
            values += usize::from(is);
            for at in 2..SHOWN_LEN {
                let mut rest = form;
                rest[at] = 1 << (at % 8);
                assert_eq!(Shown::<1>::decode(&rest), None, "{rest:?}");
            }
        }
    }
    assert_eq!(values, 3);
    assert_eq!(Shown::<0>::decode(&[2, 0, 0, 0, 0, 0, 0, 0]), None);
    assert_eq!(Shown::<0>::decode(&[1, 1, 0, 0, 0, 0, 0, 0]), None);
    assert_eq!(
        Shown::<0>::decode(&[1, 0, 0, 0, 0, 0, 0, 0]),
        Some(Shown::Menu(Choice::Exit))
    );
}

#[test]
fn from_the_menu_anything_may_follow_and_from_a_program_that_program_or_the_menu_marked_on_it() {
    let all = every::<2>();
    for before in &all {
        for after in &all {
            for (was, is) in [(false, false), (false, true), (true, true), (true, false)] {
                let want = match before {
                    Shown::Menu(_) => is || !was,
                    Shown::Program(place) => {
                        is == was
                            && (*after == Shown::Program(*place)
                                || *after == Shown::Menu(Choice::Program(*place)))
                    }
                };
                assert_eq!(
                    may_follow((*before, was), (*after, is)),
                    want,
                    "{before:?} {was} {after:?} {is}"
                );
            }
        }
    }
}

#[test]
fn whatever_the_keys_what_they_make_may_follow_what_was_before() {
    let mut draw: u64 = 0x9e37_79b9_7f4a_7c15;
    let keys = [W, S, SPACE, NEWLINE, RETURN, END_KEY, b'a', 0];
    for before in every::<2>() {
        for was in [false, true] {
            for _ in 0..200 {
                let mut typed = vec![];
                for _ in 0..(draw % 17) {
                    draw ^= draw << 13;
                    draw ^= draw >> 7;
                    draw ^= draw << 17;
                    typed.push(keys[usize::try_from(draw % 8).unwrap()]);
                }
                let after = taken(before, &typed);
                assert!(
                    may_follow((before, was), (after.shown, was || after.end)),
                    "{before:?} {typed:?}"
                );
            }
        }
    }
}
