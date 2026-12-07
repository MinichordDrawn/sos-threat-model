//! Tests of H0's send as the kernel makes it: over memory as boot fills it and period 1 runs
//! it to the out slice, begun by the edge of that slice, each row handed to the firmware in
//! one call of its bytes.

extern crate alloc;

use super::*;
use crate::begin::{at_edge, Edge};
use alloc::vec::Vec;
use sos_clock::{start_of, Reading, Slice, THIS_BUILD};
use sos_pages::fake::Fake;
use sos_pages::store::Memory;
use sos_parts::fixed::{Fixed, Kind, Owner};
use sos_parts::input::{Input, END_KEY};
use sos_parts::kernel_part::KernelPart;
use sos_parts::map::Name;
use sos_parts::program::value::cells_of;
use sos_parts::program::{Name as ProgramName, VALUE_LEN};
use sos_parts::screen::lower::group;
use sos_parts::screen::PLACE_LEN;
use sos_parts::tables::Row;
use sos_period::{run_entry, schedule, Entry, Period, SliceFor};
use sos_types::{Finding, First, Hart, Seat, SlotId, Third, Tick, Verdict};
use sos_types::{Instance, Part, Round, Side};

/// Memory as boot fills it, with period 1 run entry by entry up to the send.
fn before_send() -> Fake {
    let mut memory = crate::boot::booted(Fake::filled(0));
    let now = Period::new(Tick::new(1)).unwrap();
    for entry in schedule().take_while(|entry| *entry != Entry::Send) {
        run_entry(&mut Memory::without_device(&mut memory), now, entry).unwrap();
    }
    memory
}

/// The send the edge at the start of period 1's out slice begins on H0.
fn out() -> Out {
    let slice = Slice::every()
        .find(|slice| slice.is() == SliceFor::Out)
        .unwrap();
    let reading = start_of(Tick::new(1)) + THIS_BUILD.start(slice);
    match at_edge(Hart::H0, Reading::from_counter(reading)) {
        Edge::Send { out, .. } => out,
        other => unreachable!("{other:?}"),
    }
}

/// The firmware, as the tests have it: every call kept apart, and the call numbered
/// `refuse`, from 0, refused.
struct Calls {
    calls: Vec<Vec<u8>>,
    refuse: usize,
}

impl Calls {
    fn refusing(refuse: usize) -> Calls {
        Calls {
            calls: Vec::new(),
            refuse,
        }
    }
}

impl Firmware for &mut Calls {
    fn write<const N: usize>(&mut self, bytes: &[u8; N]) -> Result<(), Refused> {
        let call = self.calls.len();
        self.calls.push(bytes.to_vec());
        if call == self.refuse {
            Err(Refused)
        } else {
            Ok(())
        }
    }
}

/// A way out that takes every row and the leaving.
struct Taking;

impl WayOut for Taking {
    type Refused = ();

    fn row(&mut self, _: &sos_parts::screen::row::Row) -> Result<(), ()> {
        Ok(())
    }

    fn leave(&mut self, _: Leaving) -> Result<(), ()> {
        Ok(())
    }
}

/// The end not asked, as a send that sends nothing gives it back: for the tests of the
/// order and of the stop, since only `period`'s send makes a `TheEnd`.
pub(crate) fn not_asked() -> TheEnd {
    sos_period::Sent::NOTHING.send(&mut Taking).unwrap()
}

/// The end asked, as the send gives it back: H0's send of period 1 over memory as boot
/// fills it and period 1 runs it, with both sides' slots for round 0 holding a value whose
/// end is set.
pub(crate) fn asked() -> TheEnd {
    let mut memory = ended_on(&Side::ALL);
    let now = Period::new(Tick::new(1)).unwrap();
    let sent = sos_period::run_send(&Memory::without_device(&mut memory), now).unwrap();
    let end = sent.send(&mut Taking).unwrap();
    assert!(end.asked());
    end
}

