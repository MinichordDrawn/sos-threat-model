//! That every stop of boot's leaves its line, as one whole line, through a console as the
//! machine has one: `whole`'s buffer, handing each line out in one call. A hart's kernel's
//! stop leaves no line: it sends nothing (`edge.md`, "A hart that stops sends nothing").
//! Built for the tests alone.
//!
//! The reasons are the longest each kind of stop can give, not one sample of each: every
//! name, domain, place and writer, and the widest numbers; and a panic's message of any
//! length and shape.

use crate::begin::{Unbegun, Words};
use crate::harts::Number;
use crate::images::LAID;
use crate::mode::User;
use crate::start::Answer;
use crate::stop::{stop, Halt, Machine, Why};
use crate::table::Unbuilt;
use crate::text::Text;
use crate::whole::{self, Out, Whole, LINE_LEN};
use core::fmt::{self, Display, Write};
use core::panic::Location;
use sos_pages::pages::Unput;
use sos_pages::place::Place;
use sos_pages::store;
use sos_parts::address::Region;
use sos_parts::domain::Domain;
use sos_parts::map::{Name, Writer};
use sos_parts::page_table::Unfit;
use sos_parts::tables::{Doing, Row};
use sos_period::Fault;
use sos_types::{Hart, PartId, Seat, Side, PART_IDS};

/// What a line cut to fit says, just before its ending.
const CUT: &str = " ... (cut to fit)";

/// The way out of the console: every line it is handed, each one call.
struct Calls {
    text: Text,
    calls: usize,
}

impl Out for &mut Calls {
    fn line(&mut self, line: &[u8]) -> Result<(), whole::Refused> {
        self.calls += 1;
        self.text
            .write_str(core::str::from_utf8(line).unwrap())
            .unwrap();
        Ok(())
    }
}

/// A console as the machine has one, a line at a time through `whole`, on a hart whose
/// interrupts and timer are nothing here.
struct Console<'c> {
    whole: Whole<&'c mut Calls>,
}

impl Write for Console<'_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.whole.write_str(text)
    }
}

impl Halt for Console<'_> {
    fn interrupts_off(&mut self) {}
    fn timer_never(&mut self) {}
}

impl Machine for Console<'_> {
    fn shut_down(&mut self) {}
}

/// What reaches the firmware when boot stops for `why`.
fn through_the_console(why: Why) -> Calls {
    let mut calls = Calls {
        text: Text::new(),
        calls: 0,
    };
    let mut console = Console {
        whole: Whole::new(&mut calls),
    };
    stop(&mut console, why);
    calls
}

/// That `calls` is one whole line of the console: one call, at most the buffer's length,
/// one newline, at its end, after "stopping". Gives back the line.
fn one_whole_line<'c>(calls: &'c Calls, said: &dyn fmt::Debug) -> &'c str {
    let line = calls.text.as_str();
    assert_eq!(calls.calls, 1, "{said:?}: {line}");
    assert!(
        line.len() <= LINE_LEN,
        "{said:?}: {} bytes: {line}",
        line.len()
    );
    assert_eq!(line.matches('\n').count(), 1, "{said:?}: {line}");
    assert!(line.ends_with("stopping\n"), "{said:?}: {line}");
    line
}

/// A panic's message: `text`, `times` times over.
struct Repeated {
    text: &'static str,
    times: usize,
}

impl Display for Repeated {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        for _ in 0..self.times {
            out.write_str(self.text)?;
        }
        Ok(())
    }
}

#[test]
fn a_reason_longer_than_the_buffer_is_cut_to_fit_and_says_it_was_cut() {
    let message = Repeated {
        text: "a",
        times: 3 * LINE_LEN,
    };
    for at in [Some(Location::caller()), None] {
        let why = Why::Panic {
            at,
            message: &message,
        };
        let calls = through_the_console(why);
        let line = one_whole_line(&calls, &at);
        let mut cut = Text::new();
        writeln!(cut, "{CUT}; stopping").unwrap();
        assert!(line.ends_with(cut.as_str()), "{line}");
        assert!(line.contains("panicked"), "{line}");
        assert!(line.contains("aaaaaaaa"), "{line}");
    }
}

#[test]
fn a_newline_inside_a_reason_does_not_end_the_line() {
    let message = "assertion failed\n  left: 600\n right: 5\r\nend";
    let calls = through_the_console(Why::Panic {
        at: None,
        message: &message,
    });
    let line = one_whole_line(&calls, &message);
    assert!(
        line.ends_with("panicked: assertion failed   left: 600  right: 5  end; stopping\n"),
        "{line}"
    );
}

#[test]
fn a_panic_s_message_of_any_length_and_shape_stops_its_hart_with_one_whole_line() {
    for text in [
        "a",
        "\n",
        "\r",
        "é",
        "ab\ncd",
        "\u{1F600}",
        "; stopping\n",
        "",
    ] {
        for times in [
            0,
            1,
            2,
            100,
            LINE_LEN / 4,
            LINE_LEN / 2,
            LINE_LEN - 40,
            LINE_LEN - 20,
            LINE_LEN - 1,
            LINE_LEN,
            LINE_LEN + 1,
            5 * LINE_LEN,
        ] {
            let message = Repeated { text, times };
            for at in [Some(Location::caller()), None] {
                let why = Why::Panic {
                    at,
                    message: &message,
                };
                let calls = through_the_console(why);
                one_whole_line(&calls, &(text, times));
            }
        }
    }
}

