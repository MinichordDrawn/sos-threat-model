//! The hart that boots, carried through boot's steps from its first value to its leaving;
//! and what it asks the firmware for. `harts.md`, "Boot" and "How it is built, in order",
//! step 6: boot asks the firmware to start each of the other three at its own kernel's
//! routine, and goes to its own; each begins there and waits. A hart that has begun prints
//! no line (`edge.md`, "Once boot is over, a kernel sends rows and nothing else").
//!
//! Boot's steps are a chain of values, each made only by its step, from the one before,
//! taken by value; none is `Copy` or `Clone`, so in safe code no step can be left out, done
//! twice or done out of its order, and no second chain can begin. Boot's own assembly and
//! `unsafe` are outside what the types hold.
//!
//! - The first value is what the firmware hands boot's entry, [`FromFirmware`]: the
//!   machine's number for the hart it booted and where it says the machine's description
//!   lies, as the two registers it hands them in. No Rust code makes one: boot's entry
//!   hands it to boot's first function, once, from those registers.
//! - [`lay_below`], boot's first act on its stack, takes it and lays every byte of the page
//!   below boot's stack with the pattern, `below`, and gives it on in a [`LaidBelow`].
//! - [`booting`] takes that and turns what the firmware handed into the hart that boots by
//!   the data of which hart carries which, or stops: a [`Booting`], which holds that data,
//!   the hart, its number and where the description lies.
//! - The look at the description, `description::clear_of_the_pages`, takes the `Booting`
//!   and gives the first [`Link`]: the value a step gave, with the `Booting` inside it. From
//!   there [`Link::then`] hands each step what the one before gave and carries the
//!   `Booting` on to the next link: the fill, the tables, the hold of every laid image, the
//!   references and the look at the kernels and the programs, whose values are their own
//!   modules'.
//! - [`order`] takes the look's link, and gives an [`Ordered`] one once boot has asked the
//!   machine for order; [`say`] takes that and gives a [`Said`] one once boot's lines are
//!   written, the hart's number among them, from the `Booting` inside.
//! - [`start_others`] takes the said link and asks the firmware to start each of the other
//!   three harts, once each, each by a [`Start`]: the hart's number and its own kernel's
//!   routine, from `parts` and the data, one thing, laid as the two registers the firmware's
//!   call takes them in. Only when all three are asked and none refused does it give a
//!   [`Started`], which holds the `Booting`.
//! - [`held_below`], boot's last act before it leaves, takes the `Started` and holds every
//!   byte of the page below boot's stack to the pattern, or stops with the first that is
//!   not, where and what; and gives a [`HeldBelow`], which holds the `Booting`.
//! - [`HeldBelow::leaving`] takes that by value and gives the [`Leaving`], once: the booting
//!   hart's own kernel's routine and its own number, both from the one `Booting`, laid as
//!   the two registers boot's jump takes them in.
//!
//! A hart that has begun looks through its own table at every program it enters, stops
//! alone, silent, unless each is in its pages, and its first wait takes what only that look
//! gives; then it takes every edge and runs its own hart's entries, by `order`. Every stop
//! sets its hart's timer to [`NEVER`].

use crate::below::{self, Below};
use crate::harts::{Carriers, Number};
use crate::held;
use crate::loaded::{self, InPages};
use crate::report;
use crate::routine;
use crate::start::Answer;
use crate::stop::Why;
use crate::whole::Ends;
use core::fmt;
use sos_parts::screen::CLEAR;
use sos_types::Hart;

/// What the firmware hands boot's entry: the machine's number for the hart it booted, in
/// `a0`, and where it says the machine's description lies, in `a1`. Laid out as those two
/// registers, in order, so that boot's entry hands it to boot's first function as they are.
/// The first value of boot's chain, from which every other comes.
///
/// No Rust code makes one: its fields are the library's, and nothing here makes one but for
/// the tests. Boot's entry hands it, once:
///
/// ```compile_fail,E0451
/// let _ = sos_kernel::started::FromFirmware { number: 1, description: 0xCFE0_0000 };
/// ```
///
/// and none is copied or cloned:
///
/// ```compile_fail,E0599
/// use sos_kernel::started::FromFirmware;
/// fn twice(from: FromFirmware) -> [FromFirmware; 2] {
///     [from.clone(), from]
/// }
/// ```
#[repr(C)]
#[derive(Debug)]
pub struct FromFirmware {
    /// The machine's number for the hart the firmware booted.
    number: u64,
    /// Where the firmware says the machine's description lies.
    description: u64,
}

