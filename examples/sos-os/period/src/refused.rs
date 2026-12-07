//! Tests that an entry run with no user mode asks, just before every user piece, how it is
//! begun, and ends where one may not be entered, as the machine ends it. `protocol.md`,
//! "One period": before any user piece is entered its owner's code and page table must
//! equal two or more of the references, and if not, what the piece would have written is
//! missing; `harts.md`, "Before any user piece is entered"; `kernel/src/order.rs`, where a
//! domain refused enters nothing and its hart waits for the edge.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    extern crate alloc;

    use crate::plain::{at, now, Asked, Plain, Stop};
    use crate::{
        begins, run_entry, run_piece, schedule, Begins, Copying, End, Entry, Piece, Seen, Store,
        Writing,
    };
    use alloc::vec::Vec;
    use core::cell::RefCell;
    use sos_parts::fixed::{Fixed, Kind, Owner};
    use sos_parts::map::{Name, Writer};
    use sos_parts::tables::Doing;
    use sos_types::{Phase, Seat, Third};

    /// The period the entries run in: the second, round 1 held.
    const PERIOD: u64 = 2;

    /// `name`'s bytes in `store` with their first byte turned by `mask`.
    fn turn(store: &mut Plain, name: Name, mask: u8) {
        let mut bytes = [0; 128];
        let held = store.read(name).unwrap();
        let bytes = &mut bytes[..held.len()];
        bytes.copy_from_slice(held);
        bytes[0] ^= mask;
        store.put(name, bytes);
    }

    /// `owner`'s thing of `kind`.
    fn thing(owner: Owner, kind: Kind) -> Name {
        Name::Fixed(Fixed::of(owner, kind).unwrap())
    }

    /// Member `member`'s reference of `owner`'s thing of `kind`.
    fn reference(member: Third, owner: Owner, kind: Kind) -> Name {
        Name::Reference {
            member,
            of: Fixed::of(owner, kind).unwrap(),
        }
    }

    /// A store at `phase` of period 2 with `owner`'s thing of `kind` changed, or with one
    /// reference of it changed, as `which` says.
    fn changed(phase: Phase, owner: Owner, kind: Kind, which: Which) -> Plain {
        let mut store = at(PERIOD - 1, phase);
        match which {
            Which::Thing => turn(&mut store, thing(owner, kind), 0x10),
            Which::OneReference(member) => turn(&mut store, reference(member, owner, kind), 0x10),
        }
        store.refusing_after(None)
    }

    /// What is changed: the thing itself, or one member's reference of it.
    #[derive(Clone, Copy, Debug)]
    enum Which {
        Thing,
        OneReference(Third),
    }

    /// Every change tried, with whether the user piece is entered after it.
    fn changes() -> impl Iterator<Item = (Kind, Which, bool)> {
        Kind::ALL.into_iter().flat_map(|kind| {
            core::iter::once((kind, Which::Thing, false)).chain(
                Third::ALL
                    .into_iter()
                    .map(move |member| (kind, Which::OneReference(member), true)),
            )
        })
    }

    /// Who wrote, in order, over `store`'s writes.
    fn writers(store: &Plain) -> Vec<Writer> {
        store.writes().map(|(by, _)| by).collect()
    }

    #[test]
    fn an_observer_whose_code_or_page_table_differs_from_two_references_writes_nothing_at_either_look(
    ) {
        let mut count = 0;
        for seat in Seat::ALL {
            for (phase, entry) in [
                (Phase::FirstLook, Entry::FirstLook(seat)),
                (Phase::SecondLook, Entry::SecondLook(seat)),
            ] {
                for (kind, which, entered) in changes() {
                    let mut store = changed(phase, Owner::Observer(seat), kind, which);
                    assert_eq!(run_entry(&mut store, now(PERIOD), entry), Ok(()));
                    let wrote = writers(&store);
                    if entered {
                        assert!(!wrote.is_empty(), "{seat:?} {kind:?} {which:?}");
                        assert!(wrote.iter().all(|by| *by == Writer::Observer(seat)));
                    } else {
                        assert_eq!(wrote, [], "{seat:?} {kind:?} {which:?}");
                    }
                    count += 1;
                }
            }
        }
        assert_eq!(count, 2 * 4 * 2 * (1 + 3));
    }

    #[test]
    fn a_step_not_entered_leaves_its_kernel_s_fill_made_and_nothing_written_after_it() {
        let mut count = 0;
        for doing in Doing::all() {
            let kernel = Writer::Kernel(doing.hart());
            let fill = [Name::Stage(doing), Name::StagePeriod(doing)];
            for (kind, which, entered) in changes() {
                let mut store = changed(Phase::Work, Owner::Doing(doing), kind, which);
                let entry = Entry::Doing(doing);
                assert_eq!(run_entry(&mut store, now(PERIOD), entry), Ok(()));
                let wrote: Vec<(Writer, Name)> = store.writes().collect();
                if entered {
                    // The fill, the step's stage, and the kernel's copy of the slot.
                    assert!(wrote.contains(&(Writer::Step(doing), Name::Stage(doing))));
                    assert!(wrote.len() > 3, "{doing:?} {kind:?} {which:?}");
                } else {
                    assert_eq!(
                        wrote,
                        fill.map(|name| (kernel, name)),
                        "{doing:?} {kind:?} {which:?}"
                    );
                }
                count += 1;
            }
        }
        assert_eq!(count, 2 * 2 * (1 + 3));
    }

    /// What was asked of a store, or done to it, in order.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Act {
        Asked(Asked),
        Wrote(Writer, Name),
        Copied(Writer, Name, Name),
    }

    /// The plain store, keeping everything asked of it and done to it, in order.
    struct Logged {
        plain: Plain,
        log: RefCell<Vec<Act>>,
    }

    impl Logged {
        fn over(plain: Plain) -> Logged {
            Logged {
                plain,
                log: RefCell::new(Vec::new()),
            }
        }

        fn note(&self) {
            if let Some(asked) = self.plain.last_asked() {
                self.log.borrow_mut().push(Act::Asked(asked));
            }
        }

        fn log(&self) -> Vec<Act> {
            self.log.borrow().clone()
        }
    }

    impl Store for Logged {
        type Stop = Stop;
        type Layout = <Plain as Store>::Layout;

        fn word(&self, name: Name) -> Result<[u8; 8], Stop> {
            let word = self.plain.word(name);
            self.note();
            word
        }

        fn twice(&self, name: Name, into: &mut [u8]) -> Result<Seen, Stop> {
            let seen = self.plain.twice(name, into);
            self.note();
            seen
        }

        fn equal(&self, a: Name, b: Name) -> Result<bool, Stop> {
            let equal = self.plain.equal(a, b);
            self.note();
            equal
        }

        fn write(&mut self, writing: Writing<'_>) -> Result<(), Stop> {
            self.log
                .borrow_mut()
                .push(Act::Wrote(writing.by(), writing.name()));
            self.plain.write(writing)
        }

        fn copy(&mut self, copying: Copying) -> Result<(), Stop> {
            self.log
                .borrow_mut()
                .push(Act::Copied(copying.by(), copying.from(), copying.to()));
            self.plain.copy(copying)
        }

        fn way_in(&mut self, into: &mut [u8; sos_parts::input::TYPED]) -> Result<usize, Stop> {
            self.plain.way_in(into)
        }
    }

    /// The entry written out by hand, piece by piece, as the machine begins its pieces:
    /// before each piece how it is begun, by `begins`, anew; a user piece not entered ends
    /// the entry, and so does a piece that says its entry ends.
    fn by_hand(store: &mut Logged, entry: Entry) {
        let mut next = Some(entry.first_piece());
        while let Some(piece) = next {
            if begins(store, piece).unwrap() == Begins::NotEntered {
                return;
            }
            let end = run_piece(store, now(PERIOD), piece).end;
            assert!(!matches!(end, End::Stopped(_)), "{piece:?}: {end:?}");
            next = match end {
                End::GoesOn => piece.next(),
                End::Ends | End::Stopped(_) => None,
            };
        }
    }

    /// Every way the tests change memory before an entry: nothing, and each user domain's
    /// code changed, its page table changed, and two of the references of each changed
    /// apart, so that no two agree.
    fn spoilings() -> impl Iterator<Item = Option<(Owner, Kind, bool)>> {
        let owners = Seat::ALL
            .map(Owner::Observer)
            .into_iter()
            .chain(Doing::all().map(Owner::Doing));
        core::iter::once(None).chain(owners.flat_map(|owner| {
            Kind::ALL
                .into_iter()
                .flat_map(move |kind| [Some((owner, kind, false)), Some((owner, kind, true))])
        }))
    }

    /// `store` with `spoiling` made: the thing changed, or two references changed apart.
    fn spoiled(mut store: Plain, spoiling: Option<(Owner, Kind, bool)>) -> Plain {
        match spoiling {
            None => {}
            Some((owner, kind, false)) => turn(&mut store, thing(owner, kind), 0x10),
            Some((owner, kind, true)) => {
                turn(&mut store, reference(Third::Zero, owner, kind), 0x10);
                turn(&mut store, reference(Third::One, owner, kind), 0x20);
            }
        }
        store.refusing_after(None)
    }

    #[test]
    fn every_entry_asks_just_before_each_user_piece_how_it_is_begun_and_nothing_between() {
        let mut count = 0;
        for entry in schedule() {
            for spoiling in spoilings() {
                let before = spoiled(at(PERIOD - 1, entry.phase()), spoiling);
                let mut ran = Logged::over(before.clone());
                assert_eq!(run_entry(&mut ran, now(PERIOD), entry), Ok(()));
                let mut written = Logged::over(before);
                by_hand(&mut written, entry);
                assert_eq!(ran.log(), written.log(), "{entry:?} {spoiling:?}");
                assert_eq!(ran.plain, written.plain, "{entry:?} {spoiling:?}");
                count += 1;
            }
        }
        assert_eq!(count, schedule().count() * (1 + 6 * 2 * 2));
    }

    #[test]
    fn a_member_s_step_4_is_asked_anew_after_its_hart_s_repair_and_just_before_it() {
        for member in Third::ALL {
            let hart = Seat::Member(member).hart();
            let store = at(PERIOD - 1, Phase::Repair);
            let mut ran = Logged::over(store.clone());
            assert_eq!(
                run_entry(&mut ran, now(PERIOD), Entry::Repair(hart)),
                Ok(())
            );
            // Written out: the kernel's piece, which goes on; the comparison anew; step 4.
            let mut written = Logged::over(store);
            let kernel = run_piece(&mut written, now(PERIOD), Piece::Repair(hart));
            assert_eq!(kernel.end, End::GoesOn, "{member:?}");
            let kernel_s = written.log().len();
            let step_4 = Piece::MemberRepair(member);
            assert_eq!(begins(&written, step_4), Ok(Begins::Entered));
            let compared = written.log().len() - kernel_s;
            let _ = run_piece(&mut written, now(PERIOD), step_4);
            assert_eq!(ran.log(), written.log(), "{member:?}");
            // The comparison anew compares the member's code and page table and their
            // references, and nothing else.
            let owner = Owner::Observer(Seat::Member(member));
            let its = |name: &Name| {
                Kind::ALL.into_iter().any(|kind| {
                    *name == thing(owner, kind)
                        || Third::ALL
                            .into_iter()
                            .any(|one| *name == reference(one, owner, kind))
                })
            };
            assert!(compared > 0, "{member:?}");
            for act in &written.log()[kernel_s..kernel_s + compared] {
                assert!(
                    matches!(act, Act::Asked(Asked::Equal(a, b)) if its(a) && its(b)),
                    "{member:?}: {act:?}"
                );
            }
        }
    }

    #[test]
    fn a_coordinator_s_repair_slice_and_every_other_kernel_entry_compares_nothing_of_its_own() {
        for entry in schedule() {
            let only_kernel = matches!(entry, Entry::Vote(_) | Entry::Record(_))
                || entry == Entry::Repair(Seat::Coordinator.hart());
            if !only_kernel {
                continue;
            }
            let store = at(PERIOD - 1, entry.phase());
            let mut ran = Logged::over(store.clone());
            assert_eq!(run_entry(&mut ran, now(PERIOD), entry), Ok(()));
            let mut alone = Logged::over(store);
            let _ = run_piece(&mut alone, now(PERIOD), entry.first_piece());
            assert_eq!(ran.log(), alone.log(), "{entry:?}");
        }
    }
}