/// A call's cells as text, without the spaces at their end.
fn cells(call: &[u8]) -> &str {
    core::str::from_utf8(&call[PLACE_LEN..]).unwrap().trim_end()
}

#[test]
fn the_send_hands_the_firmware_each_row_in_one_call_of_its_bytes_the_status_s_then_the_value_s() {
    let mut memory = before_send();
    let mut calls = Calls::refusing(usize::MAX);
    assert!(send_asking(
        &Memory::without_device(&mut memory),
        out(),
        &mut Screen(&mut calls)
    )
    .is_ok());
    assert_eq!(calls.calls.len(), 12);
    // Period 1's scan begins at the value's second row, the sixth of the screen, and goes
    // round to its first, the fifth. Then the lower screen, the menu shown at boot
    // (`records/briefs/141`, decided 5; `records/briefs/150`, decided 6): its title's, the
    // blank one and its two choices' rows, the seventh to the tenth, and then period 1's
    // group of the scan, the lower rows 3 to 5, but 3, the menu's last, sent once.
    for (call, row) in calls
        .calls
        .iter()
        .zip([1, 2, 3, 4, 6, 5, 7, 8, 9, 10, 11, 12])
    {
        let code = alloc::format!("\x1b[{row:02};01H");
        assert_eq!(&call[..PLACE_LEN], code.as_bytes(), "{row}");
        assert!(!call.contains(&b'\n'), "{row}");
    }
    assert_eq!(
        cells(&calls.calls[0]),
        "status of period 00000000000000000001 lower: menu"
    );
    assert_eq!(
        cells(&calls.calls[1]),
        "permit for 00000000000000000000, sides agree"
    );
    // Before period 1 no vote and no second answer was written: boot's are not there.
    assert_eq!(cells(&calls.calls[2]), "before: H0 not there");
    assert_eq!(cells(&calls.calls[3]), "coordinator not there");
    assert_eq!(
        cells(&calls.calls[4]),
        "value: typed 00000000000000000000 last ................................ end no"
    );
    assert_eq!(
        cells(&calls.calls[5]),
        "value: counter 00000000000000000000"
    );
    // The menu, its mark at boot on the machine's one program, Bonk; and spaces.
    assert_eq!(cells(&calls.calls[6]), "SOS OS");
    assert_eq!(cells(&calls.calls[7]), "");
    assert_eq!(cells(&calls.calls[8]), "> bonk <");
    assert_eq!(cells(&calls.calls[9]), "> exit");
    for call in &calls.calls[10..] {
        assert_eq!(cells(call), "");
    }
}

#[test]
fn a_row_the_firmware_refuses_stops_h0_as_a_refused_line_did_and_no_row_follows_it() {
    for refuse in 0..12 {
        let mut memory = before_send();
        let mut calls = Calls::refusing(refuse);
        assert!(matches!(
            send_asking(
                &Memory::without_device(&mut memory),
                out(),
                &mut Screen(&mut calls)
            ),
            Err(Why::RefusedConsole)
        ));
        assert_eq!(calls.calls.len(), refuse + 1, "{refuse}");
    }
}

/// Memory before period 1's send, with `sides`' slots for round 0, the round H0 holds,
/// holding a value of the kernel's part whose end is set.
fn ended_on(sides: &[Side]) -> Fake {
    let mut memory = before_send();
    let ended = KernelPart::START
        .next(&Input::of(&[END_KEY]).unwrap())
        .unwrap()
        .encode();
    for side in sides {
        memory.edit(
            Name::Bytes {
                row: Row::all().next().unwrap(),
                instance: Instance::Side(*side),
                slot: Round::ZERO.slot(),
            },
            |held| held.copy_from_slice(&ended),
        );
    }
    memory
}