/// What the firmware handed, as the tests would have it handed: `number` and `description`.
#[cfg(test)]
pub(crate) const fn handed(number: u64, description: u64) -> FromFirmware {
    FromFirmware {
        number,
        description,
    }
}

/// That boot's first act on its stack laid the page below it with the pattern, with what
/// the firmware handed: what boot's look at its own number takes. Made only by
/// [`lay_below`], from the one [`FromFirmware`], and neither `Copy` nor `Clone`.
///
/// None is made anywhere else:
///
/// ```compile_fail,E0423
/// fn unlaid(from: sos_kernel::started::FromFirmware) -> sos_kernel::started::LaidBelow {
///     sos_kernel::started::LaidBelow(from)
/// }
/// ```
#[derive(Debug)]
pub struct LaidBelow(FromFirmware);

/// Boot's first act on its stack: lays every byte of the page below it, `below`, with the
/// pattern, `below::lay`, and gives what the firmware handed, `from`, on with that. It takes
/// the one `FromFirmware` by value, so it is done once, and boot's look at its own number
/// takes only what it gives, so nothing of boot's chain comes before it.
///
/// Boot's look at its own number does not take what the firmware handed without it:
///
/// ```compile_fail,E0308
/// use sos_kernel::harts::CARRIERS;
/// use sos_kernel::started::{booting, FromFirmware};
/// fn unlaid(from: FromFirmware) {
///     let _ = booting(&CARRIERS, from);
/// }
/// ```
///
/// and it is not laid twice from what the firmware handed once:
///
/// ```compile_fail,E0382
/// use sos_kernel::below::Below;
/// use sos_kernel::started::{lay_below, FromFirmware};
/// fn twice(from: FromFirmware, below: &mut impl Below) {
///     let _first = lay_below(from, below);
///     let _second = lay_below(from, below);
/// }
/// ```
pub fn lay_below(from: FromFirmware, below: &mut impl Below) -> LaidBelow {
    below::lay(below);
    LaidBelow(from)
}

/// What the firmware handed, as the tests would have it handed, `number` and `description`,
/// with the page below boot's stack laid, in a page of the tests' own.
#[cfg(test)]
pub(crate) fn laid_below(number: u64, description: u64) -> LaidBelow {
    let mut page = crate::below::tests::Memory::of(0);
    lay_below(handed(number, description), &mut page)
}

/// The hart the firmware booted: the data of which hart carries which, the hart of the
/// design it carries, the machine's number for it, as the firmware handed it, and where the
/// firmware says the machine's description lies. What boot's look at its own number gives,
/// the first half of boot's first step, and what the look at the machine's description
/// takes, by value. Made only by [`booting`], from the one [`FromFirmware`], and neither
/// `Copy` nor `Clone`.
///
/// None is made anywhere else:
///
/// ```compile_fail,E0451
/// use sos_kernel::harts::{Number, CARRIERS};
/// let _ = sos_kernel::started::Booting {
///     carriers: CARRIERS,
///     hart: sos_types::Hart::H0,
///     number: Number(0),
///     description: 0,
/// };
/// ```
///
/// and none is copied or cloned:
///
/// ```compile_fail,E0599
/// fn twice(booting: sos_kernel::started::Booting) -> [sos_kernel::started::Booting; 2] {
///     [booting.clone(), booting]
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Booting {
    /// The data of which hart carries which, as boot was handed it.
    carriers: Carriers,
    /// The hart of the design it carries.
    hart: Hart,
    /// The machine's number for it.
    number: Number,
    /// Where the firmware says the machine's description lies.
    description: u64,
}

impl Booting {
    /// The hart of the design it carries.
    pub const fn hart(&self) -> Hart {
        self.hart
    }

    /// The machine's number for it, as the firmware handed it, which its own kernel's
    /// routine is handed in turn.
    pub const fn number(&self) -> Number {
        self.number
    }

    /// Where the firmware says the machine's description lies, which boot's look at it
    /// holds.
    pub(crate) const fn description(&self) -> u64 {
        self.description
    }
}

