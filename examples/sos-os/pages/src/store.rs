//! The store over the pages: `period`'s `Store` over memory laid out as the pages.
//! `protocol.md`, "Everything that is stored"; `design.md`, "What the system controls", where
//! state lives; `spaces.md`, "Pages", and "Code and page tables become real": a user piece
//! reaches its stored things by the kernel's own code for it; `harts.md`, "No reference into
//! the pages".
//!
//! It is written over [`Pages`], so it is tested on the host over the tests' own pages and
//! runs on the machine over the memory, through the page table of whoever runs it, the
//! kernel or a user program, alike. It lends no memory: a round number or a stage's period
//! is read once, every other small thing is copied out twice into the reader's own, a piece
//! of code, a page table or a reference of one is compared where it lies, and a write is
//! handed its bytes and the place, through `write`, the one routine every write goes
//! through. It has no other way to read or write, and it decides nothing: who may write is
//! `period`'s one-writer check.
//!
//! Its way in, which H0's drain asks once a period (`edge.md`, "Input"), is handed to it as
//! a [`WayIn`]: on the machine, H0's drain's store is made by [`Memory::reading`] with the
//! firmware's read of its debug console, the routine at the read's place of H0's first code
//! page (`records/briefs/113`). The store hands it the drain's own bytes and answers the
//! count it gives, as it gives it; a way in that gives no count stops the piece, as
//! [`Stop::Unanswered`]. Every other store, every piece's but the drain's and every user
//! program's, is made by [`Memory::without_device`], with [`NoDevice`] behind it: it makes
//! no call and answers none, writing nothing (`records/briefs/104`, decided 5). `NoDevice` is
//! no [`WayIn`], so a store with no device behind it cannot be handed where a way in to the
//! device is asked for, the kernel's drain (`records/briefs/115`, decided 4).

use crate::pages::{copy, equal, put, twice, word, Pages, Unput, Unread};
use crate::place::Place;
use sos_parts::input::TYPED;
use sos_parts::layout::Paged;
use sos_parts::map::Name;
use sos_parts::paged::WORD_LEN;
use sos_parts::program::Name as ProgramName;
use sos_period::program::{
    Copying as ProgramCopying, ProgramFault, ProgramStore, Writing as ProgramWriting,
};
use sos_period::{Copying, Fault, Seen, Store, Writing};

/// Why the store stopped a piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// A fault of `period`'s, among them bytes not of their place's length.
    Period(Fault),
    /// A place outside the memory, which the map never gives.
    Outside(Name),
    /// A place the routines of `write` refused: one not on a word, not inside the pages,
    /// or not of the length asked, which `parts` never gives.
    Refused(Name),
    /// A copy to this name from a place that meets it, which `parts` never gives: no
    /// memory was asked for the two.
    Meet(Name),
    /// The way in gave no count: the firmware refused the read, or the bytes had no place in
    /// the machine's memory to be handed at (`edge.md`, "The device, and its hart": a call
    /// the firmware refuses stops H0).
    Unanswered,
    /// A fault of `period::program`'s about a program's things, among them bytes not of their
    /// place's length and a write its one writer may not make.
    Program(ProgramFault),
    /// A place of a program's thing outside the memory, which `parts` never gives.
    ProgramOutside(ProgramName),
    /// A place of a program's thing the routines of `write` refused, which `parts` never
    /// gives.
    ProgramRefused(ProgramName),
    /// A copy to this program's name from a place that meets it, which `parts` never gives.
    ProgramMeet(ProgramName),
}

impl From<Fault> for Stop {
    fn from(fault: Fault) -> Stop {
        Stop::Period(fault)
    }
}

/// Why a way in gave no count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unanswered;

/// A way in for typed bytes, which the store hands the drain's own bytes to: on the machine,
/// H0's call of the firmware that reads its debug console.
pub trait WayIn {
    /// Asks once for up to sixteen typed bytes into `into`, which the drain owns and has
    /// filled with zeros: how many were written there, from the first byte, as the device
    /// answered it, more than sixteen among them, which the drain refuses; or
    /// [`Unanswered`], where the device refused or was not asked.
    fn read(&mut self, into: &mut [u8; TYPED]) -> Result<usize, Unanswered>;
}

