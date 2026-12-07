//! Tests that every piece stays inside its domain's leave: run over a store that notes every
//! name read and every name written, piece by piece, through clean periods and through
//! periods with one stored byte spoiled, every name a piece reads lies in a page its domain
//! may read, and every name it writes in a page its domain may write. `spaces.md`, "What
//! each domain can touch" and "Pages"; the leave is `parts`' `Domain::leave`.
//!
//! This ties what the pieces that exist read and write of the stored names to the page
//! tables that will be built from that data: a piece that read a name its row does not
//! give would fault on the machine. A kernel's piece is held to its own hart's kernel's
//! row, `harts.md`, "What each kernel can touch", since that is its domain. The one
//! kernel's row, which the machine holds it to until its hart runs it, writes what the
//! four write together and reads all that any of them reads. It sees the stored names only: a piece's own code, where
//! it runs it, its stack and the period it is handed are not names, and no store notes them.
//! A real thing's name, on the machine its whole run of pages, is held by its first page,
//! the store here being the simulator's: every page of a run has the same leave.
//!
//! The store that notes is itself held: one known piece in a clean period is noted reading
//! and writing every place `protocol.md` gives it, written out here by hand, and no other;
//! and the hold refuses a read and a write made up to lie outside a leave. The three ways
//! the copy of a doing ends before it writes, which no run of whole entries takes, are each
//! run alone and held: with no permit, told not to copy, and its stage not there.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    extern crate alloc;

    use crate::plain::{at, Plain, Stop};
    use crate::{
        run_piece, schedule, Copied, Copying, Did, Domain, End, Entry, Filled, Looked, Period,
        Piece, Seen, Store, Writing,
    };
    use alloc::vec::Vec;
    use core::cell::Cell;
    use sos_parts::map::{Name, MAP_LEN};
    use sos_parts::tables::{Doing, Row, PARTS};
    use sos_types::{Hart, Instance, Phase, Seat, SlotId, Tick, OBSERVERS};

    /// The plain store, noting every name read and every name written by its first byte's
    /// offset in the map.
    struct Noting {
        plain: Plain,
        read: [Cell<bool>; MAP_LEN],
        written: [bool; MAP_LEN],
    }

    impl Noting {
        fn over(plain: Plain) -> Noting {
            Noting {
                plain,
                read: core::array::from_fn(|_| Cell::new(false)),
                written: [false; MAP_LEN],
            }
        }

        /// Forgets what was noted, before the next piece.
        fn forget(&mut self) {
            self.plain = self.plain.refusing_after(None);
            for read in &self.read {
                read.set(false);
            }
            self.written = [false; MAP_LEN];
        }

        /// The names read since the last forgetting.
        fn reads(&self) -> impl Iterator<Item = Name> + '_ {
            Name::all().filter(|name| self.read[name.place().offset()].get())
        }

        /// The names written since the last forgetting.
        fn writes(&self) -> impl Iterator<Item = Name> + '_ {
            Name::all().filter(|name| self.written[name.place().offset()])
        }
    }

    impl Store for Noting {
        type Stop = Stop;
        type Layout = <Plain as Store>::Layout;

        fn word(&self, name: Name) -> Result<[u8; 8], Stop> {
            self.read[name.place().offset()].set(true);
            self.plain.word(name)
        }

        fn twice(&self, name: Name, into: &mut [u8]) -> Result<Seen, Stop> {
            self.read[name.place().offset()].set(true);
            self.plain.twice(name, into)
        }

        fn equal(&self, a: Name, b: Name) -> Result<bool, Stop> {
            self.read[a.place().offset()].set(true);
            self.read[b.place().offset()].set(true);
            self.plain.equal(a, b)
        }

        fn write(&mut self, writing: Writing<'_>) -> Result<(), Stop> {
            self.written[writing.name().place().offset()] = true;
            self.plain.write(writing)
        }

        fn copy(&mut self, copying: Copying) -> Result<(), Stop> {
            self.read[copying.from().place().offset()].set(true);
            self.written[copying.to().place().offset()] = true;
            self.plain.copy(copying)
        }

        fn way_in(&mut self, into: &mut [u8; sos_parts::input::TYPED]) -> Result<usize, Stop> {
            self.plain.way_in(into)
        }
    }

    /// A name a piece touched in a page its domain's leave does not give it.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Outside {
        /// Read, and the leave does not give the page to read.
        Read(Name),
        /// Written, and the leave does not give the page to write.
        Written(Name),
    }

    /// Holds what `store` noted since it last forgot to `piece`'s domain's leave: every name
    /// read lies in a page the domain may read, every name written in one it may write.
    /// Gives how many names read and written were held, or the first outside the leave.
    fn in_leave(store: &Noting, piece: Piece) -> Result<(usize, usize), Outside> {
        let domain: Domain = piece.domain();
        let mut reads = 0;
        for name in store.reads() {
            if !domain.leave(name.in_page().page()).reads() {
                return Err(Outside::Read(name));
            }
            reads += 1;
        }
        let mut writes = 0;
        for name in store.writes() {
            if !domain.leave(name.in_page().page()).writes() {
                return Err(Outside::Written(name));
            }
            writes += 1;
        }
        Ok((reads, writes))
    }

    /// How many pieces of each kind ran: one count for each variant of [`Piece`].
    #[derive(Default)]
    struct Pieces {
        drain: usize,
        first_look: usize,
        check_and_fill: usize,
        step: usize,
        copy: usize,
        send: usize,
        second_look: usize,
        vote: usize,
        record: usize,
        repair: usize,
        member_repair: usize,
    }

    impl Pieces {
        /// One more piece of `piece`'s kind.
        fn count(&mut self, piece: Piece) {
            let count = match piece {
                Piece::Drain => &mut self.drain,
                Piece::FirstLook(_) => &mut self.first_look,
                Piece::CheckAndFill(_) => &mut self.check_and_fill,
                Piece::Step(_) => &mut self.step,
                Piece::Copy(_) => &mut self.copy,
                Piece::Send => &mut self.send,
                Piece::SecondLook(_) => &mut self.second_look,
                Piece::Vote(_) => &mut self.vote,
                Piece::Record(_) => &mut self.record,
                Piece::Repair(_) => &mut self.repair,
                Piece::MemberRepair(_) => &mut self.member_repair,
            };
            *count += 1;
        }

        /// Holds that a piece of every kind ran.
        fn every_kind_ran(&self) {
            let each = [
                ("drain", self.drain),
                ("first look", self.first_look),
                ("check and fill", self.check_and_fill),
                ("step", self.step),
                ("copy", self.copy),
                ("send", self.send),
                ("second look", self.second_look),
                ("vote", self.vote),
                ("record", self.record),
                ("repair", self.repair),
                ("member's step 4", self.member_repair),
            ];
            for (kind, count) in each {
                assert!(count > 0, "no {kind} ran");
            }
        }
    }

    /// What the pieces run did, across every period run: how many reads and writes were
    /// held to a leave, how many pieces of each kind ran, and how many times each of the
    /// things below happened.
    #[derive(Default)]
    struct Met {
        reads: usize,
        writes: usize,
        pieces: Pieces,
        /// Names a step wrote: its stage's bytes.
        step_writes: usize,
        /// Names a member's step 4 of repair wrote.
        step_4_writes: usize,
        /// Fixed things the kernel's part of repair wrote: each a user domain's code or
        /// page table, since nobody writes a kernel's.
        repaired_stand_ins: usize,
        /// Looks that did nothing because they were made whole in this period already.
        looks_made_already: usize,
        /// Fills refused, with a permit, because their stage was filled in this period
        /// already.
        fills_refused_as_filled: usize,
    }

    /// Holds what `piece` read and wrote in period `now`, as `store` noted it, to its
    /// domain's leave, and counts in `met` what it did.
    fn held(store: &Noting, now: Tick, piece: Piece, did: Did, met: &mut Met) {
        met.pieces.count(piece);
        let (reads, writes) = in_leave(store, piece)
            .map_err(|outside| (piece, outside))
            .unwrap();
        met.reads += reads;
        met.writes += writes;
        for name in store.writes() {
            match piece {
                Piece::Step(_) => met.step_writes += 1,
                Piece::MemberRepair(_) => met.step_4_writes += 1,
                Piece::Repair(_) if matches!(name, Name::Fixed(_)) => {
                    met.repaired_stand_ins += 1;
                }
                _ => {}
            }
        }
        match (piece, did) {
            // A look gives no verdict only where it was made whole already: no piece here
            // is stopped.
            (Piece::FirstLook(_) | Piece::SecondLook(_), Did::Look(Looked { verdict: None })) => {
                assert_eq!(store.writes().count(), 0, "{piece:?}");
                met.looks_made_already += 1;
            }
            (
                Piece::CheckAndFill(doing),
                Did::CheckAndFill(Filled {
                    permit: Some(true),
                    enters: Some(false),
                }),
            ) => {
                let period = store.plain.read(Name::StagePeriod(doing)).unwrap();
                if period == now.encode() {
                    met.fills_refused_as_filled += 1;
                }
            }
            _ => {}
        }
    }

    /// Whether `entry` is made once in a period, so that begun again in its slice after it
    /// ended whole it does nothing: a look, and a doing.
    const fn made_once(entry: Entry) -> bool {
        matches!(
            entry,
            Entry::FirstLook(_) | Entry::Doing(_) | Entry::SecondLook(_)
        )
    }

    /// Runs the pieces of `entry` in period `now` over `store`, one after another while
    /// each says its entry goes on, and holds each to its domain's leave. No piece is
    /// stopped: the plain store refuses nothing here.
    fn run_entry(store: &mut Noting, now: Tick, entry: Entry, met: &mut Met) {
        let period = Period::new(now).unwrap();
        let mut next = Some(entry.first_piece());
        while let Some(piece) = next {
            store.forget();
            let ran = run_piece(store, period, piece);
            held(store, now, piece, ran.did, met);
            assert!(
                !matches!(ran.end, End::Stopped(_)),
                "{piece:?} was stopped: {:?}",
                ran.end
            );
            next = match ran.end {
                End::GoesOn => piece.next(),
                End::Ends | End::Stopped(_) => None,
            };
        }
    }

    /// Runs `entries` in period `now` over `store`, each by [`run_entry`]. An entry made
    /// once in a period is begun again after it ended, as in its slice, and held again.
    fn run(store: &mut Noting, now: Tick, entries: impl Iterator<Item = Entry>, met: &mut Met) {
        for entry in entries {
            run_entry(store, now, entry, met);
            if made_once(entry) {
                run_entry(store, now, entry, met);
            }
        }
    }

    #[test]
    fn in_clean_periods_every_piece_reads_and_writes_only_what_its_domain_s_leave_gives() {
        let mut store = Noting::over(Plain::boot());
        let mut met = Met::default();
        for now in 1..=4 {
            run(&mut store, Tick::new(now), schedule(), &mut met);
        }
        assert!(met.reads > 0 && met.writes > 0 && met.step_writes > 0);
        met.pieces.every_kind_ran();
        assert!(met.looks_made_already > 0, "no look was made already");
        assert!(
            met.fills_refused_as_filled > 0,
            "no fill was refused as filled"
        );
    }

    /// The first byte of `name` turned over, as a fault's hand would.
    fn spoil(store: &mut Plain, name: Name) {
        // No name is longer than the map.
        let mut bytes = [0; MAP_LEN];
        let held = store.read(name).unwrap();
        let bytes = &mut bytes[..held.len()];
        bytes.copy_from_slice(held);
        bytes[0] ^= 0xFF;
        store.put(name, bytes);
    }

    #[test]
    fn with_any_one_name_spoiled_before_any_phase_every_piece_stays_inside_its_leave() {
        let mut met = Met::default();
        for phase in Phase::ALL {
            let before = at(1, phase);
            for name in Name::all() {
                let mut plain = before.refusing_after(None);
                spoil(&mut plain, name);
                let mut store = Noting::over(plain);
                // The rest of period 2 from that phase, then two whole periods.
                let rest = schedule().filter(|entry| entry.phase() >= phase);
                run(&mut store, Tick::new(2), rest, &mut met);
                for now in 3..=4 {
                    run(&mut store, Tick::new(now), schedule(), &mut met);
                }
            }
        }
        assert!(met.step_4_writes > 0, "no member's step 4 wrote");
        assert!(met.repaired_stand_ins > 0, "no fixed thing was repaired");
        met.pieces.every_kind_ran();
        assert!(met.step_writes > 0, "no step wrote");
        assert!(met.looks_made_already > 0, "no look was made already");
        assert!(
            met.fills_refused_as_filled > 0,
            "no fill was refused as filled"
        );
    }

    /// The names, each once, in the order of their places in the map: what the store notes
    /// is a set.
    fn set(names: impl IntoIterator<Item = Name>) -> Vec<usize> {
        let mut offsets: Vec<usize> = names
            .into_iter()
            .map(|name| name.place().offset())
            .collect();
        offsets.sort_unstable();
        offsets.dedup();
        offsets
    }

    /// Runs `piece` alone in period `now` over `store`, after forgetting what was noted,
    /// and gives back what it did and how it ended.
    fn alone(store: &mut Noting, now: u64, piece: Piece) -> crate::Ran<Stop> {
        store.forget();
        run_piece(store, Period::new(Tick::new(now)).unwrap(), piece)
    }

    #[test]
    fn the_copy_in_a_clean_period_is_noted_reading_and_writing_every_place_protocol_md_gives() {
        for doing in Doing::all() {
            // Period 2, from boot and a clean period 1: every hart holds round 1, whose
            // slot is slot 1, and the copy writes slot 0.
            let (r, next) = (SlotId::One, SlotId::Zero);
            let mut store = Noting::over(at(1, Phase::Work));
            for piece in [Piece::CheckAndFill(doing), Piece::Step(doing)] {
                assert_eq!(alone(&mut store, 2, piece).end, End::GoesOn, "{piece:?}");
            }
            let ran = alone(&mut store, 2, Piece::Copy(doing));
            assert_eq!(ran.end, End::Ends);
            // Written out from `protocol.md`, "One period", steps 2 and 3, and not from the
            // store: the gate, its hart's round number and its own copies of the four first
            // answers; the label of its side's slot r of each part; the stage's period; the
            // stage. It writes its side's slot r + 1 of its part, bytes and label.
            let (hart, side) = (doing.hart(), Instance::Side(doing.side()));
            let mut read = Vec::from([
                Name::Round(hart),
                Name::StagePeriod(doing),
                Name::Stage(doing),
            ]);
            read.extend(Seat::ALL.map(|by| Name::First { by, copy: hart }));
            read.extend(Row::all().map(|row| Name::Label {
                row,
                instance: side,
                slot: r,
            }));
            let (row, slot) = (doing.row(), next);
            let written = [
                Name::Bytes {
                    row,
                    instance: side,
                    slot,
                },
                Name::Label {
                    row,
                    instance: side,
                    slot,
                },
            ];
            assert_eq!(set(store.reads()), set(read), "{doing:?}: read");
            assert_eq!(set(store.writes()), set(written), "{doing:?}: written");
        }
    }

    /// A name H0's kernel may not read: H2's own copy of the coordinator's first answer.
    const NOT_H0_S_TO_READ: Name = Name::First {
        by: Seat::Coordinator,
        copy: Hart::H2,
    };

    /// A name H0's kernel may read and may not write: H1's round number.
    const H0_S_TO_READ_ONLY: Name = Name::Round(Hart::H1);

    /// A piece of H0's kernel.
    const H0_S: Piece = Piece::Vote(Hart::H0);

    #[test]
    fn a_read_made_up_to_lie_outside_a_leave_is_refused() {
        let mut store = Noting::over(Plain::boot());
        store.read[NOT_H0_S_TO_READ.place().offset()].set(true);
        assert_eq!(in_leave(&store, H0_S), Err(Outside::Read(NOT_H0_S_TO_READ)));
        // The same read of a name in the leave is held.
        store.forget();
        store.read[H0_S_TO_READ_ONLY.place().offset()].set(true);
        assert_eq!(in_leave(&store, H0_S), Ok((1, 0)));
    }

    #[test]
    fn a_write_made_up_to_lie_outside_a_leave_is_refused_though_the_leave_gives_it_to_read() {
        let mut store = Noting::over(Plain::boot());
        store.written[H0_S_TO_READ_ONLY.place().offset()] = true;
        assert_eq!(
            in_leave(&store, H0_S),
            Err(Outside::Written(H0_S_TO_READ_ONLY))
        );
        // The same write of a name the leave gives to write is held.
        store.forget();
        store.written[Name::Round(Hart::H0).place().offset()] = true;
        assert_eq!(in_leave(&store, H0_S), Ok((0, 1)));
    }

    /// The names the copy reads for its gate, from `protocol.md`, "One period", step 2: its
    /// hart's round number and its own copies of the four first answers.
    const GATE: usize = 1 + OBSERVERS;

    /// Runs the copy of `doing` alone in period 2 over `plain`, holds that it took the path
    /// `did` names and ended its entry, holds what it read and wrote to its domain's leave,
    /// and gives back how many names it read and wrote.
    fn copy_alone(plain: Plain, doing: Doing, did: Copied) -> (usize, usize) {
        // A store made for the copy alone, which has noted nothing: forgetting would forget
        // the stage made not there too.
        let mut store = Noting::over(plain);
        let ran = run_piece(
            &mut store,
            Period::new(Tick::new(2)).unwrap(),
            Piece::Copy(doing),
        );
        assert_eq!(ran.did, Did::Copy(did), "{doing:?}");
        assert_eq!(ran.end, End::Ends, "{doing:?}");
        in_leave(&store, Piece::Copy(doing)).unwrap()
    }

    #[test]
    fn the_copy_with_no_permit_reads_only_what_its_hart_s_row_gives() {
        for doing in Doing::all() {
            // After a clean period 1, before period 2's first looks: every first answer is
            // period 1's, so no hart has a permit in period 2. The gate's names and no more.
            let none = Copied {
                permit: Some(false),
                copies: None,
            };
            let touched = copy_alone(at(1, Phase::FirstLook), doing, none);
            assert_eq!(touched, (GATE, 0), "{doing:?}");
        }
    }

    #[test]
    fn the_copy_told_not_to_copy_reads_only_what_its_hart_s_row_gives() {
        for doing in Doing::all() {
            // Period 2's first looks are made and its fill is not: the stage's period is
            // still period 1, and the copy is told not to copy. The gate's names, the
            // stage's period and the label of its side's slot r of each part.
            let told_not = Copied {
                permit: Some(true),
                copies: Some(false),
            };
            let touched = copy_alone(at(1, Phase::Work), doing, told_not);
            assert_eq!(touched, (GATE + 1 + PARTS, 0), "{doing:?}");
        }
    }

    #[test]
    fn the_copy_whose_stage_is_not_there_reads_only_what_its_hart_s_row_gives() {
        for doing in Doing::all() {
            // Period 2's first looks and the doing's fill are made; then the stage's two
            // copies out differ, as where another writer stores between them. No stored
            // state alone does that: a thing is not there only where it changes while it
            // is copied out, and the plain store stands in for that change. The copy reads
            // what it reads told to copy, the stage among it, and writes nothing.
            let mut plain = at(1, Phase::Work);
            let filled = run_piece(
                &mut plain,
                Period::new(Tick::new(2)).unwrap(),
                Piece::CheckAndFill(doing),
            );
            assert_eq!(filled.end, End::GoesOn, "{doing:?}");
            let copies = Copied {
                permit: Some(true),
                copies: Some(true),
            };
            let touched = copy_alone(plain.not_there(Name::Stage(doing)), doing, copies);
            assert_eq!(touched, (GATE + 1 + PARTS + 1, 0), "{doing:?}");
        }
    }
}
