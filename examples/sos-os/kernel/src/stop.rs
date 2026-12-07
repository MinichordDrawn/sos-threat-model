//! How boot and a hart's kernel stop, and the line boot stops with. `standards.md`, "Never
//! past a fault"; `design.md`, "What nothing watches": a hart that stops is started again by
//! nothing; `edge.md`, "The device, and its hart": a hart that stops sends nothing.
//!
//! [`stop`] is the one way boot stops the machine, and [`stop_hart`] the one way a hart's
//! kernel stops its hart. Boot's turns interrupts off first, before any byte, so no trap of
//! the timer can end a stop part way and begin a slice again; sets its timer to an edge that
//! never comes, by its own instructions; prints its line; and shuts the machine down. Its
//! line is private to this module, and [`stop`] is the only way to it. It always leaves its
//! line, as one line: it writes it through a `cut::Cut`, so a reason too long for the
//! console's buffer is cut to fit and says it was cut, and a newline inside a reason, which
//! only a panic's message can hold, is a space. Every line ends with "stopping".
//!
//! A hart's kernel's stop is handed its interrupts closed, the value only its closing makes
//! (`records/briefs/65`, decided 4), and the hart it stops is the one its machine says, by
//! `routine::Whose`: it is handed no hart (decided 1). It sets the hart's timer to the clock's
//! own `EdgeAt::NEVER`, a value of the one type its timer takes (decided 5), so the wait the
//! hart ends in does not come back for a timer that has fired or was never set; and it gives
//! back a [`Silent`]: the interrupts closed, and the four registers the silent stop loads,
//! `silent::registers` of the reason. It writes nothing: its machine, [`Stops`], is no
//! console, so a hart that stops sends nothing (`edge.md`, "A hart that stops sends
//! nothing"). The kernel hands the `Silent` to the one routine every stop of its own code on
//! its stack ends in, the silent stop of its first code page.
//!
//! The run ends where H0's send asks it, and nowhere else (`records/briefs/115`, decided 1
//! and 2): the order makes the end of the run, `order::RunEnds`, of the send's end asked, and
//! [`end`] takes it: the device's hart's kernel asks the firmware to shut the machine down,
//! by the place of the end of the run in its first code page, and prints nothing. The
//! firmware's call comes back only where it refused, and then the hart stops silent, for
//! that reason. No count of periods stops a hart.

use crate::as_laid::WrongAsLaid;
use crate::begin::{Unbegun, Words};
use crate::below;
use crate::cause::{named, Cause};
use crate::cut::{Cut, Ending};
use crate::harts::Number;
use crate::held;
use crate::images::{Laid, PROGRAMS};
use crate::loaded::Absent;
use crate::mode::User;
use crate::named::Named;
use crate::order::RunEnds;
use crate::routine::Whose;
use crate::silent::{self, Registers};
use crate::start::Answer;
use crate::table::Unbuilt;
use core::fmt::{self, Display, Write};
use core::panic::Location;
use sos_clock::EdgeAt;
use sos_pages::store;
use sos_types::Hart;