/// `records/briefs/114`, decided 1: what the kernel's send gives back says whether the end
/// is asked, `period`'s value: asked where both sides' slots for the round hold the end
/// and the value's rows were handed out; not where one side alone holds it; and nothing at
/// all where either of the value's rows is refused.
#[test]
fn the_send_asks_the_end_only_where_both_sides_hold_it_and_its_rows_were_handed_out() {
    let mut memory = ended_on(&Side::ALL);
    let mut calls = Calls::refusing(usize::MAX);
    let end = send_asking(
        &Memory::without_device(&mut memory),
        out(),
        &mut Screen(&mut calls),
    );
    assert!(matches!(end, Ok(end) if end.asked()));
    assert_eq!(calls.calls.len(), 13);
    for side in Side::ALL {
        let mut memory = ended_on(&[side]);
        let mut calls = Calls::refusing(usize::MAX);
        let end = send_asking(
            &Memory::without_device(&mut memory),
            out(),
            &mut Screen(&mut calls),
        );
        assert!(matches!(end, Ok(end) if !end.asked()), "{side:?}");
        assert_eq!(calls.calls.len(), 4, "{side:?}");
    }
    for refuse in [4, 5] {
        let mut memory = ended_on(&Side::ALL);
        let mut calls = Calls::refusing(refuse);
        let end = send_asking(
            &Memory::without_device(&mut memory),
            out(),
            &mut Screen(&mut calls),
        );
        assert!(matches!(end, Err(Why::RefusedConsole)), "{refuse}");
        assert_eq!(calls.calls.len(), refuse + 1, "{refuse}");
    }
}

/// `records/briefs/115`, decided 3: where the end is asked the firmware is handed the
/// leaving after the rows, in one call of its own, as a row is; a leaving it refuses stops
/// H0 as a refused row does, and asks no end.
#[test]
fn where_the_end_is_asked_the_firmware_is_handed_the_leaving_last_in_one_call() {
    let mut memory = ended_on(&Side::ALL);
    let mut calls = Calls::refusing(usize::MAX);
    let end = send_asking(
        &Memory::without_device(&mut memory),
        out(),
        &mut Screen(&mut calls),
    );
    assert!(matches!(end, Ok(end) if end.asked()));
    assert_eq!(calls.calls.len(), 13);
    assert_eq!(calls.calls[12], b"\x1b[24;01H\x1b[?25h\r\n");
    assert_eq!(calls.calls[12], sos_parts::screen::LEAVING);
    assert!(calls.calls[..12].iter().all(|call| call.len() == ROW_LEN));
    let mut memory = ended_on(&Side::ALL);
    let mut calls = Calls::refusing(12);
    let end = send_asking(
        &Memory::without_device(&mut memory),
        out(),
        &mut Screen(&mut calls),
    );
    assert!(matches!(end, Err(Why::RefusedConsole)));
    let mut memory = before_send();
    let mut calls = Calls::refusing(usize::MAX);
    let end = send_asking(
        &Memory::without_device(&mut memory),
        out(),
        &mut Screen(&mut calls),
    );
    assert!(matches!(end, Ok(end) if !end.asked()));
    assert_eq!(calls.calls.len(), 12);
}

/// Memory before period 1's send with Bonk shown: both sides' slots for round 0 hold the
/// kernel's value with the menu's choice made, and, where `permitted`, H0's own copies of
/// the program's ring's four first answers and of the OS members' three about it clear for
/// the program's round 0 in period 1, as that period's looks write them.
pub(crate) fn bonk_shown(permitted: bool) -> Fake {
    let mut memory = before_send();
    let chosen = KernelPart::START
        .next(&Input::of(b" ").unwrap())
        .unwrap()
        .encode();
    for side in Side::ALL {
        memory.edit(
            Name::Bytes {
                row: Row::all().next().unwrap(),
                instance: Instance::Side(side),
                slot: Round::ZERO.slot(),
            },
            |held| held.copy_from_slice(&chosen),
        );
    }
    if permitted {
        use sos_types::program::{About, First, Round, Verdict};
        let clear = Verdict::Clear { round: Round::ZERO };
        let first = First::new(Tick::new(1), clear).encode();
        for by in Seat::ALL {
            memory.program_edit(ProgramName::First { by, copy: Hart::H0 }, |held| {
                held.copy_from_slice(&first)
            });
        }
        let about = About::new(Tick::new(1), clear).encode();
        for by in Third::ALL {
            memory.program_edit(ProgramName::About { by, copy: Hart::H0 }, |held| {
                held.copy_from_slice(&about)
            });
        }
    }
    memory
}

