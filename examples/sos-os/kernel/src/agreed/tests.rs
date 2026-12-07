//! Tests of the comparison with the references, over the tests' own double of the pages as
//! boot leaves them: every user domain, its code and its page table at each level, with one
//! reference changed, two changed alike, two changed apart, the thing changed, and the
//! thing and one reference changed alike.

use super::*;
use crate::changed::{booted, changes, levels, owner, places, still_agreed, turn, users, Change};
use crate::first_table::Enters;
use crate::routine::Own;
use crate::way_in::Registers;
use sos_pages::store::Memory;
use sos_parts::page::PAGE_LEN;
use sos_parts::page_table::ROOT;

/// The user an agreement is for, or what it came to otherwise.
fn agreed_for(agreement: Agreement<sos_pages::store::Stop>) -> Result<User, &'static str> {
    match agreement {
        Agreement::Agreed(agreed) => Ok(agreed.user()),
        Agreement::Refused => Err("refused"),
        Agreement::NoWayIn => Err("no way in"),
        Agreement::Stopped(_) => Err("stopped"),
    }
}

/// `user`, as the kernel of the hart that enters it holds it.
fn enters(user: User) -> Enters {
    let own = Own::of(user.domain().entered_by().unwrap()).unwrap();
    Enters::of(&own, user).unwrap()
}

#[test]
fn an_agreement_keeps_the_domain_as_the_kernel_of_the_hart_that_enters_it_holds_it() {
    let mut pages = booted();
    for user in users() {
        let kept = match compared(&Memory::without_device(&mut pages), &enters(user)) {
            Agreement::Agreed(agreed) => Some(agreed.enters()),
            Agreement::Refused | Agreement::NoWayIn | Agreement::Stopped(_) => None,
        };
        assert_eq!(kept, Some(enters(user)), "{user:?}");
    }
}

#[test]
fn as_boot_leaves_them_every_user_domain_agrees_with_its_references_and_carries_its_registers() {
    let mut pages = booted();
    for user in users() {
        let got = match compared(&Memory::without_device(&mut pages), &enters(user)) {
            Agreement::Agreed(agreed) => Some((agreed.user(), agreed.registers())),
            Agreement::Refused | Agreement::NoWayIn | Agreement::Stopped(_) => None,
        };
        assert_eq!(got, Some((user, Registers::of(user).unwrap())), "{user:?}");
    }
}

#[test]
fn a_change_to_its_code_or_any_level_of_its_page_table_is_held_to_two_or_more_references() {
    let mut pages = booted();
    let mut tried = 0;
    for user in users() {
        for (thing, place, at) in places(user) {
            for change in changes() {
                turn(&mut pages, thing, change, at);
                let got = agreed_for(compared(&Memory::without_device(&mut pages), &enters(user)));
                turn(&mut pages, thing, change, at);
                let want = if still_agreed(change) {
                    Ok(user)
                } else {
                    Err("refused")
                };
                assert_eq!(got, want, "{user:?} {place} {change:?}");
                tried += 1;
            }
        }
    }
    // Six user domains, five bytes each, fourteen changes each.
    assert_eq!(tried, 6 * 5 * 14);
    assert!(pages == booted(), "every change was put back");
}

#[test]
fn a_change_to_another_domain_s_things_changes_no_domain_s_answer() {
    let mut pages = booted();
    for changed in users() {
        for (thing, place, at) in places(changed) {
            turn(&mut pages, thing, Change::Thing, at);
            for user in users().filter(|user| *user != changed) {
                let got = agreed_for(compared(&Memory::without_device(&mut pages), &enters(user)));
                assert_eq!(got, Ok(user), "{changed:?} {place} {user:?}");
            }
            turn(&mut pages, thing, Change::Thing, at);
        }
    }
}

#[test]
fn a_user_domain_s_code_and_page_table_are_its_owner_s() {
    for user in users() {
        assert_eq!(user.owner(), Some(owner(user)), "{user:?}");
    }
}

/// The program's five pieces as user domains, in the order of its pieces.
fn program_users() -> impl Iterator<Item = User> {
    sos_parts::program::Piece::ALL
        .map(User::Program)
        .into_iter()
}

/// `records/briefs/135`, decided 4: a piece of the program's is compared with the OS
/// members' references before it is entered, by `period::program`'s own check. As boot
/// leaves them, each of the five agrees, as the kernel of the hart that enters it holds it,
/// and carries the registers to enter its own domain.
#[test]
fn as_boot_leaves_them_every_piece_of_the_program_agrees_with_the_os_members_references() {
    let mut pages = booted();
    let mut agreed = 0;
    for user in program_users() {
        let got = match compared(&Memory::without_device(&mut pages), &enters(user)) {
            Agreement::Agreed(agreed) => Some((agreed.user(), agreed.registers())),
            Agreement::Refused | Agreement::NoWayIn | Agreement::Stopped(_) => None,
        };
        assert_eq!(got, Some((user, Registers::of(user).unwrap())), "{user:?}");
        agreed += 1;
    }
    assert_eq!(agreed, 5);
}

/// A byte of a program's piece's code or page table changed, alone or with one OS
/// member's reference of it alike, is refused; one reference changed alone still agrees,
/// the thing equal to the other two. Every other piece of the program still agrees.
#[test]
fn a_change_to_a_program_s_piece_is_held_to_two_or_more_of_the_os_members_references() {
    use sos_parts::program::Name as ProgramName;
    let mut pages = booted();
    let mut tried = 0;
    for user in program_users() {
        let User::Program(piece) = user else {
            unreachable!()
        };
        for fixed in piece.fixed() {
            let thing = ProgramName::Fixed(fixed);
            let one = ProgramName::Reference {
                member: sos_types::Third::One,
                of: fixed,
            };
            for (changed, want) in [
                (&[thing][..], Err("refused")),
                (&[one][..], Ok(user)),
                (&[thing, one][..], Err("refused")),
            ] {
                for name in changed {
                    pages.program_edit(*name, |held| held[3] ^= 0x10);
                }
                let got = agreed_for(compared(&Memory::without_device(&mut pages), &enters(user)));
                assert_eq!(got, want, "{user:?} {changed:?}");
                for other in program_users().filter(|other| *other != user) {
                    let got = agreed_for(compared(
                        &Memory::without_device(&mut pages),
                        &enters(other),
                    ));
                    assert_eq!(got, Ok(other), "{other:?} beside {changed:?}");
                }
                for name in changed {
                    pages.program_edit(*name, |held| held[3] ^= 0x10);
                }
                tried += 1;
            }
        }
    }
    assert_eq!(tried, 5 * 2 * 3);
    assert!(pages == booted(), "every change was put back");
}

#[test]
fn the_levels_tried_are_three_pages_of_the_table() {
    for user in users() {
        let pages = levels(user).map(|(_, at)| at / PAGE_LEN);
        assert_eq!(pages[0], ROOT, "{user:?}");
        assert!(pages[0] != pages[1] && pages[1] != pages[2] && pages[0] != pages[2]);
    }
}
