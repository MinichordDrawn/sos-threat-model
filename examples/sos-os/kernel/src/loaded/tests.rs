//! The tests of what boot and a begun kernel find in the pages: each program's code, looked
//! at where it lies, and the values made only where all are there.
//! Every image start, every number and every line is written out here, not taken from the
//! code under test.

extern crate alloc;

use super::*;
use alloc::vec::Vec;
use sos_pages::apart::Apart;
use sos_pages::fake::Fake;
use sos_pages::pages::{Key, Lying};
use sos_parts::domain::Domain;
use sos_parts::program::{Name as ProgramName, Piece};
use sos_parts::real::Real;
use sos_types::{Seat, Third};

/// The first word of a program's image as built: `_start`'s first two instructions,
/// `auipc sp` and `addi sp`, as brief 22 decoded them.
const IMAGE_START: [u8; 8] = [0x17, 0x51, 0x01, 0x00, 0x13, 0x01, 0x01, 0x00];

/// A first half-word whose low byte is zero and which is an instruction all the same: the
/// compressed `c.lw s0, 0(s0)`, 0x4000, as its two bytes lie in memory.
const LOW_BYTE_ZERO: [u8; 8] = [0x00, 0x40, 0, 0, 0, 0, 0, 0];

/// Every user domain, written out from `protocol.md`, "Who is where", and `programs.md`, "A
/// program", in the order of the user domains entered: the coordinator, the three members,
/// side A's step and side B's, then the program's step, its coordinator and its three
/// members.
fn users() -> Vec<User> {
    let mut users: Vec<User> = Seat::ALL.into_iter().map(User::Observer).collect();
    users.extend(
        Domain::users()
            .skip(4)
            .map(|domain| User::of(domain).unwrap()),
    );
    users.push(User::Program(Piece::Step));
    users.extend(Seat::ALL.map(|seat| User::Program(Piece::Observer(seat))));
    users
}

/// Pages in which every user domain's code begins with `start`, and a byte past its first
/// page is not zero, which is not looked at; but the code of each of `without` is zeros.
fn with_code(start: [u8; 8], without: &[User]) -> Fake {
    let mut pages = Fake::filled(0);
    for user in users() {
        let start = if without.contains(&user) {
            [0; 8]
        } else {
            start
        };
        let laid = |bytes: &mut [u8]| {
            bytes[..8].copy_from_slice(&start);
            bytes[4096] = 0xEE;
        };
        match user {
            User::Program(piece) => {
                let code = piece
                    .fixed()
                    .find(|fixed| fixed.kind() == Kind::Code)
                    .unwrap();
                pages.program_edit(ProgramName::Fixed(code), laid);
            }
            User::Observer(_) | User::Step(_) => {
                let code = Real::all()
                    .find(|real| {
                        real.domain() == user.domain() && real.fixed().kind() == Kind::Code
                    })
                    .unwrap();
                pages.edit(Name::Fixed(code.fixed()), laid);
            }
        }
    }
    pages
}

/// Memory with no place at all: every read refused, as a view that gives a place no address.
struct Nowhere;

impl Pages for Nowhere {
    fn read(&self, _: Place) -> Option<Lying<'_>> {
        None
    }

    fn place(&mut self, _: Place, _: Key) -> Option<Lying<'_>> {
        None
    }

    fn pair(&mut self, _: Apart, _: Key) -> Option<(Lying<'_>, Lying<'_>)> {
        None
    }
}

/// The user domain `why` names, and why, if it is a program not in its pages.
fn program_not_laid(why: Why) -> Option<(User, Absent)> {
    match why {
        Why::ProgramNotLaid { user, absent } => Some((user, absent)),
        _ => None,
    }
}