/// What is behind a store where a drain would ask what was typed: no device, or a way in to
/// one. Said only here, so a store is made with one or the other and nothing else.
pub trait Behind: behind::Sealed {
    /// Asks once for up to sixteen typed bytes into `into`, as [`WayIn::read`] does; with no
    /// device, nothing is asked and nothing was typed.
    fn typed(&mut self, into: &mut [u8; TYPED]) -> Result<usize, Unanswered>;
}

/// The seal on [`Behind`]: no crate but this one says what may be behind a store.
mod behind {
    /// Sealed: implemented for [`super::NoDevice`] and every [`super::WayIn`] alone.
    pub trait Sealed {}
}

/// No device: what is behind every piece's store but H0's drain's on the machine, and a
/// user program's. It is no [`WayIn`]: it makes no call, writes nothing into the bytes it
/// would be handed, and answers that nothing was typed, so a store made with it is said so
/// by its name, [`Memory::without_device`], and the kernel's drain, which takes only a store
/// whose way in reads a device, cannot be handed one (`records/briefs/115`, decided 4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoDevice;

impl behind::Sealed for NoDevice {}

impl Behind for NoDevice {
    fn typed(&mut self, into: &mut [u8; TYPED]) -> Result<usize, Unanswered> {
        let _ = into;
        Ok(0)
    }
}

impl<W: WayIn> behind::Sealed for W {}

impl<W: WayIn> Behind for W {
    fn typed(&mut self, into: &mut [u8; TYPED]) -> Result<usize, Unanswered> {
        self.read(into)
    }
}

/// The store: every stored byte of the scope, at its name's place in its page, and what is
/// behind it where a drain asks what was typed, `B`: no device, or a way in to one.
pub struct Memory<'m, B: Behind = NoDevice> {
    pages: &'m mut dyn Pages,
    way_in: B,
}

impl<'m> Memory<'m> {
    /// The store over `pages`, with no device behind it: a drain over it would be answered
    /// that nothing was typed, and the kernel's drain takes no such store.
    pub fn without_device(pages: &'m mut dyn Pages) -> Memory<'m> {
        Memory {
            pages,
            way_in: NoDevice,
        }
    }
}

impl<'m, W: WayIn> Memory<'m, W> {
    /// The store over `pages` whose way in is `way_in`: on the machine, H0's drain's, with
    /// the firmware's read (`records/briefs/113`).
    pub fn reading(pages: &'m mut dyn Pages, way_in: W) -> Memory<'m, W> {
        Memory { pages, way_in }
    }
}

impl<B: Behind> Store for Memory<'_, B> {
    type Stop = Stop;
    type Layout = Paged;

    fn word(&self, name: Name) -> Result<[u8; WORD_LEN], Stop> {
        word(self.pages, Place::of(name)).map_err(|unread| read_stop(name, unread))
    }

    fn twice(&self, name: Name, into: &mut [u8]) -> Result<Seen, Stop> {
        let seen =
            twice(self.pages, Place::of(name), into).map_err(|unread| read_stop(name, unread))?;
        Ok(match seen {
            sos_write::Seen::There => Seen::There,
            sos_write::Seen::NotThere => Seen::NotThere,
        })
    }

    /// Two pieces of code, two page tables, or a thing and a reference of it, large things,
    /// are compared where they lie. Every name that is compared is one of those on the
    /// machine; a small one is refused by its kind. A name is never compared with itself.
    fn equal(&self, a: Name, b: Name) -> Result<bool, Stop> {
        equal(self.pages, Place::of(a), Place::of(b)).map_err(|unread| read_stop(b, unread))
    }

    /// Writes the bytes of `writing` at the place it names, through the one routine, which
    /// asks the machine for the order of its stores. The store has no check of the length
    /// of its own: a `Writing` is made only by `period`'s one write, after it has held the
    /// bytes to the place's length, so a check here could not be reached; and `put` refuses
    /// bytes of another length itself, before any store, which its own test holds.
    fn write(&mut self, writing: Writing<'_>) -> Result<(), Stop> {
        let name = writing.name();
        put(self.pages, Place::of(name), writing.bytes()).map_err(|unput| stop(name, unput))
    }

    /// Writes the bytes at the place copied from at the place it names, where both lie,
    /// through the routines of `write`, the whole place at once. `period` has held the two
    /// to one length; places of two lengths would be refused and change nothing.
    fn copy(&mut self, copying: Copying) -> Result<(), Stop> {
        let name = copying.to();
        let (from, to) = (Place::of(copying.from()), Place::of(name));
        copy(self.pages, from, to).map_err(|unput| stop(name, unput))
    }