/// Boot's look at its own number, what the firmware handed it, inside `laid`, which only
/// boot's first act on its stack gives: the hart the firmware booted, as that number carries
/// by the data, `carriers`; or the reason it stops, a number the data does not hold. It
/// takes the one `LaidBelow` by value, so it is made once.
///
/// Brief 62's trial of a `Booting` made again, for another number, does not build:
///
/// ```compile_fail,E0308
/// use sos_kernel::harts::{Number, CARRIERS};
/// let _ = sos_kernel::started::booting(&CARRIERS, Number(1));
/// ```
///
/// nor two from what the firmware handed:
///
/// ```compile_fail,E0382
/// use sos_kernel::harts::CARRIERS;
/// use sos_kernel::started::{booting, LaidBelow};
/// fn twice(laid: LaidBelow) {
///     let _first = booting(&CARRIERS, laid);
///     let _second = booting(&CARRIERS, laid);
/// }
/// ```
pub fn booting(carriers: &Carriers, laid: LaidBelow) -> Result<Booting, Why<'static>> {
    let LaidBelow(FromFirmware {
        number,
        description,
    }) = laid;
    let number = Number(number);
    let hart = carriers.hart(number).ok_or(Why::Unheld(number))?;
    Ok(Booting {
        carriers: *carriers,
        hart,
        number,
        description,
    })
}

/// One link of boot's chain: what a step `gave`, with the hart that boots inside it, which
/// every later step is handed this way. Made only by the look at the machine's description,
/// from the one `Booting`, and passed on only by [`Link::then`]; neither `Copy` nor
/// `Clone`.
///
/// None is made anywhere else:
///
/// ```compile_fail,E0451
/// fn first(booting: sos_kernel::started::Booting) -> sos_kernel::started::Link<()> {
///     sos_kernel::started::Link { booting, gave: () }
/// }
/// ```
///
/// and none is copied or cloned:
///
/// ```compile_fail,E0599
/// use sos_kernel::started::Link;
/// fn twice(link: Link<()>) -> [Link<()>; 2] {
///     [link.clone(), link]
/// }
/// ```
#[derive(Debug)]
pub struct Link<T> {
    /// The hart that boots.
    booting: Booting,
    /// What the step gave.
    gave: T,
}

impl<T> Link<T> {
    /// The first link, made by the look at the machine's description from the one
    /// `Booting`, with what it `gave`.
    pub(crate) const fn first(booting: Booting, gave: T) -> Link<T> {
        Link { booting, gave }
    }

    /// Hands `step` what this link's step gave, by value, and gives the next link, with
    /// what `step` gives and the same hart that boots; or what `step` refused with, which
    /// ends the chain.
    pub fn then<U, E>(self, step: impl FnOnce(T) -> Result<U, E>) -> Result<Link<U>, E> {
        let Link { booting, gave } = self;
        Ok(Link {
            booting,
            gave: step(gave)?,
        })
    }

    /// The hart that boots, for the tests.
    #[cfg(test)]
    pub(crate) const fn booting(&self) -> &Booting {
        &self.booting
    }

    /// What the step gave, out of the chain, for the tests of the steps.
    #[cfg(test)]
    pub(crate) fn gave(self) -> T {
        self.gave
    }
}

/// That boot asked the machine for order after its look at the kernels and the programs,
/// which it holds: what boot's lines take. Made only by [`order`].
#[derive(Debug)]
pub struct Ordered(InPages);

/// Asks the machine for order by `fence`, once boot has looked at every kernel and every
/// program in its pages, which `link` holds: so every load and store of boot's before it is
/// seen by every hart before any after it, and boot asks the firmware for no hart before
/// it. `fence` is boot's request of the machine; it is called once.
pub fn order(link: Link<InPages>, fence: impl FnOnce()) -> Link<Ordered> {
    let Link { booting, gave } = link;
    fence();
    Link {
        booting,
        gave: Ordered(gave),
    }
}

/// That boot has said what it did: what asking the firmware for the other harts takes. Made
/// only by [`say`].
#[derive(Debug)]
pub struct Said(());

/// Writes boot's lines to `out`, once boot has asked for order, which `link` holds: boot
/// and the hart it runs on, by the number inside `link`, the counts of `types` and the map
/// of `parts`, the pages and how many page tables boot built, how many counts a period of
/// its clock lasts (`records/briefs/103`, decided 6), that the eleven programs and
/// the four kernels are in their pages, and last that the images are as built, that line
/// ended by the code that clears the screen, goes to its first cell and hides the cursor,
/// `parts`' `screen::CLEAR`, in place of its newline (`edge.md`, "The device, and its
/// hart"; `records/briefs/122`, decided 1). Gives the said link, which asking the
/// firmware for the other harts takes, so the clear is sent before any is asked for; or
/// the reason boot stops: a line `out` refused.
pub fn say(link: Link<Ordered>, out: &mut impl Ends) -> Result<Link<Said>, Why<'static>> {
    let Link {
        booting,
        gave: Ordered(in_pages),
    } = link;
    report::write(out, booting.number)
        .and_then(|()| report::pages(out))
        .and_then(|()| report::clock(out))
        .and_then(|()| loaded::lines(out, &in_pages))
        .and_then(|()| held::line(out, &in_pages))
        .and_then(|()| out.end_with(&CLEAR))
        .map_err(|fmt::Error| Why::RefusedConsole)?;
    Ok(Link {
        booting,
        gave: Said(()),
    })
}

