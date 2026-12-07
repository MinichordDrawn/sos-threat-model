//! Boot's first function: boot's steps, in order. `harts.md`, "Boot": boot is a program of
//! its own, and no kernel; it runs with translation off from its first instruction to its
//! last, on the one hart the firmware starts, on boot's stack. `spaces.md`, "What each
//! domain can touch": boot fills every place first.
//!
//! Boot is period 0. Its steps are the library's chain, `sos_kernel::started`: each takes by
//! value what only the one before gives, and the hart that boots rides inside every link,
//! so that in boot's safe code none can be left out, done twice or come early, and no
//! second chain can begin. Boot's own assembly and `unsafe`, here and in the modules beside
//! this one, are outside what the types hold:
//!
//! 0. as its first act on its stack it lays every byte of the page below the stack with a
//!    pattern, `sos_kernel::started::lay_below`, through `below::BelowStack`, which takes the
//!    one `FromFirmware` its entry hands it: boot runs with translation off, so no page
//!    below its stack can stop it, and the pattern is how it sees a stack that ran past its
//!    pages (`records/briefs/95`);
//! 1. it looks at its own number, `sos_kernel::started::booting`, which takes what the lay
//!    gives, and stops with a line if the data does not hold
//!    it, before anything else and before any of its lines; that gives a `Booting`, which
//!    the look at where the firmware says the machine's description lies takes,
//!    `sos_kernel::description`, which stops with a line unless that is two apart from
//!    every page (`harts.md`, "A stray write, on four harts"), and gives the first link;
//! 2. it fills every name's place with what it holds at boot, but a real thing's and a
//!    reference of one, `sos_kernel::boot::fill`;
//! 3. it builds every page table into its pages, `sos_kernel::table::build`: every domain's
//!    of `parts`, the four harts' kernels', the six user domains' and the program's five
//!    pieces', fifteen;
//! 4. it holds every image it was laid with, the eleven programs' code and the four kernels'
//!    128 pages each, whole, where it lies, to the number its build worked out from the file
//!    it laid, `sos_kernel::held::hold`, its pages lent in bulk by `laid::Images` and the
//!    fifteen numbers from boot's read-only data by `laid::numbers`; it stops with a line
//!    naming the image and both numbers unless all fifteen agree (`records/briefs/69`);
//! 5. it copies every real thing to each member's reference of it,
//!    `sos_kernel::references::copy`, which takes the hold's `Held`, so no reference is
//!    made of an image boot has not held;
//! 6. it reads the four harts' kernels, each where it lies in the machine's memory, lent
//!    whole as to the hold, `sos_kernel::as_laid::read`, which takes the copy's
//!    `Referenced`: each kernel's first code page whole, by the library's reader, against
//!    the page as designed with the numbers of the hart whose pages those are, and the rest
//!    of its instructions by the library's two looks (`records/briefs/63`, decided 4); it
//!    stops with a line saying
//!    which kernel, where and what, unless all four are right, and gives an `AsLaid`, which
//!    the look at the eleven programs, `sos_kernel::loaded::in_pages`, takes; that stops with a
//!    line naming the first program whose pages do not begin with an instruction;
//! 7. it asks the machine for order, `sos_kernel::started::order`, by `ordered::fence`;
//! 8. it says its lines, `sos_kernel::started::say`, to its console;
//! 9. it asks the firmware to start each of the other three at its own kernel's routine,
//!    `sos_kernel::started::start_others`, which hands `hsm::ask` each hart and its routine
//!    as one thing, once each; a start the firmware refuses stops the machine. It does not
//!    look to see whether a hart began;
//! 10. as its last act before it leaves it holds every byte of the page below its stack to
//!     the pattern its first act laid there, `sos_kernel::started::held_below`, which takes
//!     what the asks gave, and stops with a line saying which byte and what it holds unless
//!     every one is the pattern;
//! 11. it goes to its own hart's kernel's routine with its own number, both from the one
//!     hart that boots inside what the hold gave, by `leave::to_own_kernel`, whose last act
//!     before its jump makes the hart's trap address the stop in boot's first code page: as
//!     a hart the firmware starts begins it.
//!
//! Everything boot reads and writes it reaches at the machine's own addresses, by
//! `memory::lend` and `laid::Images`. A trap in boot, until its last act, goes to boot's
//! own trap entry, which prints and stops the machine. Boot writes no code page: each user program and each
//! kernel is in its pages as boot was loaded, and boot reads each only to hold it to its
//! build's number, to copy the programs and the four kernels to the references, to read the
//! four kernels and to look at the eleven programs. Its hold and its reading of the kernels reach the pages by
//! `laid::Images` too, which lends each image's code pages whole, in bulk. It comes
//! back to nothing: boot runs no entry and takes no edge, and from there every hart, this
//! one too, sets its own timer and runs its own entries in its own kernel. Boot has no
//! deadline: however long it takes, the first period a hart runs is the first whole one
//! after it began, and no piece is begun in period 0, by `begin`.

use super::below::BelowStack;
use super::laid::{self, Images};
use super::program::Console;
use super::stopping::stop;
use super::{hsm, leave, memory, ordered};
use sos_kernel::harts::CARRIERS;
use sos_kernel::started::{self, FromFirmware};
use sos_kernel::stop::Why;
use sos_kernel::{as_laid, boot, description, held, hypervisor, loaded, references, table};

/// What boot does once its entry has taken the hart's registers and set the stack, handed
/// what the firmware handed it, `from`, the hart's number and where the machine's
/// description lies: its steps, in order, each stopping the machine with a line where it
/// finds a fault, to the last, which leaves for its own kernel's routine.
pub extern "C" fn boot(from: FromFirmware) -> ! {
    let laid = started::lay_below(from, &mut BelowStack);
    let booting = match started::booting(&CARRIERS, laid) {
        Ok(booting) => booting,
        Err(why) => stop(why),
    };
    let clear = match description::clear_of_the_pages(booting) {
        Ok(clear) => clear,
        Err(why) => stop(why),
    };
    memory::lend(|mut pages| {
        let filled = match clear.then(|clear| boot::fill(&mut pages, clear)) {
            Ok(filled) => filled,
            Err(name) => stop(Why::RefusedFill(name)),
        };
        let built = match filled.then(|filled| table::build(&mut pages, filled)) {
            Ok(built) => built,
            Err(unbuilt) => stop(Why::RefusedTable(unbuilt)),
        };
        let held = match built.then(|built| held::hold(&Images, &laid::numbers(), built)) {
            Ok(held) => held,
            Err(why) => stop(why),
        };
        let referenced = match held.then(|held| references::copy(&mut pages, held)) {
            Ok(referenced) => referenced,
            Err(name) => stop(Why::RefusedReference(name)),
        };
        let as_laid = match referenced
            .then(|referenced| as_laid::read(&Images, &CARRIERS, hypervisor::MACHINE, referenced))
        {
            Ok(as_laid) => as_laid,
            Err(why) => stop(why),
        };
        let in_pages = match as_laid.then(|as_laid| loaded::in_pages(&pages, as_laid)) {
            Ok(in_pages) => in_pages,
            Err(why) => stop(why),
        };
        let ordered = started::order(in_pages, ordered::fence);
        let said = match started::say(ordered, &mut Console::new()) {
            Ok(said) => said,
            Err(why) => stop(why),
        };
        let asked = match started::start_others(said, hsm::ask) {
            Ok(asked) => asked,
            Err(why) => stop(why),
        };
        let held = match started::held_below(asked, &BelowStack) {
            Ok(held) => held,
            Err(why) => stop(why),
        };
        leave::to_own_kernel(held)
    })
}
