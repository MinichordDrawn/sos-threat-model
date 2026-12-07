//! The tests above `write`: what `put`, the store over the pages and `period`'s pieces ask
//! of the machine, seen through its double. Where each write asks for order, from `pages`
//! and from a piece; and what a store landing between the two copies of a small thing is,
//! to the store and to each piece that reads one, as `harts.md` says.

extern crate alloc;

use super::*;
use crate::pages::put;
use crate::store::{Memory, Stop};
use alloc::vec;
use sos_parts::domain::Domain;
use sos_parts::fixed::{Fixed, Kind, Owner};
use sos_parts::layout::{Layout, Paged};
use sos_parts::map::{Name, Writer};
use sos_parts::page::PAGE_TABLE_PAGES;
use sos_parts::paged::WORD_LEN;
use sos_parts::tables::{Doing, Row};
use sos_period::{
    run_entry, run_piece, schedule, Copied, Did, Filled, Looked, Period, Piece, Ran, Recorded,
    Seen, Stepped, Store, Voted,
};
use sos_types::{
    Finding, Hart, Instance, Phase, Round, Say, Seat, Side, SlotId, Third, Tick, Verdict,
};

/// What a write of `place` asks of its stretch, by `write`'s rule written out here: each
/// whole word stored, then each byte left, in rising order of address; a small thing asks
/// for order after each store, a large one once, after its last.
fn write_of(place: Place, large: bool) -> Vec<Asked> {
    let (start, end) = place.span();
    let words = (end - start) / WORD_LEN;
    let stores = (0..words)
        .map(|n| Asked::Store(start + n * WORD_LEN, WORD_LEN))
        .chain((start + words * WORD_LEN..end).map(|at| Asked::Store(at, 1)));
    let mut asked = Vec::new();
    for store in stores {
        asked.push(store);
        if !large {
            asked.push(Asked::Order);
        }
    }
    if large {
        asked.push(Asked::Order);
    }
    asked
}

/// Every stretch but `stretch`.
fn others(stretch: Stretch) -> impl Iterator<Item = Stretch> {
    Stretch::ALL
        .into_iter()
        .filter(move |other| *other != stretch)
}

#[test]
fn put_asks_for_order_after_every_store_of_a_small_thing_and_once_after_a_large_one() {
    let mut logged = Logged::of(&Kept::filled(0));
    // Whether each place is large is said here from the name, apart from `Place::thing`:
    // a real thing and a reference of one, and a page of a page table.
    let tables = Domain::all().flat_map(|domain| {
        (0..PAGE_TABLE_PAGES).map(move |nth| (Place::of_table(domain, nth).unwrap(), true))
    });
    let places = Name::all()
        .map(|name| (Place::of(name), name.real().is_some()))
        .chain(tables);
    let (mut small, mut large) = (0, 0);
    for (place, is_large) in places {
        logged.forget();
        put(&mut logged, place, &vec![0x5A; place.length()]).unwrap();
        let stretch = place.stretch().unwrap();
        assert_eq!(
            logged.double(stretch).asked(),
            write_of(place, is_large),
            "{place:?}"
        );
        for other in others(stretch) {
            assert_eq!(logged.double(other).asked(), vec![], "{place:?}");
        }
        if is_large {
            large += 1;
        } else {
            small += 1;
        }
    }
    assert!(small > 0 && large > 0);
}

#[test]
fn a_store_between_the_two_copies_of_a_small_thing_is_a_thing_not_there_to_the_store() {
    let mut logged = Logged::of(&Kept::filled(0));
    let mut tried = 0;
    let copied_twice =
        Name::all().filter(|name| name.real().is_none() && Paged::length(*name) != WORD_LEN);
    for name in copied_twice {
        let place = Place::of(name);
        let mut into = vec![0; place.length()];
        let seen = Memory::without_device(&mut logged).twice(name, &mut into);
        assert_eq!(seen, Ok(Seen::There), "{name:?}");
        // Every byte is zero: a store of another writer turns the first over.
        logged.between_copies(place, &[0xFF]);
        let seen = Memory::without_device(&mut logged).twice(name, &mut into);
        assert_eq!(seen, Ok(Seen::NotThere), "{name:?}");
        tried += 1;
    }
    assert!(tried > 0);
}

/// Memory booted, then run by `period` alone through period 1 whole and through every entry
/// of period 2 whose phase is before `phase`.
fn at(phase: Phase) -> Kept {
    let mut kept = Kept::booted();
    for period in 1..=2 {
        let now = Period::new(Tick::new(period)).unwrap();
        for entry in schedule().filter(|entry| period == 1 || entry.phase() < phase) {
            run_entry(&mut Memory::without_device(&mut kept), now, entry).unwrap();
        }
    }
    kept
}