/// Why the kernel stops. Every stop is one of these.
#[derive(Clone, Copy)]
pub enum Why<'a> {
    /// The clock named an entry the schedule does not hold, which `period`'s tests hold it
    /// never does.
    Unscheduled,
    /// Boot could not fill this name's place, the kernel's scope's or the program's.
    RefusedFill(Named),
    /// Boot could not copy a real thing to this reference of it, the kernel's scope's or
    /// the program's.
    RefusedReference(Named),
    /// Boot could not build every domain's page table.
    RefusedTable(Unbuilt),
    /// The firmware refused to set the timer.
    RefusedTimer,
    /// The firmware refused to shut the machine down: asked by the device's hart at the
    /// end of the run its send asked, its call came back (`edge.md`, "A call the firmware refuses stops H0").
    RefusedShutDown,
    /// `write` refused to make the kernel's pages where the view says they begin.
    NoPages,
    /// The console refused a line. Its line is tried all the same, and may be refused too.
    RefusedConsole,
    /// The hart trapped for a reason that is not the timer: the cause the machine gives,
    /// the address it was at, and the value the machine gives with it.
    Trap {
        /// Why the hart trapped, as `scause` holds it.
        cause: u64,
        /// The address it was at, as `sepc` holds it.
        at: u64,
        /// The value the machine gives with it, as `stval` holds it.
        value: u64,
    },
    /// The routine between two pieces was handed words that are of no piece the clock
    /// could name, for this reason.
    Unbegun(Words, Unbegun),
    /// The registers to enter this user domain, or the first table it must hold, could not
    /// be worked out from `parts`.
    NoWayIn(User),
    /// The store stopped the kernel's own piece that these words name, or its comparison
    /// with the references before the user piece they name, for this reason: the kernel's
    /// map, table or writer found wrong.
    Stopped(Words, store::Stop),
    /// The kernel panicked: where, if the language says, and what it said.
    Panic {
        /// Where the panic was.
        at: Option<&'a Location<'a>>,
        /// What it said.
        message: &'a dyn Display,
    },
    /// The firmware handed a hart this number, which the data of the harts does not hold.
    Unheld(Number),
    /// The firmware says the machine's description lies at this address, inside a block
    /// that holds pages.
    DescriptionInPages {
        /// Where the firmware says it lies.
        at: u64,
    },
    /// `parts` gives this hart's kernel's routine no place in the machine's memory, so boot
    /// cannot ask the firmware to start the hart there.
    NoRoutine(Hart),
    /// The firmware says the machine's description lies at this address, in a block that
    /// holds no page but not past every place a page has: at a place some page has in its
    /// own block, or below one.
    DescriptionAmongPlaces {
        /// Where the firmware says it lies.
        at: u64,
    },
    /// The firmware did not start a hart it was asked to start.
    RefusedStart {
        /// The hart asked for.
        hart: Hart,
        /// The machine's number for it, which the firmware was asked by.
        number: Number,
        /// What the firmware answered.
        answer: Answer,
    },
    /// A user program is not in its pages, as boot or a begun kernel looked.
    ProgramNotLaid {
        /// The user domain whose program it is: the first found not there.
        user: User,
        /// Why it is not there.
        absent: Absent,
    },
    /// A hart's kernel is not, where it lies, the kernel as designed for the hart whose
    /// pages those are, as boot read it (`as_laid`).
    KernelNotAsDesigned {
        /// The hart whose pages they are: the first found not to hold its kernel as designed.
        hart: Hart,
        /// Where, and what was found there.
        wrong: WrongAsLaid,
    },
    /// An image boot was laid with is not, where it lies, the one its build laid: the number
    /// its pages give is not the one its build worked out from the file it laid (`held`).
    ImageNotAsBuilt {
        /// The image: the first found not as built, in the order they are laid.
        image: Laid,
        /// The number its build worked out from the file it laid.
        built: u64,
        /// The number its pages give where they lie, or `None` where they could not be lent.
        found: Option<u64>,
    },
    /// Boot's stack ran past its pages: as boot's last act before it leaves, a byte of the
    /// page below its stack is not the pattern its first act laid there (`below`).
    StackPastItsPages {
        /// The first place in the page that is not the pattern.
        at: usize,
        /// What it holds, or `None` where it could not be read.
        found: Option<u8>,
    },
}

/// What boot's stopping needs of its hart: a console to write the line to, its interrupts
/// turned off, and its timer set to an edge that never comes.
pub trait Halt: Write {
    /// Turns interrupts off, so that no trap of the timer is taken again.
    fn interrupts_off(&mut self);

    /// Sets the hart's timer past every reading the counter reaches, so its flag goes down
    /// and stays down, and the hart's wait does not come back for it (`harts.md`, "A hart
    /// that stops").
    fn timer_never(&mut self);
}

/// What boot's stopping of the machine needs: what stopping its hart needs, and the machine
/// shut down.
pub trait Machine: Halt {
    /// Shuts the machine down. It comes back only if the machine refused.
    fn shut_down(&mut self);
}

/// Boot's stop, for `why`: interrupts off, the timer set to never, then the line, then the
/// machine shut down. A byte the console refuses ends the line there, and the machine is
/// shut down all the same.
pub fn stop(machine: &mut impl Machine, why: Why) {
    machine.interrupts_off();
    machine.timer_never();
    machine_line(machine, why);
    machine.shut_down();
}

/// What a hart's kernel's stop needs of its machine, which has closed its interrupts
/// already: which hart it is, its timer, and the place of the end of the run. It is no
/// console: a hart that stops sends nothing, so its stop has nothing to write a line to.
///
/// ```compile_fail,E0599
/// use core::fmt::Write;
/// use sos_kernel::stop::Stops;
///
/// fn with_a_line<S: Stops>(hart: &mut S) {
///     let _ = hart.write_str("stopping\n");
/// }
/// ```
pub trait Stops: Whose {
    /// Interrupts closed: what the kernel's closing gives, and nothing else.
    type Closed;

    /// Sets the hart's timer to interrupt it when the counter reaches `at`, an edge the
    /// clock reckoned, with interrupts closed. A refusal is not said: the hart is stopping
    /// already, with interrupts off, and its silent stop follows; a timer left as it was can
    /// only make a wait come back, which the silent stop's wait takes back to waiting.
    fn set_timer(&mut self, closed: &Self::Closed, at: EdgeAt);

    /// Asks for the machine to be shut down, by the place of the end of the run in the
    /// kernel's first code page: the firmware's call in the kernel of the device's hart,
    /// which comes back only if it refused, and a stop on no stack in every other. Asked of
    /// the device's hart's kernel alone.
    fn shut_down(&mut self, closed: &Self::Closed);
}