    /// Hands the store's way in the drain's bytes, which it filled with zeros, and answers the
    /// count it gives, as it gives it: `period`'s drain holds it to sixteen. A way in that
    /// gives no count stops the piece.
    fn way_in(&mut self, into: &mut [u8; TYPED]) -> Result<usize, Stop> {
        self.way_in
            .typed(into)
            .map_err(|Unanswered| Stop::Unanswered)
    }
}

/// The store over the pages for a program's piece, and for a kernel's piece of a program's
/// entry: a program's things at its names' places in their pages, as `parts` lays them on
/// the machine (`records/briefs/133`), read, compared and written by the same routines as
/// the kernel's scope's. So `period::program`'s own check before a piece of a program is
/// entered, its code and page table against the OS members' references, compares them where
/// they lie, whole runs of pages, and every write of a program's thing is `put`'s or `copy`'s,
/// through `write`. What may write which is `period::program`'s one write, before any of
/// this is asked.
impl<B: Behind> ProgramStore for Memory<'_, B> {
    fn stop(fault: ProgramFault) -> Stop {
        Stop::Program(fault)
    }

    fn program_word(&self, name: ProgramName) -> Result<[u8; WORD_LEN], Stop> {
        word(self.pages, Place::of_program(name)).map_err(|unread| program_read_stop(name, unread))
    }

    fn program_twice(&self, name: ProgramName, into: &mut [u8]) -> Result<Seen, Stop> {
        let seen = twice(self.pages, Place::of_program(name), into)
            .map_err(|unread| program_read_stop(name, unread))?;
        Ok(match seen {
            sos_write::Seen::There => Seen::There,
            sos_write::Seen::NotThere => Seen::NotThere,
        })
    }

    /// A piece's code or page table and a reference of it, or two references, large things,
    /// compared where they lie; a small one is refused by its kind.
    fn program_equal(&self, a: ProgramName, b: ProgramName) -> Result<bool, Stop> {
        equal(self.pages, Place::of_program(a), Place::of_program(b))
            .map_err(|unread| program_read_stop(b, unread))
    }

    fn program_write(&mut self, writing: ProgramWriting<'_>) -> Result<(), Stop> {
        let name = writing.name();
        put(self.pages, Place::of_program(name), writing.bytes())
            .map_err(|unput| program_stop(name, unput))
    }

    fn program_copy(&mut self, copying: ProgramCopying) -> Result<(), Stop> {
        let name = copying.to();
        let (from, to) = (Place::of_program(copying.from()), Place::of_program(name));
        copy(self.pages, from, to).map_err(|unput| program_stop(name, unput))
    }
}

/// The store's stop for `unread`, a read or a comparison of the program's `name` that the
/// pages refused.
fn program_read_stop(name: ProgramName, unread: Unread) -> Stop {
    match unread {
        Unread::NoPlace(_) => Stop::ProgramOutside(name),
        Unread::Refused(..) => Stop::ProgramRefused(name),
    }
}

/// The store's stop for `unput`, a write or a copy to the program's `name` that the pages
/// refused.
fn program_stop(name: ProgramName, unput: Unput) -> Stop {
    match unput {
        Unput::NoPlace(_) | Unput::NoPair(_) => Stop::ProgramOutside(name),
        Unput::Refused(..) => Stop::ProgramRefused(name),
        Unput::Meet(_) => Stop::ProgramMeet(name),
    }
}

/// The store's stop for `unread`, a read or a comparison of `name` that the pages refused.
fn read_stop(name: Name, unread: Unread) -> Stop {
    match unread {
        Unread::NoPlace(_) => Stop::Outside(name),
        Unread::Refused(..) => Stop::Refused(name),
    }
}