/// Runs `piece` in period 2 over `pages`, and holds it to not being stopped.
fn run(pages: &mut dyn Pages, piece: Piece) -> Did {
    let ran: Ran<Stop> = run_piece(
        &mut Memory::without_device(pages),
        Period::new(Tick::new(2)).unwrap(),
        piece,
    );
    assert!(
        !matches!(ran.end, sos_period::End::Stopped(_)),
        "{piece:?}: {ran:?}"
    );
    ran.did
}

/// `kept` over the double, with a store of another writer that turns over the first byte
/// of `name` landing between the two copies of it the piece makes.
fn changed_between_copies(kept: &Kept, name: Name) -> Logged {
    let logged = Logged::of(kept);
    logged.between_copies(Place::of(name), &[kept.name(name)[0] ^ 0xFF]);
    logged
}

/// Side A's doing of the first part.
fn side_a() -> Doing {
    Doing::new(Row::all().next().unwrap(), Side::A)
}

/// Slot `slot` of `instance` of the first part: its label and its bytes.
fn slot(instance: Instance, slot: SlotId) -> [Name; 2] {
    let row = Row::all().next().unwrap();
    [
        Name::Label {
            row,
            instance,
            slot,
        },
        Name::Bytes {
            row,
            instance,
            slot,
        },
    ]
}

#[test]
fn an_answer_changed_between_its_two_copies_is_absent_its_hart_has_no_permit_and_votes_no() {
    let hart = side_a().hart();
    let answer = Name::First {
        by: Seat::Coordinator,
        copy: hart,
    };
    let work = at(Phase::Work);
    let fill = Piece::CheckAndFill(side_a());
    let permit = |did| {
        matches!(
            did,
            Did::CheckAndFill(Filled {
                permit: Some(true),
                ..
            })
        )
    };
    assert!(permit(run(&mut Logged::of(&work), fill)));
    assert_eq!(
        run(&mut changed_between_copies(&work, answer), fill),
        Did::CheckAndFill(Filled {
            permit: Some(false),
            enters: None
        })
    );
    let vote = at(Phase::Vote);
    let said = |did| match did {
        Did::Vote(Voted { vote }) => vote.map(|vote| vote.say()),
        _ => None,
    };
    let yes = said(run(&mut Logged::of(&vote), Piece::Vote(hart))).unwrap();
    assert_eq!(
        yes,
        Say::Yes {
            round: Round::new(1)
        }
    );
    let no = said(run(
        &mut changed_between_copies(&vote, answer),
        Piece::Vote(hart),
    ))
    .unwrap();
    assert_eq!(no, Say::No);
}

#[test]
fn a_vote_changed_between_its_two_copies_is_absent_and_nothing_is_recorded() {
    let record = at(Phase::Record);
    let vote = Name::Vote {
        by: Hart::H0,
        copy: Hart::H2,
    };
    assert_eq!(
        run(&mut Logged::of(&record), Piece::Record(Hart::H2)),
        Did::Record(Recorded {
            set: Some(Round::new(2))
        })
    );
    let mut changed = changed_between_copies(&record, vote);
    assert_eq!(
        run(&mut changed, Piece::Record(Hart::H2)),
        Did::Record(Recorded { set: None })
    );
    assert_eq!(changed.writes(Stretch::STORED), vec![]);
}

#[test]
fn a_look_whose_last_answer_changed_between_its_two_copies_is_made_again() {
    let mut looked = at(Phase::FirstLook);
    let look = Piece::FirstLook(Seat::Coordinator);
    run(&mut looked, look);
    // Made whole in this period: begun again, it reads its last answer and does nothing.
    let mut again = Logged::of(&looked);
    assert_eq!(run(&mut again, look), Did::Look(Looked { verdict: None }));
    assert_eq!(again.writes(Stretch::STORED), vec![]);
    let last = Name::First {
        by: Seat::Coordinator,
        copy: Hart::H3,
    };
    let mut changed = changed_between_copies(&looked, last);
    assert!(matches!(
        run(&mut changed, look),
        Did::Look(Looked { verdict: Some(_) })
    ));
    assert_ne!(changed.writes(Stretch::STORED), vec![]);
}