/// A hart stopped, silent: its interrupts closed, and the four registers the silent stop
/// loads. Made only by [`stop_hart`], from a reason, and neither `Copy` nor `Clone`: what a
/// kernel hands its silent stop is what its stop gave.
///
/// ```compile_fail,E0451
/// use sos_kernel::silent::Registers;
/// use sos_kernel::stop::Silent;
///
/// fn by_hand<C>(closed: C, registers: Registers) -> Silent<C> {
///     Silent { closed, registers }
/// }
/// ```
#[derive(Debug)]
pub struct Silent<C> {
    /// Interrupts closed, as the stop was handed them.
    closed: C,
    /// The four registers, of the reason the hart stopped for.
    registers: Registers,
}

impl<C> Silent<C> {
    /// The interrupts closed and the four registers, for the silent stop.
    pub fn parts(self) -> (C, Registers) {
        (self.closed, self.registers)
    }
}

/// Stops the hart whose kernel `hart` is, for `why`, its interrupts `closed`: first its
/// timer set to the edge that never comes, the clock's `EdgeAt::NEVER`; then it gives back
/// the four registers of the reason, `silent::registers`, with the interrupts, for the
/// silent stop, and writes nothing. No reason asks for the machine to be shut down: only
/// the end of the run does, [`end`].
///
/// It is handed no hart, and does not close interrupts: it takes them closed.
///
/// ```compile_fail,E0061
/// use sos_kernel::stop::{stop_hart, Stops, Why};
/// use sos_types::Hart;
///
/// fn as_h0<S: Stops>(hart: &mut S, closed: S::Closed) {
///     stop_hart(hart, Hart::H0, closed, Why::RefusedTimer)
/// }
/// ```
///
/// ```compile_fail,E0061
/// use sos_kernel::stop::{stop_hart, Stops, Why};
///
/// fn with_interrupts_as_they_are<S: Stops>(hart: &mut S) {
///     stop_hart(hart, Why::RefusedTimer)
/// }
/// ```
pub fn stop_hart<S: Stops>(hart: &mut S, closed: S::Closed, why: Why) -> Silent<S::Closed> {
    hart.set_timer(&closed, EdgeAt::NEVER);
    Silent {
        closed,
        registers: silent::registers(&why),
    }
}

/// Ends the run, on the hart whose kernel `hart` is, as `ends` asks: the end of the run,
/// which the order makes only of a send's end that asks it, on the device's hart, with its
/// interrupts closed (`records/briefs/115`, decided 1). First the timer is set to the edge
/// that never comes; then the machine is asked to shut down, by the place of the end of the
/// run in the kernel's first code page. That comes back only where the firmware refused:
/// the hart then stops silent for that refusal, `Why::RefusedShutDown`, and writes nothing.
///
/// Nothing else asks for the shutdown: a `RunEnds` is made only by the order.
pub fn end<S: Stops>(hart: &mut S, ends: RunEnds<S::Closed>) -> Silent<S::Closed> {
    let closed = ends.closed();
    hart.set_timer(&closed, EdgeAt::NEVER);
    hart.shut_down(&closed);
    Silent {
        closed,
        registers: silent::registers(&Why::RefusedShutDown),
    }
}

/// Writes the line the machine stops with for `why`, to `out`.
fn machine_line(out: &mut impl Write, why: Why) {
    let mut line = Cut::new();
    let _ = reason(&mut line, why);
    let _ = line.end(out, Ending::AfterReason);
}

