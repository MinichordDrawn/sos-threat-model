//! The tests of which piece is an observer's: at every reading of one period, and at the
//! first and last reading of each slice of two more, each observer is given the piece its
//! hart runs in its domain in that slice, by the table of `programs.md`, "A period, with a
//! program", and nothing elsewhere; and each OS member, and each observer of the program's
//! ring, the program's piece in its domain there.

use super::*;
use crate::readings::{edges, first};
use sos_clock::{start_of, Reading, Slice, SLICES, THIS_BUILD};
use sos_period::program::ProgramPiece;
use sos_types::{Third, Tick, OBSERVERS};

/// How many slices a period has, as a count of places: fourteen, by `programs.md`'s table,
/// the in slice first.
const SLICE_PLACES: usize = 14;

/// The slice of each hart's repair, H0 to H3, by `programs.md`'s table: after the in slice,
/// the two first looks, the work of the one row and the program's, the out slice, the two
/// second looks, the vote and the record.
const REPAIRS: [usize; 4] = [10, 11, 12, 13];

/// The slice of the first look: after the in slice, H0's drain's.
const FIRST: usize = 1;

/// The slice of the program's first look: after the first look.
const PROGRAM_FIRST: usize = 2;

/// The slice of the second look: after the in slice, the two first looks, the two works and
/// the out slice.
const SECOND: usize = 6;

/// The slice of the program's second look: after the second look.
const PROGRAM_SECOND: usize = 7;

/// The piece the observer in `seat` is given in the slice at `place`, from `programs.md`'s
/// table and the table of pieces in `spaces.md`, written out here apart from `mine`: its
/// first look in the second slice, its second look in the seventh, a member's step 4 in its
/// hart's repair slice, and nothing in any other slice, the in slice and the program's
/// among them. The coordinator is not entered in repair.
fn given(seat: Seat, place: usize) -> Option<Piece> {
    match (place, seat) {
        (FIRST, _) => Some(Piece::FirstLook(seat)),
        (SECOND, _) => Some(Piece::SecondLook(seat)),
        (_, Seat::Member(me)) if place == REPAIRS[seat.hart().index()] => {
            Some(Piece::MemberRepair(me))
        }
        _ => None,
    }
}

/// For each seat, in the order of `Seat::ALL`, the piece it is given in each slice of a
/// period that runs.
fn by_slice() -> [[Option<Piece>; SLICE_PLACES]; OBSERVERS] {
    let mut want = [[None; SLICE_PLACES]; OBSERVERS];
    for (seat, row) in Seat::ALL.into_iter().zip(&mut want) {
        for (place, piece) in row.iter_mut().enumerate() {
            *piece = given(seat, place);
        }
    }
    want
}

/// What `mine` gives `seat` at `reading`, as the piece and its period's number.
fn got(seat: Seat, reading: u64) -> Option<(Piece, u64)> {
    mine(seat, Reading::from_counter(reading)).map(|mine| (mine.piece(), mine.now().tick().get()))
}

#[test]
fn the_table_of_pieces_gives_each_observer_its_two_looks_and_each_member_its_step_4() {
    let want = by_slice();
    let counts = want.map(|row| row.iter().flatten().count());
    assert_eq!(counts, [2, 3, 3, 3]);
    assert_eq!(SLICE_PLACES, usize::try_from(SLICES).unwrap());
}

/// Holds that at every reading of period 1 the observer in `seat` is given the piece the
/// table gives it in that reading's slice, and nothing elsewhere. Gives back how many
/// readings gave it a piece. One test for each seat, so the harness runs the four side by
/// side.
fn every_reading_of_a_period(seat: Seat) -> u64 {
    let row = by_slice()[seat.index()];
    let period = 1;
    let start = start_of(Tick::new(period));
    let mut given = 0;
    // The slice, walked here: each slice's every count, from where the clock's table says
    // it starts to where it ends.
    for (slice, place) in Slice::every().zip(0..) {
        for into in THIS_BUILD.start(slice)..THIS_BUILD.end(slice) {
            let want = row[place].map(|piece| (piece, period));
            let got = got(seat, start + into);
            assert_eq!(got, want, "{seat:?} at {into} into period {period}");
            given += u64::from(got.is_some());
        }
    }
    given
}