/// The store's stop for `unput`, a write or a copy to `name` that the pages refused.
fn stop(name: Name, unput: Unput) -> Stop {
    match unput {
        Unput::NoPlace(_) | Unput::NoPair(_) => Stop::Outside(name),
        Unput::Refused(..) => Stop::Refused(name),
        Unput::Meet(_) => Stop::Meet(name),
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
    use crate::fake::Fake;
    use alloc::vec::Vec;
    use sos_parts::fixed::{Fixed, Owner};
    use sos_parts::input::{CopyId, Count, InputCopy, INPUT_LEN};

    use sos_parts::domain::Domain;
    use sos_parts::input::Input;
    use sos_parts::layout::Layout;
    use sos_parts::map::{Writer, NAMES};
    use sos_parts::program::value::state_of;
    use sos_parts::program::{Name as ProgramName, Piece, MACHINE};
    use sos_parts::real::Real;
    use sos_period::program::{
        program_begins, run_program_piece, with_a_program, Call, ProgramEntry, ProgramPiece,
        ProgramStore, Scoped,
    };
    use sos_period::{run_entry, schedule, Begins, End, Entry, Period};
    use sos_types::Seat;
    use sos_types::{Hart, Phase, Third, Tick};

    /// A store that hands every write and every copy `period` makes to the store over the
    /// tests' pages, and makes the same in a twin of those pages by hand, name by name,
    /// noting each name written. Reads are from the twin.
    struct Twin {
        kernel: Fake,
        twin: Fake,
        written: [bool; NAMES],
    }

    impl Twin {
        /// Notes `name` as written.
        fn note(&mut self, name: Name) {
            let index = Name::all().position(|one| one == name).unwrap();
            self.written[index] = true;
        }
    }

    impl Store for Twin {
        type Stop = Stop;
        type Layout = Paged;

        fn word(&self, name: Name) -> Result<[u8; WORD_LEN], Stop> {
            Ok(self.twin.name(name).try_into().unwrap())
        }

        fn twice(&self, name: Name, into: &mut [u8]) -> Result<Seen, Stop> {
            into.copy_from_slice(&self.twin.name(name));
            Ok(Seen::There)
        }

        fn equal(&self, a: Name, b: Name) -> Result<bool, Stop> {
            Ok(self.twin.name(a) == self.twin.name(b))
        }

        fn write(&mut self, writing: Writing<'_>) -> Result<(), Stop> {
            let name = writing.name();
            let bytes = writing.bytes();
            self.twin.edit(name, |held| held.copy_from_slice(bytes));
            self.note(name);
            Memory::without_device(&mut self.kernel).write(writing)
        }

        fn copy(&mut self, copying: Copying) -> Result<(), Stop> {
            let name = copying.to();
            let bytes: Vec<u8> = self.twin.name(copying.from());
            self.twin.edit(name, |held| held.copy_from_slice(&bytes));
            self.note(name);
            Memory::without_device(&mut self.kernel).copy(copying)
        }

        fn way_in(&mut self, into: &mut [u8; TYPED]) -> Result<usize, Stop> {
            Memory::without_device(&mut self.kernel).way_in(into)
        }
    }

    /// Memory at boot, then three periods run over a `Twin` of it, with every observer's
    /// and step's code and page table and one member's references changed before each
    /// repair phase, so that repair writes them too. Gives back the kernel's pages, the
    /// twin's, and which names were written.
    fn three_periods() -> (Fake, Fake, [bool; NAMES]) {
        let kernel = Fake::booted();
        let mut twin = Twin {
            twin: kernel.clone(),
            kernel,
            written: [false; NAMES],
        };
        for (period, member) in (1..=3).zip(Third::ALL) {
            let now = Period::new(Tick::new(period)).unwrap();
            for entry in schedule() {
                if entry == Entry::Repair(Hart::H0) {
                    for thing in Fixed::all() {
                        let mut spoil = |name: Name| {
                            twin.twin.edit(name, |bytes| bytes[0] ^= 0xFF);
                            twin.kernel.edit(name, |bytes| bytes[0] ^= 0xFF);
                        };
                        spoil(Name::Reference { member, of: thing });
                        if !matches!(thing.owner(), Owner::Kernel(_)) {
                            spoil(Name::Fixed(thing));
                        }
                    }
                }
                run_entry(&mut twin, now, entry).unwrap();
            }
        }
        (twin.kernel, twin.twin, twin.written)
    }

    #[test]
    fn a_name_no_entry_may_write_is_written_by_nobody_in_every_phase() {
        let (_, _, written) = three_periods();
        let mut unwritten = 0;
        for (name, written) in Name::all().zip(written) {
            if !written {
                unwritten += 1;
                for phase in Phase::ALL {
                    assert_eq!(name.writer(phase), Writer::Nobody, "{name:?}");
                }
            }
        }
        assert!(unwritten < Name::all().count());
    }

    /// A way in that answers as it is told: it writes `typed` into the bytes it is handed, as
    /// the firmware writes what was typed, and answers `answer`; it counts each time it is
    /// asked.
    struct Told {
        typed: [u8; TYPED],
        answer: Result<usize, Unanswered>,
        asked: usize,
    }

    impl WayIn for Told {
        fn read(&mut self, into: &mut [u8; TYPED]) -> Result<usize, Unanswered> {
            self.asked += 1;
            *into = self.typed;
            self.answer
        }
    }

    /// The three copies, as `store` holds them.
    fn copies<B: Behind>(store: &Memory<'_, B>) -> [Option<InputCopy>; 3] {
        CopyId::ALL.map(|copy| {
            let mut held = [0; INPUT_LEN];
            match store.twice(Name::Input(copy), &mut held) {
                Ok(Seen::There) => InputCopy::decode(&held),
                _ => None,
            }
        })
    }

    /// The store hands its way in the drain's own bytes and answers what the way in
    /// answered (`records/briefs/113`): what was typed reaches the three copies of the
    /// period, the bytes up to the count and zeros past it, and the way in is asked once in
    /// a period, a drain begun again asking nothing.
    #[test]
    fn a_store_with_a_way_in_hands_it_the_drain_s_bytes_and_the_copies_hold_what_it_wrote() {
        let mut pages = Fake::booted();
        let typed = *b"hello, sixteen!!";
        let mut store = Memory::reading(
            &mut pages,
            Told {
                typed,
                answer: Ok(5),
                asked: 0,
            },
        );
        let mut into = [0; TYPED];
        assert_eq!(store.way_in(&mut into), Ok(5));
        assert_eq!(into, typed);
        for (period, asked) in (1..=3).zip(2..) {
            let now = Period::new(Tick::new(period)).unwrap();
            run_entry(&mut store, now, Entry::Drain).unwrap();
            run_entry(&mut store, now, Entry::Drain).unwrap();
            let want = InputCopy::new(Count::new(5).unwrap(), &typed, Tick::new(period));
            assert_eq!(copies(&store), [Some(want); 3], "{period}");
            assert_eq!(store.way_in.asked, asked, "{period}");
        }
        let held = copies(&store)[0].unwrap();
        assert_eq!(&held.encode()[8..24], b"hello\0\0\0\0\0\0\0\0\0\0\0");
    }

    /// A way in that refuses, as the firmware refusing its read, stops the drain with the
    /// store's own reason before any copy is written; one that answers seventeen, more than
    /// was asked, stops it with `period`'s fault, nothing written either (`edge.md`, "The
    /// device, and its hart").
    #[test]
    fn a_way_in_that_refuses_or_answers_more_than_sixteen_stops_the_drain_with_nothing_written() {
        for (answer, stop) in [
            (Err(Unanswered), Stop::Unanswered),
            (Ok(17), Stop::Period(Fault::AnsweredMore { answered: 17 })),
        ] {
            let mut pages = Fake::booted();
            let before = pages.clone();
            let mut store = Memory::reading(
                &mut pages,
                Told {
                    typed: [0x41; TYPED],
                    answer,
                    asked: 0,
                },
            );
            let now = Period::new(Tick::new(1)).unwrap();
            assert_eq!(run_entry(&mut store, now, Entry::Drain), Err(stop));
            assert_eq!(store.way_in.asked, 1);
            assert_eq!(copies(&store), [Some(InputCopy::BOOT); 3]);
            assert!(pages == before, "{stop:?}");
        }
    }

    /// A store made with no way in has nothing typed behind it: it makes no call and answers
    /// none, and writes nothing into the bytes it is handed; so the drain over it writes three
    /// copies of count zero, each of its period, in every period (`records/briefs/104`,
    /// decided 5).
    #[test]
    fn a_store_with_no_way_in_answers_none_and_the_drain_writes_three_copies_of_count_zero() {
        let mut pages = Fake::booted();
        let mut store = Memory::without_device(&mut pages);
        let mut into = [0x5A; TYPED];
        assert_eq!(store.way_in(&mut into), Ok(0));
        assert_eq!(into, [0x5A; TYPED]);
        for period in 1..=3 {
            let now = Period::new(Tick::new(period)).unwrap();
            run_entry(&mut store, now, Entry::Drain).unwrap();
            for copy in CopyId::ALL {
                let mut held = [0; INPUT_LEN];
                assert_eq!(store.twice(Name::Input(copy), &mut held), Ok(Seen::There));
                let want = InputCopy::new(Count::ZERO, &[0; TYPED], Tick::new(period));
                assert_eq!(InputCopy::decode(&held), Some(want), "{period} {copy:?}");
            }
        }
    }

    #[test]
    fn each_write_and_copy_lands_at_its_name_s_place_and_no_other_and_repair_copies_whole() {
        let (kernel, twin, written) = three_periods();
        // The twin was written by hand at each name's place alone: the pages are the same
        // only if every write and copy through the store landed there and nowhere else.
        assert_eq!(kernel, twin);
        assert!(written.iter().filter(|one| **one).count() > 0);
        // Repair copied every spoiled real thing back whole: each equals its references.
        for real in Real::all() {
            let thing = kernel.name(Name::Fixed(real.fixed()));
            for member in Third::ALL {
                let reference = kernel.name(Name::Reference {
                    member,
                    of: real.fixed(),
                });
                assert!(thing == reference, "{real:?} {member:?}");
            }
        }
    }

    /// Runs `entry` of the program of the machine's system over `pages`, as the simulator's
    /// runner does: each piece begun by `period`'s own rule, a user piece entered only where
    /// its code and page table equal two or more of the OS members' references, the step's
    /// call taken in the first half of its slice. Gives back whether every piece of it that
    /// was begun was entered.
    fn run_program_entry(pages: &mut Fake, now: Period, entry: ProgramEntry) -> bool {
        let row = MACHINE.program().unwrap();
        let mut store = Memory::without_device(pages);
        let mut piece = Some(entry.first_piece());
        while let Some(this) = piece {
            if program_begins(&store, this).unwrap() == Begins::NotEntered {
                return false;
            }
            let ran = run_program_piece(&mut store, now, row, this);
            assert!(!matches!(ran.end, End::Stopped(_)), "{this:?}: {ran:?}");
            piece = match (this, ran.end) {
                (ProgramPiece::Step, End::GoesOn) => Some(ProgramPiece::Copy(Call::InFirstHalf)),
                (_, End::GoesOn) => this.next(),
                _ => None,
            };
        }
        true
    }

    /// `records/briefs/133`, decided 8: the check before a piece of a program is entered,
    /// `period::program`'s own, reads on the machine the places built here. Over the store
    /// over the machine's pages, with the program's things as boot leaves them, three
    /// periods with the program run every piece of it, each entered. A space typed in
    /// the first chooses the machine's program, Bonk, from the menu (`records/briefs/138`
    /// and `141`), so it is shown from round 1 and its round is recorded in the second and
    /// third: every hart's round number for it is two, and its value is its start stepped
    /// twice with no keys, nothing being typed in those periods.
    #[test]
    fn a_program_s_period_runs_over_the_store_over_the_machine_s_pages_and_records() {
        let mut pages = Fake::booted();
        for period in 1..=3 {
            let now = Period::new(Tick::new(period)).unwrap();
            for entry in with_a_program() {
                match entry {
                    Scoped::Kernel(Entry::Drain) if period == 1 => {
                        let mut typed = [0; TYPED];
                        typed[0] = b' ';
                        let told = Told {
                            typed,
                            answer: Ok(1),
                            asked: 0,
                        };
                        let mut store = Memory::reading(&mut pages, told);
                        run_entry(&mut store, now, Entry::Drain).unwrap();
                    }
                    Scoped::Kernel(entry) => {
                        run_entry(&mut Memory::without_device(&mut pages), now, entry).unwrap();
                    }
                    Scoped::Program(entry) => {
                        assert!(run_program_entry(&mut pages, now, entry), "{entry:?}");
                    }
                }
            }
        }
        let store = Memory::without_device(&mut pages);
        for hart in Hart::ALL {
            let round = store.program_word(ProgramName::Round(hart)).unwrap();
            assert_eq!(u64::from_le_bytes(round), 2, "{hart:?}");
        }
        let round = sos_types::program::Round::new(2);
        let mut value = [0; sos_parts::program::VALUE_LEN];
        let seen = store.program_twice(ProgramName::Bytes(round.slot()), &mut value);
        assert_eq!(seen, Ok(Seen::There));
        let row = MACHINE.program().unwrap();
        let mut want = (row.start)();
        for _ in 0..2 {
            want = (row.step)(&state_of(&want.encode()), &Input::NONE);
        }
        assert_eq!(value, want.encode());
    }

    /// A store over the machine's pages that notes every place each piece reads and writes,
    /// a kernel's scope's name or a program's, and hands every ask to the store over the
    /// pages.
    struct Watched<'m> {
        memory: Memory<'m>,
        read: core::cell::RefCell<Vec<Place>>,
        written: Vec<Place>,
    }

    impl Store for Watched<'_> {
        type Stop = Stop;
        type Layout = Paged;

        fn word(&self, name: Name) -> Result<[u8; WORD_LEN], Stop> {
            self.read.borrow_mut().push(Place::of(name));
            self.memory.word(name)
        }

        fn twice(&self, name: Name, into: &mut [u8]) -> Result<Seen, Stop> {
            self.read.borrow_mut().push(Place::of(name));
            self.memory.twice(name, into)
        }

        fn equal(&self, a: Name, b: Name) -> Result<bool, Stop> {
            self.read.borrow_mut().extend([Place::of(a), Place::of(b)]);
            self.memory.equal(a, b)
        }

        fn write(&mut self, writing: Writing<'_>) -> Result<(), Stop> {
            self.written.push(Place::of(writing.name()));
            self.memory.write(writing)
        }

        fn copy(&mut self, copying: Copying) -> Result<(), Stop> {
            self.read.borrow_mut().push(Place::of(copying.from()));
            self.written.push(Place::of(copying.to()));
            self.memory.copy(copying)
        }

        fn way_in(&mut self, into: &mut [u8; TYPED]) -> Result<usize, Stop> {
            self.memory.way_in(into)
        }
    }

    impl ProgramStore for Watched<'_> {
        fn stop(fault: ProgramFault) -> Stop {
            Stop::Program(fault)
        }

        fn program_word(&self, name: ProgramName) -> Result<[u8; WORD_LEN], Stop> {
            self.read.borrow_mut().push(Place::of_program(name));
            self.memory.program_word(name)
        }

        fn program_twice(&self, name: ProgramName, into: &mut [u8]) -> Result<Seen, Stop> {
            self.read.borrow_mut().push(Place::of_program(name));
            self.memory.program_twice(name, into)
        }

        fn program_equal(&self, a: ProgramName, b: ProgramName) -> Result<bool, Stop> {
            let both = [Place::of_program(a), Place::of_program(b)];
            self.read.borrow_mut().extend(both);
            self.memory.program_equal(a, b)
        }

        fn program_write(&mut self, writing: ProgramWriting<'_>) -> Result<(), Stop> {
            self.written.push(Place::of_program(writing.name()));
            self.memory.program_write(writing)
        }

        fn program_copy(&mut self, copying: ProgramCopying) -> Result<(), Stop> {
            self.read
                .borrow_mut()
                .push(Place::of_program(copying.from()));
            self.written.push(Place::of_program(copying.to()));
            self.memory.program_copy(copying)
        }
    }

    /// The domain a piece of a program's entry runs in, written out from
    /// `records/briefs/133`, decided 4: an OS member's entry for the program and its
    /// references in that member's own domain; an observer of the program's ring and its step
    /// in the program's own; every other piece in its hart's kernel. And the domain that
    /// asks whether it is entered: the hart's kernel of the hart it runs on.
    fn runs_in(piece: ProgramPiece) -> (Domain, Domain) {
        let kernel = Domain::HartKernel(piece.entry().hart());
        let domain = match piece {
            ProgramPiece::About(member) | ProgramPiece::References(member) => {
                Domain::Observer(Seat::Member(member))
            }
            ProgramPiece::FirstLook(seat) | ProgramPiece::SecondLook(seat) => {
                Domain::Program(Piece::Observer(seat))
            }
            ProgramPiece::Step => Domain::Program(Piece::Step),
            _ => kernel,
        };
        (domain, kernel)
    }

    /// Whether `domain`'s table gives `place`, every page of it, to read, or to write.
    fn gives(domain: Domain, place: Place, write: bool) -> bool {
        let first = place.page().number();
        let pages = place.length().div_ceil(sos_parts::page::PAGE_LEN);
        (first..first + pages).all(|number| {
            let page = sos_parts::page::Page::at(number).unwrap();
            let leave = domain.leave(page);
            if write {
                leave.writes()
            } else {
                leave.reads()
            }
        })
    }

    /// `records/briefs/133`, decided 4 and 8: what each domain maps of a program's things is
    /// what each piece of the program's entries reads and writes on the machine. Three
    /// periods with the program run over the store over the machine's pages, and every place
    /// a piece reads, a kernel's scope's name or a program's, is mapped to read in its own
    /// domain's table, and every place it writes, to write; and every place the check before
    /// it reads, in the table of the kernel that enters it.
    #[test]
    fn each_piece_of_a_program_s_entries_reads_and_writes_only_what_its_table_maps() {
        let mut pages = Fake::booted();
        let row = MACHINE.program().unwrap();
        let mut asked = 0;
        for period in 1..=3 {
            let now = Period::new(Tick::new(period)).unwrap();
            for entry in with_a_program() {
                let entry = match entry {
                    Scoped::Kernel(entry) => {
                        run_entry(&mut Memory::without_device(&mut pages), now, entry).unwrap();
                        continue;
                    }
                    Scoped::Program(entry) => entry,
                };
                let mut piece = Some(entry.first_piece());
                while let Some(this) = piece {
                    let (domain, kernel) = runs_in(this);
                    let mut store = Watched {
                        memory: Memory::without_device(&mut pages),
                        read: core::cell::RefCell::new(Vec::new()),
                        written: Vec::new(),
                    };
                    let begins = program_begins(&store, this).unwrap();
                    for place in store.read.take() {
                        assert!(gives(kernel, place, false), "{this:?} {kernel:?} {place:?}");
                        asked += 1;
                    }
                    assert_ne!(begins, Begins::NotEntered, "{this:?}");
                    let ran = run_program_piece(&mut store, now, row, this);
                    for place in store.read.take() {
                        assert!(gives(domain, place, false), "{this:?} reads {place:?}");
                        asked += 1;
                    }
                    for place in store.written {
                        assert!(gives(domain, place, true), "{this:?} writes {place:?}");
                        asked += 1;
                    }
                    piece = match (this, ran.end) {
                        (ProgramPiece::Step, End::GoesOn) => {
                            Some(ProgramPiece::Copy(Call::InFirstHalf))
                        }
                        (_, End::GoesOn) => this.next(),
                        _ => None,
                    };
                }
            }
        }
        assert!(asked > 1000, "{asked}");
    }

    #[test]
    fn a_small_thing_is_copied_out_as_it_is_a_word_read_once_and_large_things_compared_where_they_lie(
    ) {
        let mut pages = Fake::filled(0);
        for (i, name) in Name::all().enumerate() {
            pages.edit(name, |bytes| {
                for (j, byte) in bytes.iter_mut().enumerate() {
                    *byte = u8::try_from((i + j) % 251).unwrap();
                }
            });
            assert_eq!(pages.name(name).len(), Paged::length(name), "{name:?}");
        }
        let twin = pages.clone();
        let memory = Memory::without_device(&mut pages);
        let (mut words, mut small, mut large) = (0, 0, 0);
        for name in Name::all() {
            let length = Paged::length(name);
            match (Place::of(name).thing(), length) {
                (sos_write::Thing::Small, WORD_LEN) => {
                    assert_eq!(memory.word(name).unwrap()[..], twin.name(name), "{name:?}");
                    words += 1;
                }
                (sos_write::Thing::Small, _) => {
                    let mut into = alloc::vec![0; length];
                    assert_eq!(memory.twice(name, &mut into), Ok(Seen::There), "{name:?}");
                    assert_eq!(into, twin.name(name), "{name:?}");
                    small += 1;
                }
                (sos_write::Thing::Large, _) => {
                    // A large thing is compared with another, never with itself.
                    assert_eq!(memory.equal(name, name), Err(Stop::Refused(name)));
                    large += 1;
                }
            }
        }
        assert!(words > 0 && small > 0 && large > 0);
        // No small thing is compared: every thing that is compared, a piece of code, a page
        // table or a reference, is large on the machine, so two small things are refused by
        // their kind.
        let (a, b) = (Name::Round(Hart::H0), Name::Round(Hart::H1));
        assert_eq!(memory.equal(a, b), Err(Stop::Refused(b)));
        for real in Real::all() {
            let thing = Name::Fixed(real.fixed());
            for member in Third::ALL {
                let reference = Name::Reference {
                    member,
                    of: real.fixed(),
                };
                let want = twin.name(thing) == twin.name(reference);
                assert_eq!(memory.equal(thing, reference), Ok(want), "{real:?}");
            }
        }
    }
}
