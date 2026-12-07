//! Whether a user domain may be entered: the one rule, asked of a store. `protocol.md`, "One
//! period", step 7, part 4: a member is entered for step 4 only where its code and page
//! table now equal two or more of the references; `harts.md`, "Before any user piece is
//! entered": the kernel asks the same of every user piece, before every entry.
//!
//! The rule is `rules::repair::may_enter`, written there once. [`may_enter`] is the one place
//! `period` asks it: repair's kernel piece asks it here of its hart's observer, and the kernel
//! asks it here of any user domain before it enters one. [`begins`] asks it of a piece, just
//! before the piece, for whatever runs an entry with no user mode, `run_entry` and the
//! simulator: so the kernel and the simulator decide by one function whether a user piece is
//! entered. Each asks anew, and nothing keeps an answer.

use crate::held::Asked;
use crate::{read, Domain, Fault, Piece, Store};
use sos_parts::fixed::{Fixed, Kind, Owner};
use sos_rules::repair::{self as rule, MayEnter};

/// How a piece is begun, as the machine begins it, asked just before the piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum Begins {
    /// A piece of the kernel's own: run in its hart's kernel, with nothing compared.
    Runs,
    /// A user piece whose owner's code and page table each equal two or more of the
    /// references: it is entered.
    Entered,
    /// A user piece whose owner's code or page table does not: it is not entered, and its
    /// entry ends here.
    NotEntered,
}

/// How `piece` is begun now, over `store`, asked just before it and of memory as it is
/// then: a piece of the kernel's own is run, with nothing compared; a user piece is entered
/// only where [`may_enter`] answers yes of its owner, and otherwise is not. Whatever runs
/// an entry asks this before every piece, and anew each time. A stop the store meets in
/// the comparison is given back in place of an answer.
pub fn begins<S: Store>(store: &S, piece: Piece) -> Result<Begins, S::Stop> {
    // Whose code and page table the piece runs on, if it is a user piece: an observer's
    // look, and a member's step 4, on that observer's; a step on its doing's. A piece of the
    // kernel's own runs in its hart's kernel. No piece of the kernel's scope is in a
    // program's domain, whose pieces are begun by `program::program_begins`: were one, it
    // would not be entered.
    let owner = match piece.domain() {
        Domain::HartKernel(_) => return Ok(Begins::Runs),
        Domain::Program(_) => return Ok(Begins::NotEntered),
        Domain::Observer(seat) => Owner::Observer(seat),
        Domain::Step(doing) => Owner::Doing(doing),
    };
    Ok(match may_enter(store, owner)? {
        MayEnter::Yes => Begins::Entered,
        MayEnter::No => Begins::NotEntered,
    })
}