/// How many counts the slices at `places` last together, by this build's clock.
fn long(places: &[usize]) -> u64 {
    places
        .iter()
        .map(|place| Slice::every().nth(*place).unwrap())
        .map(|slice| THIS_BUILD.end(slice) - THIS_BUILD.start(slice))
        .sum()
}

#[test]
fn at_every_reading_of_a_period_the_coordinator_is_given_its_two_looks_in_their_slices_alone() {
    assert_eq!(
        every_reading_of_a_period(Seat::Coordinator),
        long(&[FIRST, SECOND])
    );
}

#[test]
fn at_every_reading_of_a_period_member_0_is_given_its_looks_and_step_4_in_their_slices_alone() {
    let seat = Seat::Member(Third::Zero);
    assert_eq!(
        every_reading_of_a_period(seat),
        long(&[FIRST, SECOND, REPAIRS[1]])
    );
}

#[test]
fn at_every_reading_of_a_period_member_1_is_given_its_looks_and_step_4_in_their_slices_alone() {
    let seat = Seat::Member(Third::One);
    assert_eq!(
        every_reading_of_a_period(seat),
        long(&[FIRST, SECOND, REPAIRS[2]])
    );
}

#[test]
fn at_every_reading_of_a_period_member_2_is_given_its_looks_and_step_4_in_their_slices_alone() {
    let seat = Seat::Member(Third::Two);
    assert_eq!(
        every_reading_of_a_period(seat),
        long(&[FIRST, SECOND, REPAIRS[3]])
    );
}

#[test]
fn in_period_0_no_observer_is_given_anything_at_the_first_or_last_reading_of_any_slice() {
    let mut asked = 0;
    for (_, reading) in edges(0) {
        for seat in Seat::ALL {
            assert_eq!(got(seat, reading), None, "{seat:?} at {reading}");
            for program in [Program::Observer(seat), Program::ProgramObserver(seat)] {
                let reading = Reading::from_counter(reading);
                assert_eq!(program_mine(program, reading), None, "{program:?}");
            }
            asked += 1;
        }
    }
    assert_eq!(asked, 2 * SLICE_PLACES * OBSERVERS);
}

#[test]
fn in_a_late_period_each_observer_is_given_its_piece_at_the_first_and_last_reading_of_a_slice() {
    let want = by_slice();
    // The last whole period of the counter.
    let period = u64::MAX / THIS_BUILD.period_len() - 1;
    let mut given = 0;
    for (place, reading) in edges(period) {
        for (seat, row) in Seat::ALL.into_iter().zip(&want) {
            let want = row[place].map(|piece| (piece, period));
            assert_eq!(got(seat, reading), want, "{seat:?} at {reading}");
            given += usize::from(want.is_some());
        }
    }
    assert_eq!(given, 2 * 11);
}

#[test]
fn every_observer_s_looks_are_given_at_one_edge_the_four_at_once() {
    let start = first(3, FIRST);
    for seat in Seat::ALL {
        // The in slice, before it, is H0's drain's, and no observer's.
        assert_eq!(got(seat, start_of(Tick::new(3))), None, "{seat:?}");
        let look = got(seat, start);
        let second = got(seat, first(3, SECOND));
        assert_eq!(look, Some((Piece::FirstLook(seat), 3)), "{seat:?}");
        assert_eq!(second, Some((Piece::SecondLook(seat), 3)), "{seat:?}");
    }
}

#[test]
fn a_member_s_step_4_is_in_its_hart_s_repair_slice_and_the_coordinator_has_none_there() {
    let repair = |hart: usize| first(3, REPAIRS[hart]);
    for seat in Seat::ALL {
        assert_eq!(got(seat, repair(0)), None, "{seat:?}");
    }
    for (hart, me) in (1..).zip(Third::ALL) {
        let at = repair(hart);
        assert_eq!(
            got(Seat::Member(me), at),
            Some((Piece::MemberRepair(me), 3))
        );
        for other in Seat::ALL
            .into_iter()
            .filter(|seat| *seat != Seat::Member(me))
        {
            assert_eq!(got(other, at), None, "{other:?}");
        }
    }
}

