//! Tests of the hart that boots, carried through boot's chain from what the firmware hands to
//! its leaving, and of what it asks the firmware for. Boot's
//! chain is run here on the tests' own double of the pages, as boot runs it on the machine,
//! with the firmware's asks and the machine's order stood in for by what the tests record.

extern crate alloc;

use super::*;
use crate::as_laid::AsLaid;
use crate::below::tests::Memory;
use crate::harts::CARRIERS;
use crate::held::double::Images;
use crate::text::{RefusingAt, Text};
use alloc::vec::Vec;
use core::fmt::Write;
use core::mem::{align_of, offset_of, size_of};
use sos_pages::fake::Fake;
use sos_parts::fixed::{Fixed, Kind};
use sos_parts::map::Name;

/// Where the emulator's firmware puts the machine's description with 1280 MiB.
const DESCRIPTION: u64 = 0xCFE0_0000;

/// The data of a board whose machine's harts 1 to 4 carry H0 to H3.
fn board() -> Carriers {
    Carriers::of([1, 2, 3, 4]).unwrap()
}

fn unheld(why: Why) -> Option<u64> {
    match why {
        Why::Unheld(Number(number)) => Some(number),
        _ => None,
    }
}

#[test]
fn the_hart_that_boots_is_the_one_its_number_carries_with_that_number_or_it_stops() {
    for carriers in [CARRIERS, board()] {
        for hart in Hart::ALL {
            let Number(number) = carriers.number(hart);
            let booting = booting(&carriers, laid_below(number, DESCRIPTION))
                .ok()
                .unwrap();
            assert_eq!(
                (booting.hart(), booting.number(), booting.description()),
                (hart, Number(number), DESCRIPTION)
            );
        }
    }
    let refused = booting(&CARRIERS, laid_below(4, DESCRIPTION)).err();
    assert_eq!(refused.and_then(unheld), Some(4));
    let refused = booting(&board(), laid_below(0, DESCRIPTION)).err();
    assert_eq!(refused.and_then(unheld), Some(0));
}

/// Memory as the link lays it for boot's look at the programs: each user program's code
/// begins with an instruction. The four kernels are not laid: boot's reading of them is
/// stood in for, below, and tested where it is made, in `as_laid`.
fn laid() -> Fake {
    let mut pages = Fake::filled(0);
    for user in crate::mode::User::all() {
        match user {
            crate::mode::User::Program(piece) => {
                let code = piece
                    .fixed()
                    .find(|fixed| fixed.kind() == Kind::Code)
                    .unwrap();
                let name = sos_parts::program::Name::Fixed(code);
                pages.program_edit(name, |bytes| bytes[0] = 0x17);
            }
            _ => {
                let code = Fixed::of(user.owner().unwrap(), Kind::Code).unwrap();
                pages.edit(Name::Fixed(code), |bytes| bytes[0] = 0x17);
            }
        }
    }
    pages
}

/// Boot's reading of the four kernels, stood in for: it takes what the copy of the
/// references gives, as the reading does, and gives the reading's value as where all four
/// are as designed. A kernel as designed for a board's numbers is not kept by any test, so
/// the chain's tests, which run with a board's data too, do not make the reading.
fn read(referenced: crate::references::Referenced) -> Result<AsLaid, Why<'static>> {
    let _: crate::references::Referenced = referenced;
    Ok(crate::as_laid::as_designed())
}

/// Boot's chain, run on the host as boot runs it, over memory as the link lays it, with
/// `carriers`, on the hart `hart`, to its said link: what the firmware hands, the look at
/// it, the look at the description, the fill, the tables, the references, the reading of
/// the kernels, stood in for, the look at the programs, order, and the lines, into `out`.
/// Gives the said link and how many times the machine was asked for order.
fn said(
    carriers: &Carriers,
    hart: Hart,
    out: &mut impl crate::whole::Ends,
) -> Result<Link<Said>, Why<'static>> {
    let Number(number) = carriers.number(hart);
    let mut pages = laid();
    let booting = booting(carriers, laid_below(number, DESCRIPTION))?;
    let clear = crate::description::clear_of_the_pages(booting)?;
    let filled = clear
        .then(|clear| crate::boot::fill(&mut pages, clear))
        .map_err(Why::RefusedFill)?;
    let built = filled
        .then(|filled| crate::table::build(&mut pages, filled))
        .map_err(Why::RefusedTable)?;
    let images = Images::laid();
    let held = built.then(|built| crate::held::hold(&images, &images.numbers(), built))?;
    let referenced = held
        .then(|held| crate::references::copy(&mut pages, held))
        .map_err(Why::RefusedReference)?;
    let as_laid = referenced.then(read)?;
    let in_pages = as_laid.then(|as_laid| loaded::in_pages(&pages, as_laid))?;
    let mut fences = 0;
    let ordered = order(in_pages, || fences += 1);
    assert_eq!(fences, 1, "the machine is asked for order once");
    say(ordered, out)
}