/// Writes why the kernel stops, for `why`: its line before "; stopping". Each stop
/// writes it into a [`Cut`], which never refuses, so a message that ends in an error,
/// which only a panic's can, still leaves its line, ended where the error came.
fn reason(out: &mut impl Write, why: Why) -> fmt::Result {
    match why {
        Why::Unscheduled => write!(out, "the clock named an entry the schedule does not hold"),
        Why::RefusedFill(name) => write!(out, "boot could not fill {name:?}"),
        Why::RefusedReference(name) => {
            write!(out, "boot could not copy to {name:?}")
        }
        Why::RefusedTable(unbuilt) => {
            write!(out, "boot could not build the page tables: {unbuilt:?}")
        }
        Why::RefusedTimer => write!(out, "the firmware refused to set the timer"),
        Why::RefusedShutDown => write!(out, "the firmware refused to shut the machine down"),
        Why::NoPages => write!(out, "the kernel's pages could not be made"),
        Why::RefusedConsole => write!(out, "the console refused a line"),
        // What it was, the address it faulted on where it is a fault of an address, and
        // where it was running.
        Why::Trap { cause, at, value } => match named(cause) {
            Some(Cause {
                name,
                on_address: true,
            }) => write!(
                out,
                "trap: {name} on address {value:#x}, running at {at:#x}"
            ),
            Some(Cause {
                name,
                on_address: false,
            }) => write!(out, "trap: {name}, value {value:#x}, running at {at:#x}"),
            None => write!(
                out,
                "trap: cause {cause:#x}, value {value:#x}, running at {at:#x}"
            ),
        },
        Why::Unbegun(
            Words {
                entry,
                place,
                period,
            },
            why,
        ) => match why {
            Unbegun::NoPiece => write!(
                out,
                "words that name no piece: entry {entry}, place {place}, period {period}"
            ),
            Unbegun::FirstPiece => write!(
                out,
                "words that name an entry's first piece, which only an edge begins: \
                 entry {entry}, place {place}, period {period}"
            ),
            Unbegun::Ahead { reading } => write!(
                out,
                "words ahead of the clock: entry {entry}, place {place}, period {period}, \
                 reading {reading}"
            ),
        },
        Why::NoWayIn(user) => match user.number() {
            Some(number) => write!(
                out,
                "no way into user domain {number}: its registers or its first table cannot \
                 be worked out"
            ),
            None => write!(out, "no way into a user domain"),
        },
        Why::Stopped(
            Words {
                entry,
                place,
                period,
            },
            stop,
        ) => write!(
            out,
            "the store stopped the kernel's piece at entry {entry}, place {place}, \
             period {period}: {stop:?}"
        ),
        Why::Panic {
            at: Some(at),
            message,
        } => write!(out, "panicked at {at}: {message}"),
        Why::Panic { at: None, message } => write!(out, "panicked: {message}"),
        Why::Unheld(Number(number)) => write!(
            out,
            "hart {number} of the machine is not one the data holds"
        ),
        Why::DescriptionInPages { at } => write!(
            out,
            "the machine's description lies at {at:#x}, in a block that holds pages"
        ),
        Why::DescriptionAmongPlaces { at } => write!(
            out,
            "the machine's description lies at {at:#x}, not past every place a page has"
        ),
        Why::NoRoutine(hart) => write!(
            out,
            "{hart:?}'s kernel's routine has no place in the machine's memory, so the firmware \
             cannot be asked to start it there"
        ),
        Why::RefusedStart {
            hart,
            number: Number(number),
            answer,
        } => write!(
            out,
            "the firmware did not start {hart:?}, hart {number} of the machine: {answer:?}"
        ),
        Why::ProgramNotLaid { user, absent } => {
            let number = user.number();
            match (number, number.and_then(|place| PROGRAMS.get(place))) {
                (Some(number), Some(name)) => write!(
                    out,
                    "the program of user domain {number}, {name}, is not in its pages: "
                ),
                _ => write!(out, "the program of a user domain is not in its pages: "),
            }?;
            absent_why(out, absent)
        }
        Why::KernelNotAsDesigned { hart, wrong } => {
            write!(
                out,
                "{hart:?}'s kernel is not as designed where it lies: {wrong}"
            )
        }
        Why::ImageNotAsBuilt {
            image,
            built,
            found,
        } => {
            write!(out, "the image of ")?;
            held::name(out, image)?;
            match found {
                Some(found) => write!(
                    out,
                    ", is not as built: its pages give the number {found:#018x}, its build \
                     gave {built:#018x}"
                ),
                None => write!(
                    out,
                    ", cannot be read where it lies, to hold it to its build's number \
                     {built:#018x}"
                ),
            }
        }
        Why::StackPastItsPages { at, found } => {
            write!(
                out,
                "boot's stack ran past its pages: byte {at} of the page below it "
            )?;
            match found {
                Some(found) => write!(
                    out,
                    "holds {found:#04x}, not the pattern {:#04x}",
                    below::PATTERN
                ),
                None => write!(out, "cannot be read"),
            }
        }
    }
}

