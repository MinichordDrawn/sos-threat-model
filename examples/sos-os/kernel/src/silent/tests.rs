//! The reason as four registers, and back: every reason a kernel can stop for held to one
//! number and three words, each written out here from `edge.md` and the table's own rows,
//! and read back into the reason as far as the page says it is kept.

extern crate alloc;

use super::*;
use crate::as_laid::Wrong;
use crate::begin::Words;
use crate::built::{Found, Unlike};
use crate::first_page::{Act, Is, Part};
use crate::harts::Number;
use crate::images::Laid;
use crate::instruction::Register;
use crate::start::Answer;
use crate::table::Unbuilt;
use alloc::vec::Vec;
use core::panic::Location;
use sos_parts::domain::Domain;
use sos_parts::map::{Name, Writer};
use sos_parts::page_table::Unfit;
use sos_types::{Hart, PartId, Seat, Third};

/// A panic's message, which is lost.
const MESSAGE: &str = "a message the registers do not keep";

/// Every reason a kernel can stop for, with many values of each, and one of each reason only
/// boot stops for, each handed to `each` with what four registers keep of it, written out
/// here from `edge.md`: a trap's three words; a piece's three words, with the reading of one
/// ahead and the store's own reason lost; a user domain's place; a panic's place, its
/// message lost; and of every other reason its kind alone.
fn every_reason(mut each: impl FnMut(Why, Kept)) {
    let at = Location::caller();
    for (why, kind) in [
        (Why::Unscheduled, Kind::Unscheduled),
        (Why::RefusedShutDown, Kind::RefusedShutDown),
        (Why::RefusedTimer, Kind::RefusedTimer),
        (Why::RefusedConsole, Kind::RefusedConsole),
        (Why::NoPages, Kind::NoPages),
        (
            Why::Panic {
                at: None,
                message: &MESSAGE,
            },
            Kind::PanicNowhere,
        ),
    ] {
        each(why, Kept::Bare(kind));
    }
    for (cause, at, value) in [
        (2, 0x8020_1234, 0xFFFF),
        (13, 0x8020_5678, 0x4000_0000),
        (15, 0, u64::MAX),
        (u64::MAX, u64::MAX, u64::MAX),
        (1 << 63 | 9, 0x8026_0000, 0),
        (0, 0, 0),
    ] {
        each(
            Why::Trap { cause, at, value },
            Kept::Trap { cause, at, value },
        );
    }
    for (entry, place, period) in [(4, 3, 2), (0, 0, 0), (u64::MAX, u64::MAX, u64::MAX)] {
        let words = Words::of(entry, place, period);
        let unbegun = [
            (Unbegun::NoPiece, Kind::UnbegunNoPiece),
            (Unbegun::FirstPiece, Kind::UnbegunFirstPiece),
            (Unbegun::Ahead { reading: 7 }, Kind::UnbegunAhead),
            (Unbegun::Ahead { reading: u64::MAX }, Kind::UnbegunAhead),
        ]
        .map(|(unbegun, kind)| (Why::Unbegun(words, unbegun), kind));
        let name = Name::Round(Hart::H1);
        let stopped = [
            (store::Stop::Outside(name), Kind::StoppedOutside),
            (store::Stop::Refused(name), Kind::StoppedRefused),
            (store::Stop::Meet(name), Kind::StoppedMeet),
            (
                store::Stop::Period(Fault::WrongLength { name, length: 9 }),
                Kind::StoppedWrongLength,
            ),
            (
                store::Stop::Period(Fault::Refused {
                    by: Writer::Kernel(Hart::H2),
                    name,
                }),
                Kind::StoppedWriter,
            ),
            (
                store::Stop::Period(Fault::NoView(PartId::new(0).unwrap())),
                Kind::StoppedNoView,
            ),
            (store::Stop::Period(Fault::NoFixed), Kind::StoppedNoFixed),
            (store::Stop::Period(Fault::Count), Kind::StoppedCount),
            (
                store::Stop::Period(Fault::AnsweredMore { answered: 17 }),
                Kind::StoppedAnsweredMore,
            ),
            (store::Stop::Unanswered, Kind::StoppedUnanswered),
        ]
        .map(|(stop, kind)| (Why::Stopped(words, stop), kind));
        for (why, kind) in unbegun.into_iter().chain(stopped) {
            each(
                why,
                Kept::Piece {
                    kind,
                    entry,
                    place,
                    period,
                },
            );
        }
    }
    for (number, domain) in Domain::users().enumerate() {
        let user = User::of(domain).unwrap();
        let kept = |kind| Kept::User {
            kind,
            user: Some(number),
        };
        each(Why::NoWayIn(user), kept(Kind::NoWayIn));
        each(
            Why::ProgramNotLaid {
                user,
                absent: Absent::Unread,
            },
            kept(Kind::ProgramUnread),
        );
        each(
            Why::ProgramNotLaid {
                user,
                absent: Absent::NoImage,
            },
            kept(Kind::ProgramNoImage),
        );
    }
    each(
        Why::Panic {
            at: Some(at),
            message: &MESSAGE,
        },
        Kept::Panic {
            file: u64::try_from(at.file().as_ptr().addr()).unwrap(),
            length: u64::try_from(at.file().len()).unwrap(),
            line: at.line(),
            column: at.column(),
        },
    );
    for (why, kind) in boot_s_alone() {
        each(why, Kept::Bare(kind));
    }
}