/// `records/briefs/141`, decided 5 and 6, on the machine: with the machine's program, Bonk,
/// shown, the kernel's send reads it. With H0's permit for it and the slot for its round
/// labelled for it, as boot leaves the slot for round 0, the send sends period 1's group of
/// the scan, the lower rows 3 to 5, each as the slot's bytes hold it, and no row that
/// changed, since none did at boot; and the status says Bonk has the lower screen. With no
/// permit, no lower row, and the status says whose answer stopped it.
#[test]
fn with_bonk_shown_the_send_sends_its_rows_from_its_slot_where_h0_has_its_permit_for_it() {
    let mut memory = bonk_shown(true);
    let value = memory.program_name(ProgramName::Bytes(SlotId::Zero));
    let value: &[u8; VALUE_LEN] = value.as_slice().try_into().unwrap();
    let mut calls = Calls::refusing(usize::MAX);
    assert!(send_asking(
        &Memory::without_device(&mut memory),
        out(),
        &mut Screen(&mut calls)
    )
    .is_ok());
    assert_eq!(
        calls.calls.len(),
        6 + 3,
        "{:?}",
        calls
            .calls
            .iter()
            .map(|call| cells(call))
            .collect::<Vec<_>>()
    );
    let first = cells(&calls.calls[0]);
    assert!(
        first.ends_with("lower: bonk round 00000000000000000000"),
        "{first}"
    );
    assert!(!cells(&calls.calls[1]).contains("stopped"));
    for (call, at) in calls.calls[6..].iter().zip(group(Tick::new(1))) {
        assert_eq!(call[..PLACE_LEN], at.place().code(), "{at:?}");
        let want: Vec<u8> = cells_of(value, at).iter().map(|cell| cell.get()).collect();
        assert_eq!(&call[PLACE_LEN..], &want[..], "{at:?}");
    }
    let mut memory = bonk_shown(false);
    let mut calls = Calls::refusing(usize::MAX);
    assert!(send_asking(
        &Memory::without_device(&mut memory),
        out(),
        &mut Screen(&mut calls)
    )
    .is_ok());
    assert_eq!(calls.calls.len(), 6);
    let first = cells(&calls.calls[0]);
    assert!(
        first.ends_with("lower: bonk round 00000000000000000000"),
        "{first}"
    );
    // The first of the seven answers that is not there stops it: the coordinator's.
    let second = cells(&calls.calls[1]);
    assert!(second.ends_with("; stopped: coordinator"), "{second}");
}

#[test]
fn a_first_answer_naming_h0_s_own_kernel_sends_nothing() {
    let mut memory = before_send();
    let code = Fixed::of(Owner::Kernel(Hart::H0), Kind::Code).unwrap().id();
    let finding = First::new(Tick::new(1), Verdict::Found(Finding::FixedDiffers(code)));
    memory.edit(
        Name::First {
            by: Seat::Coordinator,
            copy: Hart::H0,
        },
        |held| held.copy_from_slice(&finding.encode()),
    );
    let mut calls = Calls::refusing(usize::MAX);
    assert!(send_asking(
        &Memory::without_device(&mut memory),
        out(),
        &mut Screen(&mut calls)
    )
    .is_ok());
    assert!(calls.calls.is_empty());
}
