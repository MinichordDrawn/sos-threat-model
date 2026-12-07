//! Tests that each piece copies out only what its rule looks at. `harts.md`, "No reference
//! into the pages": "A piece copies out only what its rule looks at", so that, as
//! `protocol.md` says, within a phase no entry reads what another entry of that phase
//! writes.
//!
//! Over a store that notes every name each piece reads, a clean period 2 is run piece by
//! piece. The names each piece read are held to a list written out here from
//! `protocol.md`, "One period"; and, phase by phase, no entry reads a name another entry of
//! its phase writes, in that period or in any period with one stored byte spoiled before
//! any phase. Repair is not among those phases: its slices are one hart's after
//! another, and each reads what the one before put right. Then each rule is handed the
//! slots its piece copies out and, beside them, every slot, over every state a byte
//! spoiled before any phase gives, and must answer the same.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    extern crate alloc;

    use crate::held::Asked;
    use crate::piece::pieces_of;
    use crate::plain::{at, now, Plain, Stop};
    use crate::read::{self, PartCopy};
    use crate::wanted::Wanted;
    use crate::writes::LAST;
    use crate::{run_piece, schedule, Copying, End, Entry, Piece, Seen, Store, Writing};
    use alloc::vec::Vec;
    use core::cell::RefCell;
    use sos_parts::fixed::{handed, Fixed, Kind, Owner};
    use sos_parts::input::CopyId;
    use sos_parts::map::Name;
    use sos_parts::tables::{Doing, Row, PARTS};
    use sos_rules::{looks, numbers, repair, work};
    use sos_types::{Hart, Instance, Phase, Seat, Side, SlotId, Third};

    /// The plain store, noting every name read and every name written.
    struct Reading {
        plain: Plain,
        read: RefCell<Vec<Name>>,
        written: Vec<Name>,
    }

    impl Reading {
        /// Over `plain`, nothing noted.
        fn over(plain: Plain) -> Reading {
            Reading {
                plain,
                read: RefCell::new(Vec::new()),
                written: Vec::new(),
            }
        }

        /// What was read and written since the last time, which is forgotten, before the
        /// next piece.
        fn forget(&mut self) -> (Vec<Name>, Vec<Name>) {
            self.plain = self.plain.refusing_after(None);
            (self.read.take(), core::mem::take(&mut self.written))
        }
    }

    impl Store for Reading {
        type Stop = Stop;
        type Layout = <Plain as Store>::Layout;

        fn word(&self, name: Name) -> Result<[u8; 8], Stop> {
            self.read.borrow_mut().push(name);
            self.plain.word(name)
        }

        fn twice(&self, name: Name, into: &mut [u8]) -> Result<Seen, Stop> {
            self.read.borrow_mut().push(name);
            self.plain.twice(name, into)
        }

        fn equal(&self, a: Name, b: Name) -> Result<bool, Stop> {
            self.read.borrow_mut().extend([a, b]);
            self.plain.equal(a, b)
        }

        fn write(&mut self, writing: Writing<'_>) -> Result<(), Stop> {
            self.written.push(writing.name());
            self.plain.write(writing)
        }

        fn copy(&mut self, copying: Copying) -> Result<(), Stop> {
            self.read.borrow_mut().push(copying.from());
            self.written.push(copying.to());
            self.plain.copy(copying)
        }

        fn way_in(&mut self, into: &mut [u8; sos_parts::input::TYPED]) -> Result<usize, Stop> {
            self.plain.way_in(into)
        }
    }

    /// The names, each once, in the order of their places.
    fn set(names: impl IntoIterator<Item = Name>) -> Vec<usize> {
        let mut offsets: Vec<usize> = names
            .into_iter()
            .map(|name| name.place().offset())
            .collect();
        offsets.sort_unstable();
        offsets.dedup();
        offsets
    }

    /// What one piece read and wrote, each name once.
    struct Ran {
        piece: Piece,
        read: Vec<usize>,
        written: Vec<usize>,
    }

    /// Every piece of period 2 from `phase` on, over `plain`, which is memory before that
    /// phase of period 2, with what each read and wrote, in the order run.
    fn run_from(plain: Plain, phase: Phase) -> Vec<Ran> {
        let mut store = Reading::over(plain);
        let mut ran = Vec::new();
        for entry in schedule().filter(|entry| entry.phase() >= phase) {
            let mut next = Some(entry.first_piece());
            while let Some(piece) = next {
                store.forget();
                let end = run_piece(&mut store, now(2), piece).end;
                let (read, written) = store.forget();
                ran.push(Ran {
                    piece,
                    read: set(read),
                    written: set(written),
                });
                let goes_on = match end {
                    End::GoesOn => Ok(piece.next()),
                    End::Ends => Ok(None),
                    End::Stopped(stop) => Err(stop),
                };
                next = goes_on.unwrap();
            }
        }
        ran
    }

    /// Every piece of period 2, clean, from boot and a clean period 1.
    fn period_2() -> Vec<Ran> {
        run_from(at(1, Phase::FirstLook), Phase::FirstLook)
    }

    /// The slot of the round held in period 2, round 1.
    const R: SlotId = SlotId::One;

    /// The other slot, where round 2 is made.
    const N: SlotId = SlotId::Zero;

    /// The slot of the round held in repair, once round 2 is recorded.
    const REPAIRED: SlotId = SlotId::Zero;

    const SIDE_A: Instance = Instance::Side(Side::A);
    const SIDE_B: Instance = Instance::Side(Side::B);

    /// Slot `slot` of each of `instances` of every part: its label, and its bytes too where
    /// `whole`.
    fn slots(instances: &[Instance], slot: SlotId, whole: bool) -> Vec<Name> {
        let mut names = Vec::new();
        for row in Row::all() {
            for instance in instances {
                names.push(Name::Label {
                    row,
                    instance: *instance,
                    slot,
                });
                if whole {
                    names.push(Name::Bytes {
                        row,
                        instance: *instance,
                        slot,
                    });
                }
            }
        }
        names
    }

    fn rounds() -> Vec<Name> {
        Hart::ALL.map(Name::Round).to_vec()
    }

    fn firsts(copy: Hart) -> Vec<Name> {
        Seat::ALL.map(|by| Name::First { by, copy }).to_vec()
    }

    fn seconds(copy: Hart) -> Vec<Name> {
        Seat::ALL.map(|by| Name::Second { by, copy }).to_vec()
    }

    /// The code and page table of `owner`.
    fn code_and_table(owner: Owner) -> [Fixed; 2] {
        [Kind::Code, Kind::PageTable].map(|kind| Fixed::of(owner, kind).unwrap())
    }

    /// What `protocol.md`, "One period", says each piece looks at, in a clean period 2,
    /// as names.
    fn written_out(piece: Piece) -> Vec<Name> {
        let mut names = Vec::new();
        match piece {
            // `edge.md`, "Input": the drain reads the last copy it writes, the third, and
            // nothing else stored; then asks the way in and writes the three.
            Piece::Drain => names.push(Name::Input(CopyId::Third)),
            // Step 1. Its own answer's last copy, to know whether it was made; the four

            // numbers; and slot r: of every instance, for the coordinator; of side A, side B,
            // its own and the member it checks, for a member, which then compares each
            // thing but its own with its reference, and its reference of each with the
            // checked member's.
            Piece::FirstLook(seat) => {
                names.push(Name::First {
                    by: seat,
                    copy: LAST,
                });
                names.extend(rounds());
                match seat {
                    Seat::Coordinator => names.extend(slots(&Instance::ALL, R, true)),
                    Seat::Member(me) => {
                        let looked = [
                            Instance::Member(me),
                            SIDE_A,
                            SIDE_B,
                            Instance::Member(me.checks()),
                        ];
                        names.extend(slots(&looked, R, true));
                        for thing in Fixed::all() {
                            if thing.own_of() != Some(seat) {
                                names.push(Name::Fixed(thing));
                            }
                            for member in [me, me.checks()] {
                                names.push(Name::Reference { member, of: thing });
                            }
                        }
                    }
                }
            }
            // Steps 2 and 3, the kernel's check and fill: its number, its own copies of the
            // first answers, its stage's period, and the label of its side's slot r.
            Piece::CheckAndFill(doing) => {
                names.push(Name::Round(doing.hart()));
                names.extend(firsts(doing.hart()));
                names.push(Name::StagePeriod(doing));
                names.extend(slots(&[Instance::Side(doing.side())], R, false));
            }
            // The step: its hart's number, its side's slot r, label and bytes, and its
            // stage; and the step of the kernel's part, `edge.md`, "Taking it", its stage's
            // period and the three input copies.
            Piece::Step(doing) => {
                names.push(Name::Round(doing.hart()));
                names.extend(slots(&[Instance::Side(doing.side())], R, true));
                names.push(Name::Stage(doing));
                if doing.row().step_row().takes() {
                    names.push(Name::StagePeriod(doing));
                    names.extend(CopyId::ALL.map(Name::Input));
                }
            }
            // The copy: the check and fill's reads again, and the stage's bytes.
            Piece::Copy(doing) => {
                names.push(Name::Round(doing.hart()));
                names.extend(firsts(doing.hart()));
                names.push(Name::StagePeriod(doing));
                names.extend(slots(&[Instance::Side(doing.side())], R, false));
                names.push(Name::Stage(doing));
            }
            // Step 4. Its own answer's last copy and the four numbers; for the coordinator,
            // slot n of side A and side B; for a member, side A's slot n, which it copies,
            // then its own slot n and side B's, and its own slot r.
            Piece::SecondLook(seat) => {
                names.push(Name::Second {
                    by: seat,
                    copy: LAST,
                });
                names.extend(rounds());
                match seat {
                    Seat::Coordinator => names.extend(slots(&[SIDE_A, SIDE_B], N, true)),
                    Seat::Member(me) => {
                        let own = Instance::Member(me);
                        names.extend(slots(&[SIDE_A, own, SIDE_B], N, true));
                        names.extend(slots(&[own], R, true));
                    }
                }
            }
            // Step 5: its own copies of the eight answers.
            Piece::Vote(hart) => {
                names.extend(firsts(hart));
                names.extend(seconds(hart));
            }
            // Step 6: its own copies of the four votes.
            Piece::Record(hart) => {
                names.extend(Hart::ALL.map(|by| Name::Vote { by, copy: hart }));
            }
            // H0's send, `edge.md`, "The send": its own copies of the four votes and the four
            // second answers; its number and its own copies of the four first answers; and
            // with a permit, as in a clean period, side A's slot r and side B's, label and
            // bytes.
            Piece::Send => {
                names.extend(Hart::ALL.map(|by| Name::Vote {
                    by,
                    copy: crate::OUT,
                }));
                names.extend(seconds(crate::OUT));
                names.push(Name::Round(crate::OUT));
                names.extend(firsts(crate::OUT));
                names.extend(slots(&[SIDE_A, SIDE_B], R, true));
            }
            // Step 7, the kernel's part: the four numbers; slot r of every instance where
            // the hart writes its side's; and the code and page table of the observer it
            // carries and of the step it does, each against the references that agree.
            Piece::Repair(hart) => {
                names.extend(rounds());
                let mut owners = Vec::from([Owner::Observer(hart.seat())]);
                for doing in Doing::all().filter(|doing| doing.hart() == hart) {
                    names.extend(slots(&Instance::ALL, REPAIRED, true));
                    owners.push(Owner::Doing(doing));
                }
                for thing in owners.into_iter().flat_map(code_and_table) {
                    names.push(Name::Fixed(thing));
                    names.extend(
                        [Third::Zero, Third::One]
                            .map(|member| Name::Reference { member, of: thing }),
                    );
                }
            }
            // Step 7, the member's step 4: the four numbers, slot r of every instance, and
            // every member's reference of every thing.
            Piece::MemberRepair(_) => {
                names.extend(rounds());
                names.extend(slots(&Instance::ALL, REPAIRED, true));
                for of in Fixed::all() {
                    names.extend(Third::ALL.map(|member| Name::Reference { member, of }));
                }
            }
        }
        names
    }

    #[test]
    fn each_piece_reads_the_names_its_rule_looks_at_and_no_other() {
        let mut held = 0;
        for ran in period_2() {
            assert_eq!(ran.read, set(written_out(ran.piece)), "{:?}", ran.piece);
            held += 1;
        }
        assert!(held > 20);
    }

    /// Holds, over the pieces `ran`, that within each phase but repair no entry reads a
    /// name another entry of that phase writes. Gives how many reads were held.
    fn no_entry_reads_what_another_of_its_phase_writes(ran: &[Ran]) -> usize {
        let phases = [
            Phase::FirstLook,
            Phase::Work,
            Phase::SecondLook,
            Phase::Vote,
            Phase::Record,
        ];
        let mut held = 0;
        for phase in phases {
            let entries: Vec<Entry> = schedule().filter(|entry| entry.phase() == phase).collect();
            let of = |entry: Entry| {
                ran.iter()
                    .filter(move |one| pieces_of(entry).any(|piece| piece == one.piece))
            };
            for entry in &entries {
                for other in entries.iter().filter(|other| *other != entry) {
                    for read in of(*entry).flat_map(|one| one.read.iter()) {
                        let written = of(*other).any(|one| one.written.contains(read));
                        assert!(!written, "{entry:?} reads {read} which {other:?} writes");
                        held += 1;
                    }
                }
            }
        }
        held
    }

    #[test]
    fn within_each_phase_but_repair_no_entry_reads_a_name_another_entry_of_it_writes() {
        let mut held = no_entry_reads_what_another_of_its_phase_writes(&period_2());
        for phase in Phase::ALL {
            let before = at(1, phase);
            for name in Name::all() {
                let mut plain = before.refusing_after(None);
                spoil(&mut plain, name);
                held += no_entry_reads_what_another_of_its_phase_writes(&run_from(plain, phase));
            }
        }
        assert!(held > 1000, "{held}");
    }

    /// The parts as `store` holds them, of `wanted`, copied out.
    fn parts(store: &Plain, wanted: &Wanted) -> [PartCopy; PARTS] {
        read::parts(store, wanted).unwrap()
    }

    /// Holds, over `store`, that each rule answers the same handed the slots its piece
    /// copies out as handed every slot. Gives how many answers were held.
    fn rules_answer_alike(store: &Plain) -> usize {
        let all = parts(store, &Wanted::EVERY);
        let all = read::part_views(&all).unwrap();
        let rounds = read::rounds(store).unwrap();
        let now = sos_types::Tick::new(2);
        let mut held = 0;
        if let Some(r) = numbers::held_by_all(&rounds) {
            for seat in Seat::ALL {
                let first = parts(store, &Wanted::first_look(seat, r.slot()));
                let first = read::part_views(&first).unwrap();
                let second = parts(store, &Wanted::second_look(seat, r.slot()));
                let second = read::part_views(&second).unwrap();
                match seat {
                    Seat::Coordinator => {
                        assert_eq!(
                            looks::coordinator_first(now, &rounds, &first),
                            looks::coordinator_first(now, &rounds, &all)
                        );
                        assert_eq!(
                            looks::coordinator_second(now, &rounds, &second),
                            looks::coordinator_second(now, &rounds, &all)
                        );
                    }
                    Seat::Member(me) => {
                        let asked = Asked::new();
                        let fixed = read::every_fixed(store, &asked).unwrap();
                        let fixed = handed(me, fixed.each_ref().map(|held| held.view()));
                        assert_eq!(
                            looks::member_first(me, now, &rounds, &first, &fixed),
                            looks::member_first(me, now, &rounds, &all, &fixed)
                        );
                        assert_eq!(
                            looks::member_second(me, now, &rounds, &second),
                            looks::member_second(me, now, &rounds, &all)
                        );
                        asked.end().unwrap();
                    }
                }
                held += 4;
            }
        }
        for doing in Doing::all() {
            let round = read::round(store, doing.hart()).unwrap();
            let filled = read::word(store, Name::StagePeriod(doing)).unwrap();
            let labels = parts(store, &Wanted::labels(doing.side(), round.slot()));
            let labels = read::part_views(&labels).unwrap();
            assert_eq!(
                work::before_step(doing.side(), now, round, &labels, &filled),
                work::before_step(doing.side(), now, round, &all, &filled)
            );
            assert_eq!(
                work::before_copy(doing.side(), now, round, &labels, &filled),
                work::before_copy(doing.side(), now, round, &all, &filled)
            );
            held += 2;
        }
        if let Some(r) = numbers::held_by_most(&rounds) {
            let repaired = parts(store, &Wanted::repair(r.slot()));
            let repaired = read::part_views(&repaired).unwrap();
            for (some, every) in repaired.iter().zip(&all) {
                for instance in Instance::ALL {
                    assert_eq!(
                        repair::slot_repair(some, r, instance),
                        repair::slot_repair(every, r, instance)
                    );
                    held += 1;
                }
            }
        }
        held
    }

    /// The first byte of `name` turned over, as a fault's hand would.
    fn spoil(store: &mut Plain, name: Name) {
        let mut bytes = [0; 128];
        let held = store.read(name).unwrap();
        let bytes = &mut bytes[..held.len()];
        bytes.copy_from_slice(held);
        bytes[0] ^= 0xFF;
        store.put(name, bytes);
    }

    #[test]
    fn every_rule_answers_alike_handed_what_its_piece_copies_out_or_every_slot() {
        let mut held = 0;
        for phase in Phase::ALL {
            let before = at(1, phase);
            held += rules_answer_alike(&before);
            for name in Name::all() {
                let mut store = before.refusing_after(None);
                spoil(&mut store, name);
                held += rules_answer_alike(&store);
            }
        }
        assert!(held > 1000, "{held}");
    }
}