#[test]
fn boot_s_chain_runs_from_what_the_firmware_hands_to_its_lines() {
    for hart in Hart::ALL {
        let mut out = Text::new();
        let said = said(&CARRIERS, hart, &mut out).ok().unwrap();
        assert_eq!(said.booting().hart(), hart);
        let mut want = Text::new();
        report::write(&mut want, CARRIERS.number(hart)).unwrap();
        report::pages(&mut want).unwrap();
        writeln!(
            want,
            "clock: a period of {} counts",
            sos_clock::THIS_BUILD.period_len()
        )
        .unwrap();
        writeln!(want, "programs: 11 of 11 in their pages").unwrap();
        writeln!(
            want,
            "kernels: 4 of 4 in their pages, read whole as designed"
        )
        .unwrap();
        write!(
            want,
            "images: 15 of 15 as built, each held whole to its build's number\x1b[2J\x1b[H\x1b[?25l"
        )
        .unwrap();
        // Boot's last line ends with the code that clears the screen, goes to its first
        // cell and hides the cursor, in place of its newline (`records/briefs/122`).
        assert_eq!(out.as_str(), want.as_str());
        assert!(out.as_str().ends_with("number\x1b[2J\x1b[H\x1b[?25l"));
        assert_eq!(
            out.line(0),
            Some(alloc::format!("SOS OS boot, on hart {}", hart.index()).as_str())
        );
    }
}

#[test]
fn boot_stops_where_the_console_refuses_the_code_that_ends_its_last_line() {
    let mut out = Text::new();
    said(&CARRIERS, Hart::H0, &mut out).ok().unwrap();
    let last = out.as_str().len() - 1;
    let refused = said(&CARRIERS, Hart::H0, &mut RefusingAt::new(last)).err();
    assert!(matches!(refused, Some(Why::RefusedConsole)));
}

#[test]
fn boot_stops_where_the_console_refuses_a_line() {
    let mut pages = laid();
    let images = Images::laid();
    let booting = booting(&CARRIERS, laid_below(0, DESCRIPTION)).ok().unwrap();
    let in_pages = crate::description::clear_of_the_pages(booting)
        .ok()
        .unwrap()
        .then(|clear| crate::boot::fill(&mut pages, clear))
        .unwrap()
        .then(|filled| crate::table::build(&mut pages, filled))
        .unwrap()
        .then(|built| crate::held::hold(&images, &images.numbers(), built))
        .ok()
        .unwrap()
        .then(|held| crate::references::copy(&mut pages, held))
        .unwrap()
        .then(read)
        .ok()
        .unwrap()
        .then(|as_laid| loaded::in_pages(&pages, as_laid))
        .ok()
        .unwrap();
    let refused = say(order(in_pages, || {}), &mut RefusingAt::new(5)).err();
    assert!(matches!(refused, Some(Why::RefusedConsole)));
}

/// What boot's asks gave, and every ask it made, in order, with every answer `answer` gives.
fn asked(
    carriers: &Carriers,
    hart: Hart,
    answer: impl Fn(usize) -> Answer,
) -> (Result<Started, Why<'static>>, Vec<Start>) {
    let mut out = Text::new();
    let said = said(carriers, hart, &mut out).ok().unwrap();
    let mut asks = Vec::new();
    let started = start_others(said, |start| {
        let given = answer(asks.len());
        asks.push(start);
        given
    });
    (started, asks)
}

#[test]
fn boot_asks_for_each_other_hart_once_at_its_own_kernel_s_routine_by_its_number() {
    for carriers in [CARRIERS, board()] {
        for hart in Hart::ALL {
            let (started, asks) = asked(&carriers, hart, |_| Answer::Success);
            assert!(started.is_ok(), "{hart:?}");
            let want: Vec<Start> = Hart::ALL
                .into_iter()
                .filter(|other| *other != hart)
                .map(|other| {
                    let Number(number) = carriers.number(other);
                    Start {
                        number,
                        routine: routine::start(other).unwrap(),
                    }
                })
                .collect();
            assert_eq!(asks, want, "{hart:?}");
            let own = routine::start(hart).unwrap();
            assert!(asks.iter().all(|start| start.routine() != own));
        }
    }
}