/// Whether `owner`'s code and its page table each equal two or more of the members'
/// references of it, compared where they lie by `store`: the rule's answer. A stop the store
/// meets in any comparison is given back in place of an answer, and the rule's is not used.
pub fn may_enter<S: Store>(store: &S, owner: Owner) -> Result<MayEnter, S::Stop> {
    let code = Fixed::of(owner, Kind::Code).ok_or(Fault::NoFixed)?;
    let table = Fixed::of(owner, Kind::PageTable).ok_or(Fault::NoFixed)?;
    let asked = Asked::new();
    let (code, table) = (
        read::fixed(store, code, &asked)?,
        read::fixed(store, table, &asked)?,
    );
    let may = rule::may_enter(&code.view(), &table.view());
    asked.end()?;
    Ok(may)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::plain::{Plain, Stop};
    use sos_parts::map::Name;
    use sos_parts::tables::Doing;
    use sos_types::{Hart, Seat, Third};

    /// Every owner a user domain is: each observer, and each doing's step.
    fn users() -> impl Iterator<Item = Owner> {
        Seat::ALL
            .into_iter()
            .map(Owner::Observer)
            .chain(Doing::all().map(Owner::Doing))
    }

    /// `name`'s bytes in `store` with their first byte turned by `mask`.
    fn turn(store: &mut Plain, name: Name, mask: u8) {
        let mut bytes = [0; 128];
        let held = store.read(name).unwrap();
        let bytes = &mut bytes[..held.len()];
        bytes.copy_from_slice(held);
        bytes[0] ^= mask;
        store.put(name, bytes);
    }

    /// Member `member`'s reference of `thing`.
    fn reference(member: Third, thing: Fixed) -> Name {
        Name::Reference { member, of: thing }
    }

    /// What may be entered after `change` is made to memory at boot.
    fn after(owner: Owner, change: impl FnOnce(&mut Plain)) -> Result<MayEnter, Stop> {
        let mut store = Plain::boot();
        change(&mut store);
        may_enter(&store, owner)
    }

    #[test]
    fn at_boot_every_user_domain_may_be_entered() {
        for owner in users() {
            assert_eq!(after(owner, |_| {}), Ok(MayEnter::Yes), "{owner:?}");
        }
    }

    #[test]
    fn one_reference_changed_of_its_code_or_page_table_it_may_still_be_entered() {
        for owner in users() {
            for kind in Kind::ALL {
                let thing = Fixed::of(owner, kind).unwrap();
                for member in Third::ALL {
                    let got = after(owner, |store| turn(store, reference(member, thing), 0x10));
                    assert_eq!(got, Ok(MayEnter::Yes), "{owner:?} {kind:?} {member:?}");
                }
            }
        }
    }

    #[test]
    fn two_references_changed_alike_or_apart_or_the_thing_changed_it_may_not_be_entered() {
        for owner in users() {
            for kind in Kind::ALL {
                let thing = Fixed::of(owner, kind).unwrap();
                for (one, two) in [
                    (Third::Zero, Third::One),
                    (Third::Zero, Third::Two),
                    (Third::One, Third::Two),
                ] {
                    for (mask_one, mask_two, how) in [(0x10, 0x10, "alike"), (0x10, 0x20, "apart")]
                    {
                        let got = after(owner, |store| {
                            turn(store, reference(one, thing), mask_one);
                            turn(store, reference(two, thing), mask_two);
                        });
                        assert_eq!(got, Ok(MayEnter::No), "{owner:?} {kind:?} {how}");
                    }
                }
                let got = after(owner, |store| turn(store, Name::Fixed(thing), 0x10));
                assert_eq!(got, Ok(MayEnter::No), "{owner:?} {kind:?} the thing");
                for member in Third::ALL {
                    let got = after(owner, |store| {
                        turn(store, Name::Fixed(thing), 0x10);
                        turn(store, reference(member, thing), 0x10);
                    });
                    assert_eq!(got, Ok(MayEnter::No), "{owner:?} {kind:?} with {member:?}");
                }
            }
        }
    }

    #[test]
    fn what_another_owner_holds_changes_no_answer() {
        for owner in users() {
            for other in users().filter(|other| *other != owner) {
                for kind in Kind::ALL {
                    let thing = Fixed::of(other, kind).unwrap();
                    let got = after(owner, |store| turn(store, Name::Fixed(thing), 0x10));
                    assert_eq!(got, Ok(MayEnter::Yes), "{owner:?} {other:?} {kind:?}");
                }
            }
        }
    }

    #[test]
    fn a_comparison_the_store_stops_gives_back_its_stop_and_no_answer() {
        for owner in users() {
            for kind in Kind::ALL {
                let thing = Name::Fixed(Fixed::of(owner, kind).unwrap());
                let store = Plain::boot().misreading(thing);
                assert_eq!(
                    may_enter(&store, owner),
                    Err(Stop::Place(thing)),
                    "{owner:?}"
                );
            }
        }
    }

    /// How `piece` is begun after `change` is made to memory at boot.
    fn begun(piece: Piece, change: impl FnOnce(&mut Plain)) -> Result<Begins, Stop> {
        let mut store = Plain::boot();
        change(&mut store);
        begins(&store, piece)
    }

    /// Holds `piece`, a user piece run on `owner`'s code and page table, to the comparison:
    /// as boot leaves memory it is entered; with its owner's code changed, or its page
    /// table, it is not; with any one reference of either changed it is; with any two
    /// references of either changed, alike or apart, it is not. Gives how many were held.
    fn held_to_its_references(piece: Piece, owner: Owner) -> usize {
        let mut held = 0;
        let mut hold = |change: &dyn Fn(&mut Plain), want: Begins, how: &dyn core::fmt::Debug| {
            assert_eq!(begun(piece, change), Ok(want), "{piece:?} {how:?}");
            held += 1;
        };
        hold(&|_| {}, Begins::Entered, &"as at boot");
        for kind in Kind::ALL {
            let thing = Fixed::of(owner, kind).unwrap();
            hold(
                &|store| turn(store, Name::Fixed(thing), 0x10),
                Begins::NotEntered,
                &(kind, "changed"),
            );
            for member in Third::ALL {
                hold(
                    &|store| turn(store, reference(member, thing), 0x10),
                    Begins::Entered,
                    &(kind, member, "its reference changed"),
                );
            }
            for (one, two) in [
                (Third::Zero, Third::One),
                (Third::Zero, Third::Two),
                (Third::One, Third::Two),
            ] {
                for (mask, how) in [(0x10, "alike"), (0x20, "apart")] {
                    hold(
                        &|store| {
                            turn(store, reference(one, thing), 0x10);
                            turn(store, reference(two, thing), mask);
                        },
                        Begins::NotEntered,
                        &(kind, one, two, how),
                    );
                }
            }
        }
        held
    }

    /// For each condition: as at boot, the thing changed, three references alone, three
    /// pairs alike and three apart, for code and page table.
    const CONDITIONS: usize = 1 + 2 * (1 + 3 + 3 * 2);

    #[test]
    fn a_first_look_is_entered_only_where_its_observer_s_code_and_page_table_each_equal_two_references(
    ) {
        let mut held = 0;
        for seat in Seat::ALL {
            held += held_to_its_references(Piece::FirstLook(seat), Owner::Observer(seat));
        }
        assert_eq!(held, 4 * CONDITIONS);
    }

    #[test]
    fn a_second_look_is_entered_only_where_its_observer_s_code_and_page_table_each_equal_two_references(
    ) {
        let mut held = 0;
        for seat in Seat::ALL {
            held += held_to_its_references(Piece::SecondLook(seat), Owner::Observer(seat));
        }
        assert_eq!(held, 4 * CONDITIONS);
    }

    #[test]
    fn a_step_is_entered_only_where_its_code_and_page_table_each_equal_two_references() {
        let mut held = 0;
        for doing in Doing::all() {
            held += held_to_its_references(Piece::Step(doing), Owner::Doing(doing));
        }
        assert_eq!(held, 2 * CONDITIONS);
    }

    #[test]
    fn a_member_s_step_4_is_entered_only_where_its_code_and_page_table_each_equal_two_references() {
        let mut held = 0;
        for member in Third::ALL {
            let owner = Owner::Observer(Seat::Member(member));
            held += held_to_its_references(Piece::MemberRepair(member), owner);
        }
        assert_eq!(held, 3 * CONDITIONS);
    }

    /// Every piece of the kernel's own: a doing's check and fill and its copy, and each
    /// hart's vote, record and repair slice's first piece.
    fn kernel_pieces() -> impl Iterator<Item = Piece> {
        Doing::all()
            .flat_map(|doing| [Piece::CheckAndFill(doing), Piece::Copy(doing)])
            .chain(
                Hart::ALL
                    .into_iter()
                    .flat_map(|hart| [Piece::Vote(hart), Piece::Record(hart), Piece::Repair(hart)]),
            )
    }

    #[test]
    fn a_piece_of_the_kernel_s_own_is_run_and_nothing_is_compared_whatever_any_owner_holds() {
        let mut count = 0;
        for piece in kernel_pieces() {
            let store = Plain::boot();
            assert_eq!(begins(&store, piece), Ok(Begins::Runs), "{piece:?}");
            assert_eq!(store.asked(), 0, "{piece:?}");
            for owner in users() {
                for kind in Kind::ALL {
                    let thing = Name::Fixed(Fixed::of(owner, kind).unwrap());
                    let got = begun(piece, |store| turn(store, thing, 0x10));
                    assert_eq!(got, Ok(Begins::Runs), "{piece:?} {thing:?}");
                }
            }
            count += 1;
        }
        assert_eq!(count, 2 * 2 + 4 * 3);
    }

    #[test]
    fn a_comparison_the_store_stops_before_a_user_piece_gives_back_its_stop() {
        let pieces = Seat::ALL
            .into_iter()
            .flat_map(|seat| {
                [
                    (Piece::FirstLook(seat), Owner::Observer(seat)),
                    (Piece::SecondLook(seat), Owner::Observer(seat)),
                ]
            })
            .chain(Doing::all().map(|doing| (Piece::Step(doing), Owner::Doing(doing))))
            .chain(Third::ALL.into_iter().map(|member| {
                let seat = Seat::Member(member);
                (Piece::MemberRepair(member), Owner::Observer(seat))
            }));
        for (piece, owner) in pieces {
            for kind in Kind::ALL {
                let thing = Name::Fixed(Fixed::of(owner, kind).unwrap());
                let store = Plain::boot().misreading(thing);
                assert_eq!(begins(&store, piece), Err(Stop::Place(thing)), "{piece:?}");
            }
        }
    }
}