/// One ask of the firmware to start a hart: the machine's number for the hart, and where its
/// own kernel's routine begins in the machine's memory, one thing, laid out as the two
/// registers the firmware's call takes them in, `a0` and `a1`. Made only by
/// [`start_others`], from `parts` and the data of which hart carries which, for each of the
/// other three harts once; neither `Copy` nor `Clone`.
///
/// None is made anywhere else, so no ask names a number beside an address of its own
/// choosing, such as the booting hart's routine for every hart:
///
/// ```compile_fail,E0451
/// let _ = sos_kernel::started::Start { number: 1, routine: 0x8070_E000 };
/// ```
#[repr(C)]
#[derive(Debug, PartialEq, Eq)]
pub struct Start {
    /// The machine's number for the hart.
    number: u64,
    /// Where its own kernel's routine begins in the machine's memory.
    routine: u64,
}

impl Start {
    /// The machine's number for the hart asked for.
    pub const fn number(&self) -> Number {
        Number(self.number)
    }

    /// Where its own kernel's routine begins in the machine's memory.
    pub const fn routine(&self) -> u64 {
        self.routine
    }
}

/// That boot asked the firmware to start each of the other three harts, once each, at its
/// own kernel's routine, and none was refused: what boot's hold of the page below its stack
/// takes, which alone gives what its leaving takes. It holds the hart that boots. Made only
/// by [`start_others`], and neither `Copy` nor `Clone`.
///
/// None is made anywhere else, so boot cannot leave without asking for all three:
///
/// ```compile_fail,E0451
/// fn unasked(booting: sos_kernel::started::Booting) -> sos_kernel::started::Started {
///     sos_kernel::started::Started { booting }
/// }
/// ```
///
/// nor go on past a refusal, whose `Err` holds no `Started`:
///
/// ```compile_fail,E0308
/// use sos_kernel::below::Below;
/// use sos_kernel::start::Answer;
/// use sos_kernel::started::{held_below, start_others, Link, Said, Start};
/// fn past(said: Link<Said>, below: &impl Below) {
///     let _ = held_below(start_others(said, |_: Start| Answer::Failed), below);
/// }
/// ```
#[derive(Debug)]
pub struct Started {
    /// The hart that boots.
    booting: Booting,
}

/// Asks the firmware, by `ask`, to start each hart but the one that boots, once each, in the
/// order of `Hart::ALL`, at its own kernel's routine, once boot has said what it did, which
/// `link` holds: each by a [`Start`] made here from `parts` and the data inside `link`.
/// Gives a [`Started`] once all three are asked and none refused; at the first refusal it
/// asks no more and gives the reason boot stops, the hart, its number and the answer; and
/// where `parts` gives the next hart's kernel's code no place, it asks no more and gives
/// that.
///
/// It takes the said link by value, so the asks are made once, as Brief 62's trial of them
/// twice, from the same said value, does not build:
///
/// ```compile_fail,E0308
/// use sos_kernel::start::Answer;
/// use sos_kernel::started::{start_others, Link, Said, Start};
/// fn twice(said: Link<Said>) {
///     let _ = start_others(&said, |_: Start| Answer::Success);
///     let _ = start_others(&said, |_: Start| Answer::Success);
/// }
/// ```
///
/// ```compile_fail,E0382
/// use sos_kernel::start::Answer;
/// use sos_kernel::started::{start_others, Link, Said, Start};
/// fn twice(said: Link<Said>) {
///     let _ = start_others(said, |_: Start| Answer::Success);
///     let _ = start_others(said, |_: Start| Answer::Success);
/// }
/// ```
pub fn start_others(
    link: Link<Said>,
    mut ask: impl FnMut(Start) -> Answer,
) -> Result<Started, Why<'static>> {
    let Link { booting, gave: _ } = link;
    let carriers = booting.carriers;
    for hart in carriers.others(booting.hart) {
        let routine = routine::start(hart).ok_or(Why::NoRoutine(hart))?;
        let number = carriers.number(hart);
        let Number(at) = number;
        let answer = ask(Start {
            number: at,
            routine,
        });
        if !answer.started() {
            return Err(Why::RefusedStart {
                hart,
                number,
                answer,
            });
        }
    }
    Ok(Started { booting })
}

