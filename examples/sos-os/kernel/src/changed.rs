//! Changes made by hand to a user domain's code, its page table at each level, and their
//! references, over the tests' own double of the pages as boot leaves them: for the tests of
//! the comparison before every entry, written once for the comparison's own tests and the
//! order's. Built for the tests alone.

use crate::boot::fill;
use crate::description::where_1280_mib_puts_it;
use crate::mode::User;
use crate::references::copy;
use crate::table::build;
use sos_pages::fake::Fake;
use sos_pages::place::Place;
use sos_parts::address::{Region, ENTRY_LEN};
use sos_parts::domain::Domain;
use sos_parts::fixed::{Fixed, Kind, Owner};
use sos_parts::map::Name;
use sos_parts::page::{Holds, Page, PAGE_LEN, PAGE_TABLE_PAGES};
use sos_parts::page_table::{PageTable, ROOT};
use sos_types::Third;

/// Memory as boot leaves it: every name filled, every table built and every real thing
/// copied to each member's reference of it.
pub fn booted() -> Fake {
    let mut pages = Fake::filled(0xEE);
    let filled = fill(&mut pages, where_1280_mib_puts_it().unwrap()).unwrap();
    let built = build(&mut pages, filled).unwrap();
    copy(&mut pages, crate::held::as_built(built)).unwrap();
    pages
}

/// Every user domain.
pub fn users() -> impl Iterator<Item = User> {
    Domain::users().map(|domain| User::of(domain).unwrap())
}

/// The owner of `user`'s code and page table, written out here: a user domain of the
/// kernel's scope's, which [`users`] gives.
pub fn owner(user: User) -> Owner {
    match user {
        User::Observer(seat) => Owner::Observer(seat),
        User::Step(doing) => Owner::Doing(doing),
        User::Program(piece) => unreachable!("{piece:?} has no owner of the kernel's scope"),
    }
}

/// The page of `domain`'s table that the entry `word` points at.
fn pointed_at(domain: Domain, word: u64) -> usize {
    let address = usize::try_from((word >> 10) << 12).unwrap();
    (0..PAGE_TABLE_PAGES)
        .find(|nth| {
            let page = Page::of(Holds::PageTable { domain, nth: *nth }).unwrap();
            page.machine_address() == address
        })
        .unwrap()
}

/// The first entry of page `nth` of `domain`'s table that is not zero.
fn first_held(domain: Domain, nth: usize) -> usize {
    let words = PageTable::of(domain).unwrap().page(nth).unwrap();
    words.iter().position(|word| *word != 0).unwrap()
}

/// A byte of `user`'s page table at each level, as an offset into the whole table: the
/// low byte of the entry of its first table for its own region, of the first entry of the
/// middle table that entry points at, and of the first entry of the last-level table that
/// one points at.
pub fn levels(user: User) -> [(&'static str, usize); 3] {
    let domain = user.domain();
    let table = PageTable::of(domain).unwrap();
    let own = Region::Own.entry();
    let middle = pointed_at(domain, table.page(ROOT).unwrap()[own]);
    let at_middle = first_held(domain, middle);
    let last = pointed_at(domain, table.page(middle).unwrap()[at_middle]);
    let at_last = first_held(domain, last);
    [
        ("first table", ROOT * PAGE_LEN + own * ENTRY_LEN),
        ("middle table", middle * PAGE_LEN + at_middle * ENTRY_LEN),
        ("last-level table", last * PAGE_LEN + at_last * ENTRY_LEN),
    ]
}

/// Every byte tried of `user`'s things: the first and last of its code, and one of its page
/// table at each level.
pub fn places(user: User) -> impl Iterator<Item = (Fixed, &'static str, usize)> {
    let code = Fixed::of(owner(user), Kind::Code).unwrap();
    let table = Fixed::of(owner(user), Kind::PageTable).unwrap();
    let last = Place::of(Name::Fixed(code)).length() - 1;
    [
        (code, "code, first byte", 0),
        (code, "code, last byte", last),
    ]
    .into_iter()
    .chain(levels(user).map(|(level, at)| (table, level, at)))
}

/// A change made by hand to a thing or its references.
#[derive(Clone, Copy, Debug)]
pub enum Change {
    /// Nothing changed.
    None,
    /// One member's reference.
    One(Third),
    /// Two members' references, the same byte the same way.
    TwoAlike(Third, Third),
    /// Two members' references, the same byte two ways.
    TwoApart(Third, Third),
    /// The thing itself.
    Thing,
    /// The thing and one member's reference, alike.
    ThingAndOne(Third),
}

/// Every change tried: fourteen.
pub fn changes() -> impl Iterator<Item = Change> {
    let pairs = [
        (Third::Zero, Third::One),
        (Third::Zero, Third::Two),
        (Third::One, Third::Two),
    ];
    [Change::None, Change::Thing]
        .into_iter()
        .chain(Third::ALL.map(Change::One))
        .chain(pairs.map(|(a, b)| Change::TwoAlike(a, b)))
        .chain(pairs.map(|(a, b)| Change::TwoApart(a, b)))
        .chain(Third::ALL.map(Change::ThingAndOne))
}

/// The names `change` turns a byte of, of `thing`, and the mask each is turned by.
fn turned(thing: Fixed, change: Change) -> impl Iterator<Item = (Name, u8)> {
    let reference = |member| Name::Reference { member, of: thing };
    let list: [Option<(Name, u8)>; 2] = match change {
        Change::None => [None, None],
        Change::One(m) => [Some((reference(m), 0x10)), None],
        Change::TwoAlike(a, b) => [Some((reference(a), 0x10)), Some((reference(b), 0x10))],
        Change::TwoApart(a, b) => [Some((reference(a), 0x10)), Some((reference(b), 0x20))],
        Change::Thing => [Some((Name::Fixed(thing), 0x10)), None],
        Change::ThingAndOne(m) => [Some((Name::Fixed(thing), 0x10)), Some((reference(m), 0x10))],
    };
    list.into_iter().flatten()
}

/// Whether the thing still equals two or more of its references after `change`, written
/// out here: with none or one reference changed it does, and with anything else it does
/// not.
pub fn still_agreed(change: Change) -> bool {
    matches!(change, Change::None | Change::One(_))
}

/// Turns the byte at `at` of each name `change` names, by its mask: twice puts it back.
pub fn turn(pages: &mut Fake, thing: Fixed, change: Change, at: usize) {
    for (name, mask) in turned(thing, change) {
        pages.edit(name, |bytes| bytes[at] ^= mask);
    }
}