#[test]
fn a_program_s_code_of_zeros_is_no_image_and_any_first_half_word_not_zero_is_one() {
    for user in users() {
        assert_eq!(program(&with_code([0; 8], &[]), user), Err(Absent::NoImage));
        assert_eq!(program(&with_code(IMAGE_START, &[]), user), Ok(()));
        // Either byte of the first half-word, alone, is an instruction's.
        for at in 0..2 {
            let mut first = [0; 8];
            first[at] = 1;
            assert_eq!(program(&with_code(first, &[]), user), Ok(()), "{at}");
        }
        assert_eq!(program(&with_code(LOW_BYTE_ZERO, &[]), user), Ok(()));
        // A byte past the first half-word is not looked at.
        let mut spoilt = IMAGE_START;
        spoilt[..2].fill(0);
        assert_eq!(program(&with_code(spoilt, &[]), user), Err(Absent::NoImage));
        assert_eq!(program(&Nowhere, user), Err(Absent::Unread), "{user:?}");
    }
}

/// `records/briefs/135`, decided 4: boot's look at the programs in their pages covers all
/// eleven, the program's five among them.
#[test]
fn boot_s_look_gives_its_value_only_where_all_eleven_programs_are_in_their_pages() {
    assert!(programs(&with_code(IMAGE_START, &[])).is_ok());
    let all = users();
    assert_eq!(all.len(), 11);
    for (k, one) in all.iter().enumerate() {
        let why = programs(&with_code(IMAGE_START, &[*one])).err().unwrap();
        assert_eq!(program_not_laid(why), Some((*one, Absent::NoImage)), "{k}");
        // With every program from this one on missing, the first of them is named.
        let why = programs(&with_code(IMAGE_START, &all[k..])).err().unwrap();
        assert_eq!(program_not_laid(why), Some((*one, Absent::NoImage)), "{k}");
    }
    let why = programs(&Nowhere).err().unwrap();
    assert_eq!(program_not_laid(why), Some((all[0], Absent::Unread)));
}

/// The user domains each hart enters, written out from `protocol.md`, "Who is where", the
/// step table for the counter and `programs.md`, "The bare ring": H0 carries the
/// coordinator, does side A's step and enters the program's coordinator; H1 carries member 0
/// and enters the program's member 0; H2 carries member 1, does side B's step and enters the
/// program's step and its member 1; H3 carries member 2 and enters the program's member 2.
fn entered_written_out(hart: Hart) -> Vec<User> {
    let all = users();
    let at = |places: &[usize]| places.iter().map(|k| all[*k]).collect();
    match hart {
        Hart::H0 => at(&[0, 4, 7]),
        Hart::H1 => at(&[1, 8]),
        Hart::H2 => at(&[2, 5, 6, 9]),
        Hart::H3 => at(&[3, 10]),
    }
}

#[test]
fn each_hart_enters_the_programs_of_the_observer_it_carries_and_the_steps_it_does() {
    for hart in Hart::ALL {
        assert_eq!(
            entered_by(hart),
            entered_written_out(hart).len(),
            "{hart:?}"
        );
    }
    assert_eq!(Hart::ALL.map(entered_by).iter().sum::<usize>(), 11);
    assert_eq!(users()[1], User::Observer(Seat::Member(Third::Zero)));
}

#[test]
fn a_begun_kernel_goes_on_only_where_every_program_its_hart_enters_is_in_its_pages() {
    for hart in Hart::ALL {
        assert!(
            entered(&with_code(IMAGE_START, &[]), hart).is_ok(),
            "{hart:?}"
        );
        for user in users() {
            let pages = with_code(IMAGE_START, &[user]);
            let found = entered(&pages, hart);
            if entered_written_out(hart).contains(&user) {
                let why = found.err().unwrap();
                assert_eq!(
                    program_not_laid(why),
                    Some((user, Absent::NoImage)),
                    "{hart:?}"
                );
            } else {
                // A program it does not enter is not looked at.
                assert!(found.is_ok(), "{hart:?} {user:?}");
            }
        }
        let why = entered(&Nowhere, hart).err().unwrap();
        let first = entered_written_out(hart)[0];
        assert_eq!(program_not_laid(why), Some((first, Absent::Unread)));
    }
}

#[test]
fn a_begun_kernel_s_value_says_how_many_programs_its_hart_enters() {
    for hart in Hart::ALL {
        let entered = entered(&with_code(IMAGE_START, &[]), hart).ok().unwrap();
        assert_eq!(entered.hart(), hart);
        assert_eq!(
            entered.programs(),
            entered_written_out(hart).len(),
            "{hart:?}"
        );
    }
}