/// The piece of the program's entries `program` is given at the reading `into` counts into
/// the slice at `place` of a period, written out here from `programs.md`'s table apart from
/// `program_mine`: an OS member its entry for the program in the first half of the
/// program's first look, and its references in its hart's repair slice; an observer of the
/// program's ring its first look in the program's first look, the coordinator's in the
/// whole slice and a member's in its second half, and its second look in the program's
/// second look; and nothing elsewhere (`records/briefs/135`).
fn program_given(program: Program, place: usize, into: u64) -> Option<ProgramPiece> {
    let slice = Slice::every().nth(place).unwrap();
    let long = THIS_BUILD.end(slice) - THIS_BUILD.start(slice);
    let first_half = 2 * into < long;
    match (program, place) {
        (Program::Observer(Seat::Member(me)), PROGRAM_FIRST) if first_half => {
            Some(ProgramPiece::About(me))
        }
        (Program::Observer(seat @ Seat::Member(me)), _)
            if place == REPAIRS[seat.hart().index()] =>
        {
            Some(ProgramPiece::References(me))
        }
        (Program::ProgramObserver(seat @ Seat::Coordinator), PROGRAM_FIRST) => {
            Some(ProgramPiece::FirstLook(seat))
        }
        (Program::ProgramObserver(seat), PROGRAM_FIRST) if !first_half => {
            Some(ProgramPiece::FirstLook(seat))
        }
        (Program::ProgramObserver(seat), PROGRAM_SECOND) => Some(ProgramPiece::SecondLook(seat)),
        _ => None,
    }
}

/// Every OS member's program and every observer of the program's ring, and the two steps'
/// and the program's step's programs, which are given none.
fn programs() -> impl Iterator<Item = Program> {
    Seat::ALL
        .map(Program::Observer)
        .into_iter()
        .chain(Seat::ALL.map(Program::ProgramObserver))
        .chain([Program::ProgramStep])
}

#[test]
fn at_the_edges_and_middles_of_each_slice_each_observer_is_given_its_piece_of_the_program_s_alone()
{
    let period = 3;
    let start = start_of(Tick::new(period));
    let mut given = 0;
    for (slice, place) in Slice::every().zip(0..) {
        let long = THIS_BUILD.end(slice) - THIS_BUILD.start(slice);
        let middle = long.div_ceil(2);
        for into in [0, 1, middle - 1, middle, long - 1] {
            let reading = Reading::from_counter(start + THIS_BUILD.start(slice) + into);
            for program in programs() {
                let want = program_given(program, place, into);
                let got = program_mine(program, reading).map(|mine| {
                    assert_eq!(mine.now().tick().get(), period);
                    mine.piece()
                });
                assert_eq!(got, want, "{program:?} at {into} into slice {place}");
                given += usize::from(want.is_some());
            }
        }
    }
    // The three members' entries for the program in two readings of a half, the
    // coordinator's first look in five and the members' in three, the four second looks in
    // five, and the three members' references in five.
    assert_eq!(given, 3 * 2 + 5 + 3 * 3 + 4 * 5 + 3 * 5);
}

/// A piece of a program's entries a user program may run is one in an observer's domain:
/// an observer of the program's ring's look, an OS member's entry for the program or its
/// references; never a kernel's piece, nor the program's step, which reads no clock.
#[test]
fn a_piece_of_a_program_s_an_observer_runs_is_a_look_or_an_os_member_s_and_no_other() {
    use sos_period::program::Call;
    let now = Period::new(Tick::new(3)).unwrap();
    for seat in Seat::ALL {
        for piece in [
            ProgramPiece::FirstLook(seat),
            ProgramPiece::SecondLook(seat),
        ] {
            let mine = ProgramMine::of(piece, now).unwrap();
            assert_eq!((mine.piece(), mine.now()), (piece, now));
        }
    }
    for me in Third::ALL {
        for piece in [ProgramPiece::About(me), ProgramPiece::References(me)] {
            assert!(ProgramMine::of(piece, now).is_some(), "{piece:?}");
        }
    }
    let hart = sos_types::Hart::H1;
    for piece in [
        ProgramPiece::CheckAndFill,
        ProgramPiece::Step,
        ProgramPiece::Copy(Call::InFirstHalf),
        ProgramPiece::Vote(hart),
        ProgramPiece::Record(hart),
        ProgramPiece::Repair(hart),
    ] {
        assert_eq!(ProgramMine::of(piece, now), None, "{piece:?}");
    }
}