#[test]
fn a_refusal_ends_the_asks_and_gives_the_reason_boot_stops_and_no_started() {
    for hart in Hart::ALL {
        let (started, asks) = asked(&CARRIERS, hart, |nth| {
            if nth == 1 {
                Answer::InvalidParam
            } else {
                Answer::Success
            }
        });
        let second = Hart::ALL
            .into_iter()
            .filter(|other| *other != hart)
            .nth(1)
            .unwrap();
        assert_eq!(asks.len(), 2, "{hart:?}");
        assert!(
            matches!(
                started.err(),
                Some(Why::RefusedStart {
                    hart: refused,
                    number,
                    answer: Answer::InvalidParam,
                }) if refused == second && number == CARRIERS.number(second)
            ),
            "{hart:?}"
        );
    }
}

/// The page below boot's stack as boot's first act leaves it: every byte the pattern.
fn laid_page() -> Memory {
    let mut page = Memory::of(0);
    let _ = lay_below(handed(0, DESCRIPTION), &mut page);
    page
}

#[test]
fn boot_s_first_act_lays_every_byte_of_the_page_below_its_stack_and_hands_on_what_the_firmware_handed(
) {
    for carriers in [CARRIERS, board()] {
        for hart in Hart::ALL {
            let Number(number) = carriers.number(hart);
            for before in [0, 0xFF] {
                let mut page = Memory::of(before);
                let laid = lay_below(handed(number, DESCRIPTION), &mut page);
                assert!(page.bytes.iter().all(|byte| *byte == below::PATTERN));
                let booting = booting(&carriers, laid).ok().unwrap();
                assert_eq!(booting.hart(), hart);
                assert_eq!(booting.number(), carriers.number(hart));
                assert_eq!(booting.description(), DESCRIPTION);
            }
        }
    }
}

#[test]
fn boot_leaves_only_once_every_byte_of_the_page_below_its_stack_is_still_the_pattern() {
    for hart in Hart::ALL {
        let (started, _) = asked(&CARRIERS, hart, |_| Answer::Success);
        let held = held_below(started.ok().unwrap(), &laid_page());
        assert!(held.is_ok(), "{hart:?}");
    }
    let last = sos_parts::page::PAGE_LEN - 1;
    for (at, value) in [(0, 0), (1, 0xFF), (2048, 0x30), (last, 0xA4)] {
        let mut page = laid_page();
        page.bytes[at] = value;
        let (started, _) = asked(&CARRIERS, Hart::H0, |_| Answer::Success);
        let refused = held_below(started.ok().unwrap(), &page).err();
        assert!(
            matches!(
                refused,
                Some(Why::StackPastItsPages { at: found_at, found: Some(found) })
                    if found_at == at && found == value
            ),
            "{at} {value:#x}"
        );
    }
    let mut unread = laid_page();
    unread.readable = false;
    let (started, _) = asked(&CARRIERS, Hart::H0, |_| Answer::Success);
    let refused = held_below(started.ok().unwrap(), &unread).err();
    assert!(matches!(
        refused,
        Some(Why::StackPastItsPages { at: 0, found: None })
    ));
}

#[test]
fn boot_leaves_for_its_own_kernel_s_routine_with_its_own_number() {
    for carriers in [CARRIERS, board()] {
        for hart in Hart::ALL {
            let (started, _) = asked(&carriers, hart, |_| Answer::Success);
            let held = held_below(started.ok().unwrap(), &laid_page());
            let leaving = held.ok().unwrap().leaving().ok().unwrap();
            assert_eq!(leaving.number(), carriers.number(hart));
            assert_eq!(leaving.routine(), routine::start(hart).unwrap());
            for other in Hart::ALL.into_iter().filter(|other| *other != hart) {
                assert_ne!(leaving.routine(), routine::start(other).unwrap());
            }
        }
    }
}

/// The three values boot hands on in registers are two words each, in the order of the
/// registers: the number and then the address.
#[test]
fn what_boot_hands_on_in_two_registers_is_two_words_in_their_order() {
    assert_eq!(
        (size_of::<FromFirmware>(), align_of::<FromFirmware>()),
        (16, 8)
    );
    assert_eq!(
        (
            offset_of!(FromFirmware, number),
            offset_of!(FromFirmware, description)
        ),
        (0, 8)
    );
    assert_eq!((size_of::<Start>(), align_of::<Start>()), (16, 8));
    assert_eq!(
        (offset_of!(Start, number), offset_of!(Start, routine)),
        (0, 8)
    );
    assert_eq!((size_of::<Leaving>(), align_of::<Leaving>()), (16, 8));
    assert_eq!(
        (offset_of!(Leaving, number), offset_of!(Leaving, routine)),
        (0, 8)
    );
}

#[test]
fn a_started_hart_s_timer_is_set_past_every_reading_the_counter_reaches() {
    assert_eq!(NEVER, u64::MAX);
    // The counter reaches it after this many years, at its rate.
    let years = NEVER / sos_clock::RATE / (60 * 60 * 24 * 366);
    assert!(years > 50_000, "{years}");
}