#[test]
fn a_slot_changed_between_its_two_copies_holds_no_round_so_the_fill_does_not_enter_and_a_member_finds_it_missing(
) {
    let work = at(Phase::Work);
    let fill = Piece::CheckAndFill(side_a());
    let [label, _] = slot(Instance::Side(Side::A), SlotId::One);
    assert_eq!(
        run(&mut Logged::of(&work), fill),
        Did::CheckAndFill(Filled {
            permit: Some(true),
            enters: Some(true)
        })
    );
    assert_eq!(
        run(&mut changed_between_copies(&work, label), fill),
        Did::CheckAndFill(Filled {
            permit: Some(true),
            enters: Some(false)
        })
    );
    // A member copies side A's result into its own slot before its second look: from a
    // source not there it copies nothing, and finds the result missing.
    let second = at(Phase::SecondLook);
    let look = Piece::SecondLook(Seat::Member(Third::One));
    let verdict = |did| match did {
        Did::Look(Looked { verdict }) => verdict,
        _ => None,
    };
    assert!(matches!(
        verdict(run(&mut Logged::of(&second), look)).unwrap(),
        Verdict::Clear { .. }
    ));
    let [label, _] = slot(Instance::Side(Side::A), SlotId::Zero);
    let mut changed = changed_between_copies(&second, label);
    let row = Row::all().next().unwrap();
    assert_eq!(
        verdict(run(&mut changed, look)),
        Some(Verdict::Found(Finding::ResultMissing(
            row.part_row().step(),
            Side::A
        )))
    );
    let own = slot(Instance::Member(Third::One), SlotId::Zero);
    let written: Vec<Asked> = changed.writes(Stretch::STORED);
    for name in own {
        let (start, end) = Place::of(name).span();
        assert!(
            written
                .iter()
                .all(|asked| !matches!(asked, Asked::Store(at, _) if (start..end).contains(at))),
            "{name:?}"
        );
    }
}

#[test]
fn a_stage_changed_between_its_two_copies_is_a_result_missing_the_step_writes_nothing_and_the_copy_copies_nothing(
) {
    let doing = side_a();
    let stage = Name::Stage(doing);
    let mut filled = at(Phase::Work);
    run(&mut filled, Piece::CheckAndFill(doing));
    let step = Piece::Step(doing);
    assert_eq!(
        run(&mut Logged::of(&filled), step),
        Did::Step(Stepped {
            labelled: Some(true),
            wrote: true
        })
    );
    let mut changed = changed_between_copies(&filled, stage);
    assert_eq!(
        run(&mut changed, step),
        Did::Step(Stepped {
            labelled: Some(true),
            wrote: false
        })
    );
    assert_eq!(changed.writes(Stretch::STORED), vec![]);

    let mut stepped = filled;
    run(&mut stepped, step);
    let copy = Piece::Copy(doing);
    let copies = Did::Copy(Copied {
        permit: Some(true),
        copies: Some(true),
    });
    let mut whole = Logged::of(&stepped);
    assert_eq!(run(&mut whole, copy), copies);
    assert_ne!(whole.writes(Stretch::STORED), vec![]);
    let mut changed = changed_between_copies(&stepped, stage);
    assert_eq!(run(&mut changed, copy), copies);
    assert_eq!(changed.writes(Stretch::STORED), vec![]);
}

#[test]
fn a_piece_s_writes_ask_for_order_after_every_store_of_a_small_thing_and_once_after_a_large_one() {
    // A vote: four copies of a small thing, in the order H0, H1, H2, H3.
    let mut logged = Logged::of(&at(Phase::Vote));
    run(&mut logged, Piece::Vote(Hart::H1));
    let want: Vec<Asked> = Hart::ALL
        .into_iter()
        .flat_map(|copy| write_of(Place::of(Name::Vote { by: Hart::H1, copy }), false))
        .collect();
    assert_eq!(logged.writes(Stretch::STORED), want);
    for other in others(Stretch::STORED) {
        assert_eq!(logged.writes(other), vec![], "{other:?}");
    }

    // A repair slice copying its observer's code back from a reference: a large thing,
    // copied whole where both lie, the code in its hart's block (`records/briefs/80`) and
    // the reference in block 1.
    let hart = Hart::H1;
    let code = Name::Fixed(Fixed::of(Owner::Observer(hart.seat()), Kind::Code).unwrap());
    assert!(code.written_by(Phase::Repair, Writer::Kernel(hart)));
    let mut spoiled = at(Phase::Repair);
    spoiled.edit(code, |bytes| bytes[0] ^= 0xFF);
    let mut logged = Logged::of(&spoiled);
    run(&mut logged, Piece::Repair(hart));
    let hart_s = Stretch::of(sos_parts::block::Block::Kernel(hart)).unwrap();
    assert_eq!(logged.writes(hart_s), write_of(Place::of(code), true));
    for other in others(hart_s) {
        assert_eq!(logged.writes(other), vec![], "{other:?}");
    }
}
