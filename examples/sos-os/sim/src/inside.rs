//! Tests that each kernel piece stays inside its own hart's kernel's row: over every kernel
//! piece of every hart, in periods with nothing wrong and in runs of faults of every kind
//! the simulator makes, every name the piece reads lies in a page its hart's kernel may read
//! by `parts`' leave, and every name it writes in a page its hart's kernel may write.
//! `harts.md`, "What each kernel can touch"; `protocol.md`, "Everything that is stored",
//! the column "Its one writer"; `spaces.md`, "Pages".
//!
//! What a piece touched is noted by the store it runs over, in the simulator's tests alone
//! (`touched`). A real thing's name, on the machine its whole run of pages, is held by its
//! first page: every page of a run has the same leave.
//!
//! A hold that holds less than was run holds nothing, so what is run is counted and the
//! counts are held. The hold itself refuses a read and a write made up to lie outside a
//! row. In clean periods, how many kernel pieces of each kind ran and how many names they
//! read and wrote are held to numbers written out from `protocol.md`. In the fault runs,
//! the periods held are held to the periods each fault's run has, the faults held of each
//! kind to its list's count or the number drawn, and the names held, kind by kind, to the
//! names noted. A kind too large to run whole is drawn from one fault in each of as many
//! equal stretches of its list, from a fixed seed, so the faults held lie across the whole
//! list and a run that fails can be run again alone.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::draw;
    use crate::kinds::{FaultKind, List};
    use crate::touched::Touched;
    use crate::{schedule, trial, Machine};
    use core::ops::Range;
    use sos_parts::domain::Domain;
    use sos_parts::map::Name;
    use sos_parts::tables::{Doing, PARTS};
    use sos_period::Piece;
    use sos_types::{Hart, HARTS, OBSERVERS};
    use std::sync::OnceLock;

    /// A kind of kernel piece, written out from the table of pieces in `spaces.md` and not
    /// taken from the code: a doing's check and fill and its copy, a vote, a record, and
    /// repair's steps 1 to 3; and from `edge.md`, H0's drain and send. Each runs in the
    /// kernel of its own hart, its entry's.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Kind {
        Drain,
        CheckAndFill,
        Copy,
        Send,
        Vote,
        Record,
        Repair,
    }

    /// How many kinds of kernel piece there are.
    const KINDS: usize = 7;

    impl Kind {
        /// Every kind, in the order of the period.
        const ALL: [Kind; KINDS] = [
            Kind::Drain,
            Kind::CheckAndFill,
            Kind::Copy,
            Kind::Send,
            Kind::Vote,
            Kind::Record,
            Kind::Repair,
        ];

        /// The kind of `piece`, or `None` for an owner's piece.
        const fn of(piece: Piece) -> Option<Kind> {
            match piece {
                Piece::Drain => Some(Kind::Drain),
                Piece::CheckAndFill(_) => Some(Kind::CheckAndFill),
                Piece::Copy(_) => Some(Kind::Copy),
                Piece::Send => Some(Kind::Send),
                Piece::Vote(_) => Some(Kind::Vote),
                Piece::Record(_) => Some(Kind::Record),
                Piece::Repair(_) => Some(Kind::Repair),
                Piece::FirstLook(_)
                | Piece::Step(_)
                | Piece::SecondLook(_)
                | Piece::MemberRepair(_) => None,
            }
        }

        /// Its place in [`Kind::ALL`].
        const fn index(self) -> usize {
            match self {
                Kind::Drain => 0,
                Kind::CheckAndFill => 1,
                Kind::Copy => 2,
                Kind::Send => 3,
                Kind::Vote => 4,
                Kind::Record => 5,
                Kind::Repair => 6,
            }
        }
    }

    /// For each kind of kernel piece: how many pieces, and how many names they read and
    /// wrote, each name as often as it was met.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    struct Tally {
        pieces: [usize; KINDS],
        reads: [usize; KINDS],
        writes: [usize; KINDS],
    }

    impl Tally {
        /// One more piece of `kind`, with its reads and writes.
        fn add(&mut self, kind: Kind, reads: usize, writes: usize) {
            let at = kind.index();
            self.pieces[at] += 1;
            self.reads[at] += reads;
            self.writes[at] += writes;
        }

        /// Every count of `other` added to this one's.
        fn add_all(&mut self, other: &Tally) {
            for at in 0..KINDS {
                self.pieces[at] += other.pieces[at];
                self.reads[at] += other.reads[at];
                self.writes[at] += other.writes[at];
            }
        }
    }

    /// What `touched` noted, tallied apart from any hold: one piece for each kernel piece,
    /// and every name it read and wrote.
    fn noted<'t>(touched: impl IntoIterator<Item = &'t Touched>) -> Tally {
        let mut tally = Tally::default();
        for one in touched {
            if let Some(kind) = Kind::of(one.piece) {
                tally.add(kind, one.read.len(), one.written.len());
            }
        }
        tally
    }

    /// A name a kernel piece touched in a page its hart's kernel's row does not give it.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Outside {
        /// Read, and the row does not give the page to read.
        Read { piece: Piece, name: Name },
        /// Written, and the row does not give the page to write.
        Written { piece: Piece, name: Name },
    }

    /// Holds what one piece touched to its hart's kernel's row, if it is a kernel piece:
    /// every name it read lies in a page the row gives to read, and every name it wrote in
    /// a page the row gives to write. Gives its kind and how many names read and written
    /// were held, `None` for an owner's piece, or the first name outside the row.
    fn held(touched: &Touched) -> Result<Option<(Kind, usize, usize)>, Outside> {
        let piece = touched.piece;
        let Some(kind) = Kind::of(piece) else {
            return Ok(None);
        };
        let row = Domain::HartKernel(piece.entry().hart());
        assert_eq!(piece.domain(), row, "{piece:?}");
        let mut reads = 0;
        for name in &touched.read {
            if !row.leave(name.in_page().page()).reads() {
                return Err(Outside::Read { piece, name: *name });
            }
            reads += 1;
        }
        let mut writes = 0;
        for name in &touched.written {
            if !row.leave(name.in_page().page()).writes() {
                return Err(Outside::Written { piece, name: *name });
            }
            writes += 1;
        }
        Ok(Some((kind, reads, writes)))
    }

    /// What the kernel pieces held did: the first touch outside a row, what was held,
    /// tallied, and each kernel piece that ran, once.
    #[derive(Default)]
    struct Met {
        outside: Option<Outside>,
        held: Tally,
        ran: Vec<Piece>,
    }

    impl Met {
        /// Holds each of `touched` to its row, and notes in this what was held.
        fn hold<'t>(&mut self, touched: impl IntoIterator<Item = &'t Touched>) {
            for one in touched {
                match held(one) {
                    Ok(Some((kind, reads, writes))) => self.held.add(kind, reads, writes),
                    Ok(None) => {}
                    Err(outside) => {
                        self.outside.get_or_insert(outside);
                    }
                }
                if Kind::of(one.piece).is_some() && !self.ran.contains(&one.piece) {
                    self.ran.push(one.piece);
                }
            }
        }

        /// Holds that nothing was outside a row and that every kernel piece of every hart
        /// ran.
        fn nothing_outside_and_every_kernel_piece_ran(&self) {
            assert_eq!(self.outside, None);
            let every: Vec<Piece> = schedule()
                .into_iter()
                .flat_map(|entry| {
                    core::iter::successors(Some(entry.first_piece()), |piece: &Piece| piece.next())
                })
                .filter(|piece| Kind::of(*piece).is_some())
                .collect();
            // Each hart's vote, record and repair slice; H0 and H2 each a doing's check and
            // fill and its copy; H0 the drain and the send.
            assert_eq!(every.len(), 4 * 3 + 2 * 2 + 2);
            for piece in every {
                assert!(self.ran.contains(&piece), "{piece:?} never ran");
            }
        }
    }

    /// What a vote of H0's touched, made up: it read `read` and wrote `written`.
    fn made_up(read: Vec<Name>, written: Vec<Name>) -> Touched {
        Touched {
            piece: Piece::Vote(Hart::H0),
            read,
            written,
        }
    }

    /// A name H0's kernel may not read: H2's own copy of the coordinator's first answer.
    const NOT_H0_S_TO_READ: Name = Name::First {
        by: sos_types::Seat::Coordinator,
        copy: Hart::H2,
    };

    /// A name H0's kernel may read and may not write: H1's round number.
    const H0_S_TO_READ_ONLY: Name = Name::Round(Hart::H1);

    #[test]
    fn a_read_made_up_to_lie_outside_its_hart_s_row_is_refused() {
        assert_eq!(
            held(&made_up(vec![NOT_H0_S_TO_READ], Vec::new())),
            Err(Outside::Read {
                piece: Piece::Vote(Hart::H0),
                name: NOT_H0_S_TO_READ
            })
        );
        // The same read of a name in the row is held.
        assert_eq!(
            held(&made_up(vec![H0_S_TO_READ_ONLY], Vec::new())),
            Ok(Some((Kind::Vote, 1, 0)))
        );
    }

    #[test]
    fn a_write_made_up_to_lie_outside_its_hart_s_row_is_refused_though_the_row_gives_it_to_read() {
        assert_eq!(
            held(&made_up(Vec::new(), vec![H0_S_TO_READ_ONLY])),
            Err(Outside::Written {
                piece: Piece::Vote(Hart::H0),
                name: H0_S_TO_READ_ONLY
            })
        );
        // The same write of a name the row gives to write is held.
        assert_eq!(
            held(&made_up(Vec::new(), vec![Name::Round(Hart::H0)])),
            Ok(Some((Kind::Vote, 0, 1)))
        );
    }

    /// How many clean periods are run from boot.
    const CLEAN: usize = 4;

    /// What every piece touched in the clean periods run from boot, in the order they ran.
    fn clean_run() -> Vec<Touched> {
        let mut machine = Machine::boot().unwrap();
        let mut touched = Vec::new();
        for _ in 0..CLEAN {
            for outcome in machine.clean_period().unwrap() {
                touched.extend(outcome.touched);
            }
        }
        touched
    }

    #[test]
    fn with_nothing_wrong_every_kernel_piece_reads_and_writes_only_what_its_hart_s_row_gives() {
        let touched = clean_run();
        let mut met = Met::default();
        met.hold(&touched);
        met.nothing_outside_and_every_kernel_piece_ran();
        assert_eq!(met.held, noted(&touched), "less was held than was noted");
    }

    /// What `protocol.md`, "One period", gives the kernel pieces of one clean period, kind
    /// by kind: how many run, how many names each reads, and how many it writes. A repair
    /// slice's reads are `None`: which comparisons the repair rule asks of the code and
    /// page tables is the rule's, and is not written out here; they are held by the count
    /// of what was held against what was noted.
    fn one_clean_period(kind: Kind) -> (usize, Option<usize>, usize) {
        let doings = Doing::all().count();
        // The gate: the hart's round number and its own copies of the four first answers.
        let gate = 1 + OBSERVERS;
        match kind {
            // H0's drain (`edge.md`, "Input"): the third copy, which is of the period before
            // in a clean period; then the three copies, in order.
            Kind::Drain => (1, Some(1), 3),
            // The gate, the stage's period and the label of its side's slot r of each part;

            // the stage's bytes, then its period.
            Kind::CheckAndFill => (doings, Some(gate + 1 + PARTS), 2),
            // The same, and the stage's bytes; slot r + 1's bytes, then its label.
            Kind::Copy => (doings, Some(gate + 1 + PARTS + 1), 2),
            // H0's send (`edge.md`, "The send"): its own copies of the four votes and the
            // four second answers, the gate, and with the permit a clean period gives, side
            // A's and side B's slot r of each part, label and bytes. It writes nothing.
            Kind::Send => (1, Some(HARTS + OBSERVERS + gate + 2 * 2 * PARTS), 0),
            // Its own copies of the eight answers; its vote, four times.
            Kind::Vote => (HARTS, Some(2 * OBSERVERS), HARTS),
            // Its own copies of the four votes; its round number, as every clean period
            // records.
            Kind::Record => (HARTS, Some(HARTS), 1),
            // Nothing differs, so nothing is written.
            Kind::Repair => (HARTS, None, 0),
        }
    }

    #[test]
    fn in_clean_periods_as_many_kernel_pieces_run_and_touch_as_many_names_as_protocol_md_gives() {
        let got = noted(&clean_run());
        for kind in Kind::ALL {
            let (pieces, reads, writes) = one_clean_period(kind);
            let at = kind.index();
            assert_eq!(got.pieces[at], CLEAN * pieces, "{kind:?}: pieces");
            assert_eq!(got.writes[at], CLEAN * pieces * writes, "{kind:?}: writes");
            match reads {
                Some(reads) => assert_eq!(got.reads[at], CLEAN * pieces * reads, "{kind:?}"),
                None => assert!(got.reads[at] > 0, "{kind:?}: reads"),
            }
        }
    }

    /// How many faults are drawn from a kind's list that is not run whole.
    const DRAWN: u64 = 24;

    /// The most faults a kind may have to be run whole here.
    const WHOLE: u64 = 300;

    /// The seed the faults are drawn from.
    const SEED: u64 = 54;

    /// The `n`th of [`DRAWN`] equal stretches of a list of `count` faults, the last of which
    /// leaves out what is over.
    fn stretch(count: u64, n: u64) -> Range<u64> {
        let width = count / DRAWN;
        n * width..(n + 1) * width
    }

    /// The indexes held of a kind's list of `count` faults: every one, if there are no more
    /// than [`WHOLE`]; otherwise one drawn from each stretch.
    fn indexes(count: u64) -> Vec<u64> {
        if count <= WHOLE {
            (0..count).collect()
        } else {
            (0..DRAWN)
                .map(|n| {
                    let Range { start, end } = stretch(count, n);
                    start + draw::index(SEED, n, end - start).unwrap()
                })
                .collect()
        }
    }

    /// What the runs of the faults held came to: worked out once, as the runs are long,
    /// and shared by the tests below, each of which holds one thing of it.
    struct FaultRuns {
        /// What the hold met.
        met: Met,
        /// What the runs noted, tallied apart from the hold.
        noted: Tally,
        /// How many periods were held.
        periods_held: u64,
        /// How many periods the runs of the faults held have, worked out from each fault:
        /// its clean periods, its own, and the periods given after it.
        periods_due: u64,
        /// For each kind: its list's count, the indexes held, and how many faults were run.
        kinds: Vec<(FaultKind, u64, Vec<u64>, u64)>,
    }

    /// Runs every fault held, from boot, and holds what every kernel piece touched.
    fn run_the_faults() -> FaultRuns {
        let mut met = Met::default();
        let mut noted_all = Tally::default();
        let mut periods_held = 0;
        let mut periods_due = 0;
        let mut kinds = Vec::new();
        for kind in FaultKind::ALL {
            let list = List::new(kind).unwrap();
            let count = list.count();
            let held = indexes(count);
            let mut runs = 0;
            for index in held.iter().copied() {
                let fault = list.get(index).unwrap();
                let run = trial::run(&fault).unwrap();
                // Run with nothing typed, no run is ended by the end: each has every
                // period it was given.
                periods_due += fault.clean.periods() + 1 + trial::GIVEN;
                for note in &run.periods {
                    met.hold(&note.touched);
                    periods_held += 1;
                }
                noted_all.add_all(&noted(run.periods.iter().flat_map(|note| &note.touched)));
                runs += 1;
            }
            kinds.push((kind, count, held, runs));
        }
        FaultRuns {
            met,
            noted: noted_all,
            periods_held,
            periods_due,
            kinds,
        }
    }

    /// The runs of the faults held, run once.
    fn fault_runs() -> &'static FaultRuns {
        static RUNS: OnceLock<FaultRuns> = OnceLock::new();
        RUNS.get_or_init(run_the_faults)
    }

    #[test]
    fn with_a_fault_of_each_kind_every_kernel_piece_reads_and_writes_only_what_its_hart_s_row_gives(
    ) {
        let runs = fault_runs();
        runs.met.nothing_outside_and_every_kernel_piece_ran();
        assert!(
            runs.met.held.writes[Kind::Repair.index()] > 0,
            "no kernel's part of repair wrote"
        );
    }

    #[test]
    fn every_period_of_every_fault_s_run_is_held() {
        let runs = fault_runs();
        assert_eq!(runs.periods_held, runs.periods_due);
    }

    #[test]
    fn every_name_every_kernel_piece_touched_in_the_fault_runs_is_held() {
        let runs = fault_runs();
        assert_eq!(runs.met.held, runs.noted);
    }

    #[test]
    fn every_fault_of_a_small_kind_is_held_and_one_from_each_stretch_of_a_large_kind_s_list() {
        let runs = fault_runs();
        assert_eq!(runs.kinds.len(), FaultKind::ALL.len());
        for (kind, count, held, ran) in &runs.kinds {
            let due = if *count <= WHOLE { *count } else { DRAWN };
            assert_eq!(*ran, due, "{kind:?}: faults run");
            assert_eq!(
                u64::try_from(held.len()).unwrap(),
                due,
                "{kind:?}: faults held"
            );
            if *count <= WHOLE {
                assert!(held.iter().copied().eq(0..*count), "{kind:?}");
            } else {
                for (n, index) in (0..).zip(held) {
                    assert!(stretch(*count, n).contains(index), "{kind:?}: {n} {index}");
                }
            }
        }
    }
}