/// One of each reason only boot stops for, with its row.
fn boot_s_alone() -> [(Why<'static>, Kind); 11] {
    let name = Name::Round(Hart::H2);
    [
        (Why::RefusedFill(name.into()), Kind::RefusedFill),
        (Why::RefusedReference(name.into()), Kind::RefusedReference),
        (
            Why::RefusedTable(Unbuilt::Unfit(
                Domain::HartKernel(Hart::H0),
                Unfit::Overflow,
            )),
            Kind::RefusedTable,
        ),
        (Why::Unheld(Number(7)), Kind::Unheld),
        (
            Why::DescriptionInPages { at: 0x9FE0_0000 },
            Kind::DescriptionInPages,
        ),
        (
            Why::DescriptionAmongPlaces { at: 0xA040_0000 },
            Kind::DescriptionAmongPlaces,
        ),
        (Why::NoRoutine(Hart::H2), Kind::NoRoutine),
        (
            Why::RefusedStart {
                hart: Hart::H3,
                number: Number(3),
                answer: Answer::AlreadyAvailable,
            },
            Kind::RefusedStart,
        ),
        (
            Why::KernelNotAsDesigned {
                hart: Hart::H1,
                wrong: Wrong::Page(Unlike {
                    at: 0x784,
                    part: Part::Act(Act::Six),
                    expected: Is::Number {
                        rd: Register::T1,
                        value: 1,
                    },
                    found: Found::Set {
                        rd: Register::T1,
                        value: Some(2),
                    },
                }),
            },
            Kind::KernelNotAsDesigned,
        ),
        (
            Why::ImageNotAsBuilt {
                image: Laid::Kernel(Hart::H1),
                built: 1,
                found: None,
            },
            Kind::ImageNotAsBuilt,
        ),
        (
            Why::StackPastItsPages {
                at: 4088,
                found: Some(0x30),
            },
            Kind::StackPastItsPages,
        ),
    ]
}

/// The table's rows, each number written out from `edge.md`'s order of reasons: the high
/// byte which reason, the low byte which kind of it.
#[test]
fn the_table_gives_each_row_its_own_number_written_out_here() {
    let written = [
        (Kind::RefusedShutDown, 0x0201),
        (Kind::RefusedTimer, 0x0301),
        (Kind::RefusedConsole, 0x0401),
        (Kind::NoPages, 0x0501),
        (Kind::Trap, 0x0601),
        (Kind::UnbegunNoPiece, 0x0701),
        (Kind::UnbegunFirstPiece, 0x0702),
        (Kind::UnbegunAhead, 0x0703),
        (Kind::NoWayIn, 0x0801),
        (Kind::StoppedOutside, 0x0901),
        (Kind::StoppedRefused, 0x0902),
        (Kind::StoppedMeet, 0x0903),
        (Kind::StoppedWrongLength, 0x0904),
        (Kind::StoppedWriter, 0x0905),
        (Kind::StoppedNoView, 0x0906),
        (Kind::StoppedNoFixed, 0x0907),
        (Kind::StoppedCount, 0x0908),
        (Kind::StoppedAnsweredMore, 0x0909),
        (Kind::StoppedUnanswered, 0x090A),
        (Kind::ProgramUnread, 0x0A01),
        (Kind::ProgramNoImage, 0x0A02),
        (Kind::Panic, 0x0B01),
        (Kind::PanicNowhere, 0x0B02),
        (Kind::Unscheduled, 0x0C01),
        (Kind::RefusedFill, 0x1001),
        (Kind::RefusedReference, 0x1101),
        (Kind::RefusedTable, 0x1201),
        (Kind::Unheld, 0x1301),
        (Kind::DescriptionInPages, 0x1401),
        (Kind::DescriptionAmongPlaces, 0x1501),
        (Kind::NoRoutine, 0x1601),
        (Kind::RefusedStart, 0x1701),
        (Kind::KernelNotAsDesigned, 0x1801),
        (Kind::ImageNotAsBuilt, 0x1901),
        (Kind::StackPastItsPages, 0x1A01),
    ];
    assert_eq!(Kind::ALL.len(), written.len());
    for (kind, (one, number)) in Kind::ALL.into_iter().zip(written) {
        assert_eq!((kind, kind.number()), (one, number));
    }
}

#[test]
fn no_two_rows_share_a_number_and_no_row_is_numbered_zero() {
    for (at, kind) in Kind::ALL.into_iter().enumerate() {
        assert_ne!(kind.number(), 0, "{kind:?}");
        for other in &Kind::ALL[at + 1..] {
            assert_ne!(kind.number(), other.number(), "{kind:?} {other:?}");
        }
    }
}

/// Each reason a kernel can stop for, as four registers, written out whole: its number, and
/// the three words it carries.
#[test]
fn each_reason_a_kernel_stops_for_is_one_number_and_three_words() {
    let words = Words::of(19, 1, 3);
    let user = User::Observer(Seat::Member(Third::Two));
    for (why, four) in [
        (Why::Unscheduled, [0x0C01, 0, 0, 0]),
        (Why::RefusedShutDown, [0x0201, 0, 0, 0]),
        (Why::RefusedTimer, [0x0301, 0, 0, 0]),
        (Why::RefusedConsole, [0x0401, 0, 0, 0]),
        (Why::NoPages, [0x0501, 0, 0, 0]),
        (
            Why::Trap {
                cause: 13,
                at: 0x8020_5678,
                value: 0x4000_0000,
            },
            [0x0601, 13, 0x8020_5678, 0x4000_0000],
        ),
        (Why::Unbegun(words, Unbegun::NoPiece), [0x0701, 19, 1, 3]),
        (
            Why::Unbegun(words, Unbegun::Ahead { reading: 99 }),
            [0x0703, 19, 1, 3],
        ),
        (Why::NoWayIn(user), [0x0801, 3, 0, 0]),
        (
            Why::Stopped(words, store::Stop::Refused(Name::Round(Hart::H1))),
            [0x0902, 19, 1, 3],
        ),
        (
            Why::Stopped(words, store::Stop::Period(Fault::Count)),
            [0x0908, 19, 1, 3],
        ),
        (
            Why::Stopped(
                words,
                store::Stop::Period(Fault::AnsweredMore { answered: 40 }),
            ),
            [0x0909, 19, 1, 3],
        ),
        (
            Why::Stopped(words, store::Stop::Unanswered),
            [0x090A, 19, 1, 3],
        ),
        (
            Why::ProgramNotLaid {
                user: User::Observer(Seat::Coordinator),
                absent: Absent::NoImage,
            },
            [0x0A02, 0, 0, 0],
        ),
        (
            Why::Panic {
                at: None,
                message: &MESSAGE,
            },
            [0x0B02, 0, 0, 0],
        ),
    ] {
        assert_eq!(registers(&why).four(), four);
        assert_eq!(registers(&why).number(), four[0]);
        assert_eq!(registers(&why).words(), [four[1], four[2], four[3]]);
    }
    let at = Location::caller();
    let panicked = registers(&Why::Panic {
        at: Some(at),
        message: &MESSAGE,
    });
    assert_eq!(
        panicked.four(),
        [
            0x0B01,
            u64::try_from(at.file().as_ptr().addr()).unwrap(),
            u64::try_from(at.file().len()).unwrap(),
            u64::from(at.line()) << 32 | u64::from(at.column()),
        ]
    );
}

/// Every reason has a row, and every row is some reason's: the table holds no row that no
/// reason gives, and each reason's number is its row's.
#[test]
fn every_reason_s_number_is_its_row_s_and_every_row_is_some_reason_s() {
    let mut reached = Vec::new();
    every_reason(|why, kept| {
        let kind = match kept {
            Kept::Bare(kind) | Kept::Piece { kind, .. } | Kept::User { kind, .. } => kind,
            Kept::Trap { .. } => Kind::Trap,
            Kept::Panic { .. } => Kind::Panic,
        };
        assert_eq!(registers(&why).number(), kind.number(), "{kind:?}");
        if !reached.contains(&kind) {
            reached.push(kind);
        }
    });
    for kind in Kind::ALL {
        assert!(reached.contains(&kind), "{kind:?} is no reason's row");
    }
}

/// Reading the four back gives the reason again, as far as `edge.md` says it is kept.
#[test]
fn every_reason_reads_back_as_far_as_its_registers_keep_it() {
    let mut count = 0;
    every_reason(|why, kept| {
        assert_eq!(read(registers(&why).four()), Some(kept));
        count += 1;
    });
    // Six reasons that carry nothing, six traps, fourteen kinds of a piece at three sets of
    // words, three of a user domain for each of the six, a panic, and boot's eleven.
    assert_eq!(count, 6 + 6 + 14 * 3 + 3 * 6 + 1 + 11);
}

/// Two reasons the page tells apart never share four registers that read back alike: a
/// reason's kind is in its number, so of two of different kinds the numbers differ.
#[test]
fn two_reasons_of_different_rows_never_share_a_number() {
    let mut numbers: Vec<(u64, Kind)> = Vec::new();
    every_reason(|why, kept| {
        let number = registers(&why).number();
        let kind = Kind::ALL.into_iter().find(|kind| kind.number() == number);
        let kept_kind = match kept {
            Kept::Bare(kind) | Kept::Piece { kind, .. } | Kept::User { kind, .. } => kind,
            Kept::Trap { .. } => Kind::Trap,
            Kept::Panic { .. } => Kind::Panic,
        };
        assert_eq!(kind, Some(kept_kind));
        numbers.push((number, kept_kind));
    });
    for (number, kind) in &numbers {
        for (other, other_kind) in &numbers {
            assert_eq!(number == other, kind == other_kind);
        }
    }
}

/// Four registers that hold no reason read back as none: a number that is no row, and a
/// row's words that its shape does not carry and that are not zero, or a user domain's
/// place past the last.
#[test]
fn registers_that_hold_no_reason_read_back_as_none() {
    let users = u64::try_from(crate::first_table::ENTERED).unwrap();
    for four in [
        [0, 0, 0, 0],
        [0x0100, 0, 0, 0],
        [0x0101, 0, 0, 0],
        [0x0D01, 0, 0, 0],
        [u64::MAX, 0, 0, 0],
        [0x0C01, 1, 0, 0],
        [0x0C01, 0, 0, 1],
        [0x0B02, 0, 1, 0],
        [0x1001, 7, 0, 0],
        [0x0801, users, 0, 0],
        [0x0801, users + 1, 0, 0],
        [0x0801, 0, 1, 0],
        [0x0A01, 2, 0, 1],
        [0x0801, u64::MAX - 1, 0, 0],
    ] {
        assert_eq!(read(four), None, "{four:x?}");
    }
    // A user domain with no place, as the stop's line says of one, is kept as such.
    assert_eq!(
        read([0x0801, u64::MAX, 0, 0]),
        Some(Kept::User {
            kind: Kind::NoWayIn,
            user: None
        })
    );
}

/// What four registers read back as, said in one line, written out here.
#[test]
fn what_the_four_read_back_as_is_said_in_one_line() {
    extern crate alloc;
    use alloc::string::ToString;
    for (four, said) in [
        (
            [0x0C01, 0, 0, 0],
            "the clock named an entry the schedule does not hold",
        ),
        (
            [0x0201, 0, 0, 0],
            "the firmware refused to shut the machine down",
        ),
        (
            [0x0601, 13, 0x8020_5678, 0x4000_0000],
            "trap: a load page fault on address 0x40000000, running at 0x80205678",
        ),
        (
            [0x0601, 2, 0x8020_1234, 0xFFFF],
            "trap: an illegal instruction, value 0xffff, running at 0x80201234",
        ),
        (
            [0x0701, 99, 1, 3],
            "words that name no piece: entry 99, place 1, period 3",
        ),
        (
            [0x0902, 19, 0, 4],
            "the store stopped a piece: a place write refused: entry 19, place 0, period 4",
        ),
        (
            [0x0801, 3, 0, 0],
            "no way into a user domain: user domain 3",
        ),
        (
            [0x090A, 0, 0, 7],
            "the firmware gave the drain no count: entry 0, place 0, period 7",
        ),
        (
            [0x0B01, 0x8026_1000, 40, 77 << 32 | 9],
            "panicked at line 77, column 9, of the file whose name lies at 0x80261000, 40 \
             bytes; its message lost",
        ),
        (
            [0x1A01, 0, 0, 0],
            "boot's alone: boot's stack ran past its pages",
        ),
    ] {
        assert_eq!(read(four).unwrap().to_string(), said, "{four:x?}");
    }
    for kind in Kind::ALL {
        let said = kind.said();
        assert!(!said.is_empty() && !said.contains('\n'), "{kind:?}");
    }
}

/// A row's shape is what its reason carries: a trap the three words of a trap, every row of
/// a piece the three of a piece, every row of a user domain one word, a panic at a place its
/// place, and every other row nothing.
#[test]
fn each_row_s_shape_is_what_its_reason_carries() {
    for kind in Kind::ALL {
        let want = match kind {
            Kind::Trap => Shape::Trap,
            Kind::UnbegunNoPiece
            | Kind::UnbegunFirstPiece
            | Kind::UnbegunAhead
            | Kind::StoppedOutside
            | Kind::StoppedRefused
            | Kind::StoppedMeet
            | Kind::StoppedWrongLength
            | Kind::StoppedWriter
            | Kind::StoppedNoView
            | Kind::StoppedNoFixed
            | Kind::StoppedCount
            | Kind::StoppedAnsweredMore
            | Kind::StoppedUnanswered => Shape::Piece,
            Kind::NoWayIn | Kind::ProgramUnread | Kind::ProgramNoImage => Shape::User,
            Kind::Panic => Shape::Panic,
            _ => Shape::Bare,
        };
        assert_eq!(kind.shape(), want, "{kind:?}");
    }
}