/// Writes why a program's code is not in its pages: `absent`.
fn absent_why(out: &mut impl Write, absent: Absent) -> fmt::Result {
    match absent {
        Absent::NoImage => write!(out, "no image there"),
        Absent::Unread => write!(out, "its pages cannot be read here"),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    extern crate alloc;

    use super::*;
    use crate::as_laid::{Unreadable, Wrong};
    use crate::built::{Found, Unlike};
    use crate::first_page::{Act, Is, Part};
    use crate::harts::Number;
    use crate::images::LAID;
    use crate::instruction::Register;
    use crate::loaded::Absent;
    use crate::order::{after_send, Last};
    use crate::past::{By, Forbidden, Kind, Past};
    use crate::routine::Own;
    use crate::send::tests::{asked, not_asked};
    use crate::start::Answer;
    use crate::table::Unbuilt;
    use crate::text::Text;
    use alloc::vec::Vec;
    use sos_parts::domain::Domain;
    use sos_parts::map::Name;
    use sos_parts::page_table::Unfit;
    use sos_parts::program::Name as ProgramName;
    use sos_types::{Hart, Seat};
    use sos_write::Refused;

    /// What a machine was asked, in order.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Asked {
        Byte,
        InterruptsOff,
        TimerNever,
        Timer(EdgeAt),
        ShutDown,
    }

    /// A machine that keeps what it was asked, in order, and the text it was given. It
    /// refuses every byte from byte `refuse_from` on, counted from 0. As a hart's kernel's,
    /// it is `own`'s.
    struct Kept {
        asked: [Option<Asked>; 1024],
        count: usize,
        bytes: usize,
        text: Text,
        refuse_from: usize,
        own: Own,
    }

    /// Interrupts closed, as the tests' hart's kernel holds them.
    struct Shut;

    impl Kept {
        fn new(refuse_from: usize) -> Kept {
            Kept::on(Hart::H0, refuse_from)
        }

        /// The machine of `hart`'s kernel.
        fn on(hart: Hart, refuse_from: usize) -> Kept {
            Kept {
                asked: [None; 1024],
                count: 0,
                bytes: 0,
                text: Text::new(),
                refuse_from,
                own: Own::of(hart).unwrap(),
            }
        }

        fn ask(&mut self, asked: Asked) {
            self.asked[self.count] = Some(asked);
            self.count += 1;
        }

        fn asked(&self) -> impl Iterator<Item = Asked> + '_ {
            self.asked[..self.count].iter().map(|asked| asked.unwrap())
        }
    }

    impl Write for Kept {
        fn write_str(&mut self, text: &str) -> fmt::Result {
            for byte in text.bytes() {
                self.ask(Asked::Byte);
                if self.bytes >= self.refuse_from {
                    return Err(fmt::Error);
                }
                self.bytes += 1;
                self.text.write_char(char::from(byte))?;
            }
            Ok(())
        }
    }

    impl Halt for Kept {
        fn interrupts_off(&mut self) {
            self.ask(Asked::InterruptsOff);
        }

        fn timer_never(&mut self) {
            self.ask(Asked::TimerNever);
        }
    }

    impl Machine for Kept {
        fn shut_down(&mut self) {
            self.ask(Asked::ShutDown);
        }
    }

    impl Whose for Kept {
        fn own(&self) -> &Own {
            &self.own
        }
    }

    impl Stops for Kept {
        type Closed = Shut;

        fn set_timer(&mut self, _: &Shut, at: EdgeAt) {
            self.ask(Asked::Timer(at));
        }

        fn shut_down(&mut self, _: &Shut) {
            self.ask(Asked::ShutDown);
        }
    }

    /// One of every kind of stop.
    /// Member 1's reference of H0's kernel's code.
    fn reference() -> Name {
        let of = sos_parts::fixed::Fixed::of(
            sos_parts::fixed::Owner::Kernel(Hart::H0),
            sos_parts::fixed::Kind::Code,
        );
        Name::Reference {
            member: sos_types::Third::One,
            of: of.unwrap(),
        }
    }

    fn every_why(each: impl Fn(Why)) {
        let message = "a message";
        each(Why::Unscheduled);
        each(Why::RefusedFill(Name::Round(Hart::H2).into()));
        each(Why::RefusedReference(reference().into()));
        each(Why::RefusedFill(ProgramName::Round(Hart::H2).into()));
        each(Why::RefusedTimer);
        each(Why::RefusedShutDown);
        each(Why::NoPages);
        each(Why::RefusedConsole);
        each(Why::RefusedTable(Unbuilt::Unfit(
            Domain::HartKernel(Hart::H0),
            Unfit::Overflow,
        )));
        each(Why::Trap {
            cause: 15,
            at: 0x8020_1234,
            value: 0x1000,
        });
        each(Why::Trap {
            cause: 2,
            at: 0x8020_1234,
            value: 0xFFFF,
        });
        let words = Words::of(4, 3, 2);
        each(Why::Unbegun(words, Unbegun::NoPiece));
        each(Why::Unbegun(words, Unbegun::FirstPiece));
        each(Why::Unbegun(words, Unbegun::Ahead { reading: 7 }));
        for domain in Domain::users() {
            each(Why::NoWayIn(User::of(domain).unwrap()));
        }
        each(Why::Stopped(
            words,
            store::Stop::Outside(Name::Round(Hart::H1)),
        ));
        each(Why::Panic {
            at: Some(Location::caller()),
            message: &message,
        });
        each(Why::Panic {
            at: None,
            message: &message,
        });
        each(Why::Unheld(Number(7)));
        each(Why::DescriptionInPages { at: 0x9FE0_0000 });
        each(Why::NoRoutine(Hart::H2));
        each(Why::DescriptionAmongPlaces { at: 0xA040_0000 });
        each(Why::RefusedStart {
            hart: Hart::H3,
            number: Number(3),
            answer: Answer::AlreadyAvailable,
        });
        for user in User::all() {
            for absent in [Absent::NoImage, Absent::Unread] {
                each(Why::ProgramNotLaid { user, absent });
            }
        }
        for hart in Hart::ALL {
            for wrong in [
                Wrong::Page(Unlike {
                    at: usize::MAX,
                    part: Part::Act(Act::Six),
                    expected: Is::Number {
                        rd: Register::T1,
                        value: u64::MAX,
                    },
                    found: Found::Set {
                        rd: Register::T1,
                        value: Some(u64::MAX - 1),
                    },
                }),
                Wrong::Run(Past::Found(Forbidden {
                    at: usize::MAX,
                    by: By::Halves,
                    kind: Kind::Across,
                    word: u32::MAX,
                })),
                Wrong::Run(Past::Unread {
                    at: usize::MAX,
                    why: Unreadable::Refused(Refused::NotItsKind),
                }),
                Wrong::Run(Past::Short { at: usize::MAX }),
            ] {
                each(Why::KernelNotAsDesigned { hart, wrong });
            }
        }
        for image in LAID {
            for found in [Some(u64::MAX), Some(0), None] {
                each(Why::ImageNotAsBuilt {
                    image,
                    built: u64::MAX,
                    found,
                });
            }
        }
        for found in [Some(0), Some(u8::MAX), None] {
            each(Why::StackPastItsPages {
                at: usize::MAX,
                found,
            });
        }
    }

    /// What the kernel of `on`, its machine's, stopping for `why` asked, in order, and the
    /// four registers its stop gave back. Its machine is a console too, as boot's is, so a
    /// byte the stop wrote would be asked.
    fn stopped_hart(on: Hart, why: Why) -> (Vec<Asked>, Registers) {
        let mut machine = Kept::on(on, usize::MAX);
        let (Shut, registers) = stop_hart(&mut machine, Shut, why).parts();
        (machine.asked().collect(), registers)
    }

    /// `records/briefs/115`, decided 1: the end of the run, which only the order makes, of a
    /// send's end that asks it, sets the timer to never and asks for the machine to be shut
    /// down, and writes nothing; a shutdown that comes back, as the tests' machine's does,
    /// was refused, and the device's hart stops silent for that. A send's end not asked
    /// makes no end: the order waits.
    #[test]
    fn the_end_of_the_run_asks_the_shutdown_and_one_that_comes_back_stops_the_hart_for_that() {
        let Last::End(ends) = after_send(asked(), Shut) else {
            unreachable!("the end asked makes the end of the run")
        };
        let mut machine = Kept::on(Hart::H0, usize::MAX);
        let (Shut, registers) = end(&mut machine, ends).parts();
        let asked: Vec<Asked> = machine.asked().collect();
        assert_eq!(asked, [Asked::Timer(EdgeAt::NEVER), Asked::ShutDown]);
        assert_eq!(registers, silent::registers(&Why::RefusedShutDown));
        assert_eq!(registers.four(), [0x0201, 0, 0, 0]);
        assert!(matches!(after_send(not_asked(), Shut), Last::Wait(_)));
    }

    /// A hart that stops for any reason sends nothing: its stop sets its timer to the edge
    /// that never comes, asks nothing more, writes no byte, and gives back the four
    /// registers of its reason, the same on every hart. No reason asks for the shutdown.
    #[test]
    fn a_hart_s_stop_writes_nothing_and_leaves_its_reason_in_the_four_registers() {
        let mut stops = 0;
        for hart in Hart::ALL {
            every_why(|why| {
                let (asked, registers) = stopped_hart(hart, why);
                assert_eq!(asked, [Asked::Timer(EdgeAt::NEVER)]);
                assert_eq!(registers, silent::registers(&why));
            });
            stops += 1;
        }
        assert_eq!(stops, 4);
    }

    fn words(entry: u64, place: u64, period: u64) -> Words {
        Words::of(entry, place, period)
    }

    fn stopped(why: Why) -> Text {
        let mut machine = Kept::new(usize::MAX);
        stop(&mut machine, why);
        machine.text
    }

    #[test]
    fn every_stop_turns_interrupts_off_before_its_first_byte_and_shuts_down_last() {
        every_why(|why| {
            for refuse_from in [0, 1, 5, usize::MAX] {
                let mut machine = Kept::new(refuse_from);
                stop(&mut machine, why);
                let times = |asked| machine.asked().filter(|a| *a == asked).count();
                assert_eq!(
                    (
                        machine.asked().next(),
                        machine.asked().last(),
                        times(Asked::InterruptsOff),
                        times(Asked::ShutDown),
                    ),
                    (Some(Asked::InterruptsOff), Some(Asked::ShutDown), 1, 1),
                    "refusing from byte {refuse_from}"
                );
            }
        });
    }

    #[test]
    fn every_line_a_stop_writes_ends_with_stopping_and_is_one_line() {
        every_why(|why| {
            let text = stopped(why);
            assert!(text.as_str().ends_with("stopping\n"), "{}", text.as_str());
            assert_eq!(text.as_str().lines().count(), 1, "{}", text.as_str());
        });
    }

    #[test]
    fn each_stop_says_why() {
        let message = "a message";
        let at = Location::caller();
        let mut panicked = Text::new();
        writeln!(panicked, "panicked at {at}: a message; stopping").unwrap();
        for (why, line) in [
            (
                Why::Unscheduled,
                "the clock named an entry the schedule does not hold; stopping\n",
            ),
            (
                Why::RefusedFill(Name::Round(Hart::H2).into()),
                "boot could not fill Round(H2); stopping\n",
            ),
            (
                Why::RefusedFill(ProgramName::Body.into()),
                "boot could not fill program Body; stopping\n",
            ),
            (
                Why::RefusedReference(reference().into()),
                "boot could not copy to Reference { member: One, of: Fixed { id: FixedId(12), \
                 owner: Kernel(H0), kind: Code } }; stopping\n",
            ),
            (
                Why::RefusedTimer,
                "the firmware refused to set the timer; stopping\n",
            ),
            (
                Why::RefusedShutDown,
                "the firmware refused to shut the machine down; stopping\n",
            ),
            (
                Why::NoPages,
                "the kernel's pages could not be made; stopping\n",
            ),
            (
                Why::RefusedConsole,
                "the console refused a line; stopping\n",
            ),
            (
                Why::Trap {
                    cause: 2,
                    at: 0x8020_1234,
                    value: 0xFFFF,
                },
                "trap: an illegal instruction, value 0xffff, running at 0x80201234; stopping\n",
            ),
            (
                Why::Trap {
                    cause: 15,
                    at: 0x8020_1234,
                    value: 0x8100_0000,
                },
                "trap: a store page fault on address 0x81000000, running at 0x80201234; \
                 stopping\n",
            ),
            (
                Why::Trap {
                    cause: 13,
                    at: 0x8020_5678,
                    value: 0x4000_0000,
                },
                "trap: a load page fault on address 0x40000000, running at 0x80205678; \
                 stopping\n",
            ),
            (
                Why::Trap {
                    cause: 10,
                    at: 0x8020_1234,
                    value: 0x7,
                },
                "trap: cause 0xa, value 0x7, running at 0x80201234; stopping\n",
            ),
            (
                Why::RefusedTable(Unbuilt::Unfit(
                    Domain::Observer(Seat::Coordinator),
                    Unfit::TooManyTables { needs: 9 },
                )),
                "boot could not build the page tables: \
                 Unfit(Observer(Coordinator), TooManyTables { needs: 9 }); stopping\n",
            ),
            (
                Why::Unbegun(words(4, 3, 2), Unbegun::NoPiece),
                "words that name no piece: entry 4, place 3, period 2; stopping\n",
            ),
            (
                Why::Unbegun(words(4, 0, 2), Unbegun::FirstPiece),
                "words that name an entry's first piece, which only an edge begins: entry 4, \
                 place 0, period 2; stopping\n",
            ),
            (
                Why::Unbegun(
                    words(5, 1, 0),
                    Unbegun::Ahead {
                        reading: 11_739_127,
                    },
                ),
                "words ahead of the clock: entry 5, place 1, period 0, reading 11739127; \
                 stopping\n",
            ),
            (
                Why::NoWayIn(User::of(Domain::users().nth(4).unwrap()).unwrap()),
                "no way into user domain 4: its registers or its first table cannot be \
                 worked out; stopping\n",
            ),
            (
                Why::Stopped(words(19, 0, 3), store::Stop::Refused(Name::Round(Hart::H1))),
                "the store stopped the kernel's piece at entry 19, place 0, period 3: \
                 Refused(Round(H1)); stopping\n",
            ),
            (
                Why::Panic {
                    at: Some(at),
                    message: &message,
                },
                panicked.as_str(),
            ),
            (
                Why::Panic {
                    at: None,
                    message: &message,
                },
                "panicked: a message; stopping\n",
            ),
            (
                Why::Unheld(Number(7)),
                "hart 7 of the machine is not one the data holds; stopping\n",
            ),
            (
                Why::NoRoutine(Hart::H2),
                "H2's kernel's routine has no place in the machine's memory, so the firmware \
                 cannot be asked to start it there; stopping\n",
            ),
            (
                Why::DescriptionInPages { at: 0x9FE0_0000 },
                "the machine's description lies at 0x9fe00000, in a block that holds pages; \
                 stopping\n",
            ),
            (
                Why::DescriptionAmongPlaces { at: 0xA040_0000 },
                "the machine's description lies at 0xa0400000, not past every place a page \
                 has; stopping\n",
            ),
            (
                Why::RefusedStart {
                    hart: Hart::H3,
                    number: Number(3),
                    answer: Answer::AlreadyAvailable,
                },
                "the firmware did not start H3, hart 3 of the machine: AlreadyAvailable; \
                 stopping\n",
            ),
            (
                Why::ProgramNotLaid {
                    user: User::Observer(Seat::Member(sos_types::Third::Two)),
                    absent: Absent::NoImage,
                },
                "the program of user domain 3, member-2, is not in its pages: no image there; \
                 stopping\n",
            ),
            (
                Why::ProgramNotLaid {
                    user: User::Observer(Seat::Coordinator),
                    absent: Absent::Unread,
                },
                "the program of user domain 0, coordinator, is not in its pages: its pages \
                 cannot be read here; stopping\n",
            ),
            (
                Why::KernelNotAsDesigned {
                    hart: Hart::H2,
                    wrong: Wrong::Page(Unlike {
                        at: 0x784,
                        part: Part::Line,
                        expected: Is::Number {
                            rd: Register::A7,
                            value: 0x4442_434E,
                        },
                        found: Found::Set {
                            rd: Register::A7,
                            value: Some(0x4442_434F),
                        },
                    }),
                },
                "H2's kernel is not as designed where it lies: at 0x784, in the call that \
                 writes a line, where a7 set to 0x4442434e from numbers and itself alone should \
                 be, a7 set to 0x4442434f; stopping\n",
            ),
            (
                Why::KernelNotAsDesigned {
                    hart: Hart::H2,
                    wrong: Wrong::Run(Past::Found(Forbidden {
                        at: 0x2000,
                        by: By::Instructions,
                        kind: Kind::Write,
                        word: 0x1040_1073,
                    })),
                },
                "H2's kernel is not as designed where it lies: at 0x2000, where an \
                 instruction begins, a write of a register of control: csrrw zero, sie, zero; \
                 stopping\n",
            ),
            (
                Why::KernelNotAsDesigned {
                    hart: Hart::H3,
                    wrong: Wrong::Run(Past::Found(Forbidden {
                        at: 0x2002,
                        by: By::Halves,
                        kind: Kind::Call,
                        word: 0x0000_0073,
                    })),
                },
                "H3's kernel is not as designed where it lies: at 0x2002, where no \
                 instruction begins, a call of the firmware: ecall; stopping\n",
            ),
            (
                Why::KernelNotAsDesigned {
                    hart: Hart::H0,
                    wrong: Wrong::Run(Past::Short { at: 0x1000 }),
                },
                "H0's kernel is not as designed where it lies: at 0x1000, the instructions \
                 end early; stopping\n",
            ),
            (
                Why::ImageNotAsBuilt {
                    image: Laid::Kernel(Hart::H1),
                    built: 0x0123_4567_89AB_CDEF,
                    found: Some(0x0123_4567_89AB_CDEE),
                },
                "the image of h1, H1's kernel, is not as built: its pages give the number \
                 0x0123456789abcdee, its build gave 0x0123456789abcdef; stopping\n",
            ),
            (
                Why::ImageNotAsBuilt {
                    image: Laid::Program(4),
                    built: 7,
                    found: None,
                },
                "the image of step-a, user domain 4's program, cannot be read where it lies, \
                 to hold it to its build's number 0x0000000000000007; stopping\n",
            ),
            (
                Why::StackPastItsPages {
                    at: 4088,
                    found: Some(0x30),
                },
                "boot's stack ran past its pages: byte 4088 of the page below it holds 0x30, \
                 not the pattern 0xa5; stopping\n",
            ),
            (
                Why::StackPastItsPages { at: 0, found: None },
                "boot's stack ran past its pages: byte 0 of the page below it cannot be read; \
                 stopping\n",
            ),
        ] {
            assert_eq!(stopped(why).as_str(), line);
        }
    }

    #[test]
    fn every_stop_sets_its_timer_to_never_once_and_before_its_line() {
        every_why(|why| {
            for refuse_from in [0, 1, usize::MAX] {
                let mut machine = Kept::new(refuse_from);
                stop(&mut machine, why);
                let first: [Option<Asked>; 2] = [machine.asked().next(), machine.asked().nth(1)];
                assert_eq!(
                    first,
                    [Some(Asked::InterruptsOff), Some(Asked::TimerNever)],
                    "refusing from byte {refuse_from}"
                );
                let times = machine.asked().filter(|a| *a == Asked::TimerNever).count();
                assert_eq!(times, 1);
                for on in Hart::ALL {
                    let mut hart = Kept::on(on, refuse_from);
                    let _ = stop_hart(&mut hart, Shut, why);
                    assert_eq!(hart.asked().next(), Some(Asked::Timer(EdgeAt::NEVER)));
                    let times = hart
                        .asked()
                        .filter(|a| matches!(a, Asked::Timer(_)))
                        .count();
                    assert_eq!(times, 1, "{on:?} refusing from byte {refuse_from}");
                }
            }
        });
    }

    #[test]
    fn a_stop_whose_console_refuses_a_byte_still_shuts_down() {
        every_why(|why| {
            let mut machine = Kept::new(3);
            stop(&mut machine, why);
            assert_eq!(machine.text.as_str().len(), 3);
            assert_eq!(machine.asked().last(), Some(Asked::ShutDown));
        });
    }

    #[test]
    fn a_hart_stopped_for_a_reason_never_asks_for_the_machine_to_be_shut_down() {
        every_why(|why| {
            for on in Hart::ALL {
                for refuse_from in [0, 1, 5, usize::MAX] {
                    let mut hart = Kept::on(on, refuse_from);
                    let _ = stop_hart(&mut hart, Shut, why);
                    let times = |asked| hart.asked().filter(|a| *a == asked).count();
                    assert_eq!(
                        times(Asked::ShutDown),
                        0,
                        "refusing from byte {refuse_from}"
                    );
                }
            }
        });
    }
}