/// Where the booting hart leaves boot for: its own kernel's routine, in the machine's
/// memory, and its own number, which the routine is handed as the firmware hands it to a
/// hart it starts. Laid out as the two registers boot's jump takes them in, `a0` the number
/// and `a1` the routine. Made only by [`HeldBelow::leaving`], from the one hart that boots, so
/// neither can be another hart's; neither `Copy` nor `Clone`.
///
/// None is made anywhere else:
///
/// ```compile_fail,E0451
/// let _ = sos_kernel::started::Leaving { number: 0, routine: 0x8070_E000 };
/// ```
#[repr(C)]
#[derive(Debug, PartialEq, Eq)]
pub struct Leaving {
    /// The booting hart's number.
    number: u64,
    /// Where its own kernel's routine begins in the machine's memory.
    routine: u64,
}

impl Leaving {
    /// The booting hart's number.
    pub const fn number(&self) -> Number {
        Number(self.number)
    }

    /// Where its own kernel's routine begins in the machine's memory.
    pub const fn routine(&self) -> u64 {
        self.routine
    }
}

/// That as boot's last act before it leaves, once all three other harts are asked for,
/// every byte of the page below its stack was still the pattern its first act laid there:
/// what boot's leaving takes. It holds the hart that boots. Made only by [`held_below`], and
/// neither `Copy` nor `Clone`.
///
/// None is made anywhere else:
///
/// ```compile_fail,E0451
/// fn unheld(booting: sos_kernel::started::Booting) -> sos_kernel::started::HeldBelow {
///     sos_kernel::started::HeldBelow { booting }
/// }
/// ```
#[derive(Debug)]
pub struct HeldBelow {
    /// The hart that boots.
    booting: Booting,
}

/// Boot's last act before it leaves, once the other three harts are asked for, which
/// `started` shows: holds every byte of the page below its stack, `below`, to the pattern its
/// first act laid there, `below::held`. Gives a [`HeldBelow`], the one thing boot's leaving
/// takes; or the reason boot stops, the first byte that is not the pattern, where and what.
///
/// Boot does not leave from the asks alone, without it:
///
/// ```compile_fail,E0599
/// fn unheld(started: sos_kernel::started::Started) {
///     let _ = started.leaving();
/// }
/// ```
///
/// nor go on past a page that is not held, whose `Err` holds no `HeldBelow`:
///
/// ```compile_fail,E0599
/// use sos_kernel::below::Below;
/// use sos_kernel::started::{held_below, Started};
/// fn past(started: Started, below: &impl Below) {
///     let _ = held_below(started, below).leaving();
/// }
/// ```
pub fn held_below(started: Started, below: &impl Below) -> Result<HeldBelow, Why<'static>> {
    let Started { booting } = started;
    below::held(below)?;
    Ok(HeldBelow { booting })
}

impl HeldBelow {
    /// Where the booting hart leaves for, once all three others are asked for and the page
    /// below boot's stack is held: its own kernel's routine, from `parts`, and its own
    /// number, both from the hart that boots inside; or the reason boot stops, where `parts`
    /// gives its kernel's code no place.
    ///
    /// It takes the `HeldBelow` by value, the last link of boot's chain, so it is asked once,
    /// and a second leaving does not build:
    ///
    /// ```compile_fail,E0382
    /// fn twice(held: sos_kernel::started::HeldBelow) {
    ///     let _first = held.leaving();
    ///     let _second = held.leaving();
    /// }
    /// ```
    pub fn leaving(self) -> Result<Leaving, Why<'static>> {
        let HeldBelow { booting } = self;
        let routine = routine::start(booting.hart).ok_or(Why::NoRoutine(booting.hart))?;
        let Number(number) = booting.number;
        Ok(Leaving { number, routine })
    }
}

/// The reading every stop sets its hart's timer to: past every reading the counter
/// reaches. The firmware starts a hart with its timer at 0, so already fired and its flag
/// up, and every entry opens the timer's interrupt in `sie`; with the flag up a stop's
/// `wfi` comes back at once, for ever, and the hart that should wait runs instead. Set to
/// this, the timer's flag goes down and stays down, and nothing wakes the hart.
pub const NEVER: u64 = u64::MAX;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