#[test]
fn every_stop_s_line_fits_or_is_cut_for_the_longest_reason_each_kind_can_give() {
    let mut kinds = 0;
    every_longest(|why| {
        kinds += 1;
        let calls = through_the_console(why);
        let line = one_whole_line(&calls, &kinds);
        // Cut only where the text was full: what is kept is the room less at most the bytes
        // of one character, which did not fit whole.
        if let Some(kept) = line
            .strip_suffix("; stopping\n")
            .and_then(|line| line.strip_suffix(CUT))
        {
            assert!(kept.len() + 4 > crate::cut::ROOM, "{line}");
        }
    });
    assert!(kinds > 1000, "{kinds}");
}

/// Every kind of stop but a panic's, each with every value of its own that could make its
/// line longer: every name, domain, place, writer, cause and answer, and the widest
/// numbers.
fn every_longest(mut each: impl FnMut(Why)) {
    let max = u64::MAX;
    let words = Words::of(max, max, max);
    for why in [
        Why::Unscheduled,
        Why::RefusedTimer,
        Why::RefusedShutDown,
        Why::NoPages,
        Why::RefusedConsole,
        Why::Unheld(Number(max)),
        Why::DescriptionInPages { at: max },
        Why::DescriptionAmongPlaces { at: max },
    ] {
        each(why);
    }
    for hart in Hart::ALL {
        each(Why::NoRoutine(hart));
        for answer in [
            Answer::Success,
            Answer::AlreadyAvailable,
            Answer::InvalidParam,
            Answer::InvalidAddress,
            Answer::Failed,
            Answer::Other(i64::MIN),
        ] {
            each(Why::RefusedStart {
                hart,
                number: Number(max),
                answer,
            });
        }
    }
    for cause in (0..64)
        .chain((0..64).map(|cause| cause | 1 << 63))
        .chain([max])
    {
        each(Why::Trap {
            cause,
            at: max,
            value: max,
        });
    }
    for unbegun in [
        Unbegun::NoPiece,
        Unbegun::FirstPiece,
        Unbegun::Ahead { reading: max },
    ] {
        each(Why::Unbegun(words, unbegun));
    }
    for domain in Domain::users() {
        each(Why::NoWayIn(User::of(domain).unwrap()));
    }
    for domain in Domain::all() {
        let unfits = [
            Unfit::NotOnAPage,
            Unfit::Overflow,
            Unfit::TooManyTables { needs: usize::MAX },
            Unfit::NoSuchPage(usize::MAX),
        ]
        .into_iter()
        .chain(Region::ALL.map(Unfit::OutsideItsRegion));
        for unfit in unfits {
            each(Why::RefusedTable(Unbuilt::Unfit(domain, unfit)));
        }
    }
    let tables = Domain::all()
        .flat_map(|domain| (0..64).filter_map(move |nth| Place::of_table(domain, nth)));
    for place in Name::all().map(Place::of).chain(tables) {
        let refused = [
            sos_write::Refused::NotOnAWord,
            sos_write::Refused::NotItsLength,
            sos_write::Refused::Outside,
            sos_write::Refused::OneWord,
            sos_write::Refused::Meet,
        ]
        .map(|refused| Unput::Refused(place, refused));
        for unput in [
            Unput::NoPlace(place),
            Unput::NoPair(place),
            Unput::Meet(place),
        ]
        .into_iter()
        .chain(refused)
        {
            each(Why::RefusedTable(Unbuilt::Unput(unput)));
        }
    }
    let doings = Row::all().flat_map(|row| Side::ALL.map(|side| Doing::new(row, side)));
    let writers = Hart::ALL
        .map(Writer::Kernel)
        .into_iter()
        .chain(Seat::ALL.map(Writer::Observer))
        .chain(doings.map(Writer::Step))
        .chain([Writer::Nobody]);
    let mut every_writer = [None; 64];
    for (at, writer) in writers.enumerate() {
        every_writer[at] = Some(writer);
    }
    for name in Name::all() {
        each(Why::RefusedFill(name.into()));
        each(Why::RefusedReference(name.into()));
        for stop in [
            store::Stop::Outside(name),
            store::Stop::Refused(name),
            store::Stop::Meet(name),
            store::Stop::Period(Fault::WrongLength {
                name,
                length: usize::MAX,
            }),
        ] {
            each(Why::Stopped(words, stop));
        }
        for by in every_writer.into_iter().flatten() {
            each(Why::Stopped(
                words,
                store::Stop::Period(Fault::Refused { by, name }),
            ));
        }
    }
    for image in LAID {
        for found in [Some(u64::MAX), None] {
            each(Why::ImageNotAsBuilt {
                image,
                built: u64::MAX,
                found,
            });
        }
    }
    for found in [Some(u8::MAX), None] {
        each(Why::StackPastItsPages {
            at: usize::MAX,
            found,
        });
    }
    for fault in [
        Fault::NoView(PartId::new(PART_IDS - 1).unwrap()),
        Fault::NoFixed,
        Fault::Count,
    ] {
        each(Why::Stopped(words, store::Stop::Period(fault)));
    }
}
