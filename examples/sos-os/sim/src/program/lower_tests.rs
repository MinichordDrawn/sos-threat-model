//! The tests of the lower screen in the simulator, `records/briefs/141`, decided 5 and 6:
//! what a send sends below the kernel's rows, the menu's or the shown program's, and what
//! the status says of who has the lower screen.

use super::*;
use crate::{Machine, Outcome};
use sos_parts::program::{Name, ALONE, WITH_A_COUNTER};
use sos_parts::screen::lower::{group, LowerRow, LOWER, LOWER_A_SEND};
use sos_parts::screen::row::Row;
use sos_period::program::{Call, Scoped};
use sos_period::Entry;

/// A row's cells as text, without the spaces at their end.
fn text(row: &Row) -> String {
    let cells: String = row
        .cells()
        .iter()
        .map(|cell| char::from(cell.get()))
        .collect();
    cells.trim_end().to_string()
}

/// The lower row a screen's row is at, if it is one.
fn lower(row: &Row) -> Option<LowerRow> {
    LowerRow::ALL
        .into_iter()
        .find(|lower| lower.place() == row.place())
}

/// The send's outcome of one clean period of `machine`, both scopes.
fn send_of(machine: &mut Machine) -> Outcome {
    let scopes = machine.clean_scopes().unwrap();
    scopes
        .kernel
        .into_iter()
        .find(|outcome| outcome.entry == Entry::Send)
        .unwrap()
}

/// The lower rows a send sent, in order.
fn lower_rows(send: &Outcome) -> Vec<(usize, String)> {
    send.sent
        .iter()
        .filter_map(|row| lower(row).map(|at| (at.index(), text(row))))
        .collect()
}

/// The rows a send sends below the kernel's, by the rule: `first`, then the scan's group of
/// the period, a row of both once.
fn want_rows(first: &[usize], period: u64) -> Vec<usize> {
    let mut rows: Vec<usize> = first.to_vec();
    for row in group(sos_types::Tick::new(period)) {
        if !rows.contains(&row.index()) {
            rows.push(row.index());
        }
    }
    rows
}

/// Decided 5, the menu shown: every send sends the menu's rows, the title's, the blank one
/// and the choices', and then the scan's group, each where the kernel's rows end; the
/// first says `SOS OS`, the second nothing (`records/briefs/150`, decided 6), then a row
/// for the table's program and one for `exit`, the mark's choice told apart. Decided 6:
/// the status says the menu has the lower screen.
#[test]
fn with_the_menu_shown_each_send_sends_the_menu_s_rows_and_then_the_scan_s_group() {
    let mut machine = Machine::boot_system(WITH_A_COUNTER).unwrap();
    for period in 1..=7 {
        let send = send_of(&mut machine);
        let rows = lower_rows(&send);
        let at: Vec<usize> = rows.iter().map(|(at, _)| *at).collect();
        assert_eq!(at, want_rows(&[0, 1, 2, 3], period), "period {period}");
        assert!(at.len() <= LOWER_A_SEND);
        assert_eq!(rows[0].1, "SOS OS");
        assert_eq!(rows[1].1, "");
        assert_eq!(rows[2].1, "> counter <");
        assert_eq!(rows[3].1, "> exit");
        for (_, said) in &rows[4..] {
            assert_eq!(said, "", "period {period}");
        }
        assert!(
            text(&send.sent[0]).ends_with("lower: menu"),
            "{}",
            text(&send.sent[0])
        );
        // The lower rows follow the kernel's: the status's four and the value's two.
        assert_eq!(send.sent[6].place(), LOWER[0]);
    }
}

/// Decided 5, a program shown: with its permit and its slot for the round labelled for it,
/// a send sends the rows that changed, the lowest first, and then the scan's group, the
/// rows as the program's slot for the round holds them. The counter's first row changes in
/// every step. Decided 6: the status names the program and its round.
#[test]
fn with_a_program_shown_each_send_sends_the_rows_that_changed_and_then_the_scan_s_group() {
    let mut machine = Machine::boot_system(WITH_A_COUNTER).unwrap();
    machine.type_in(b" ");
    // Period 1 chooses the counter; from period 2 it is shown and steps, round 1 made in
    // period 2's work and recorded in its record, after the send: so the send of period 2
    // reads round 0, the value at boot, of which no row changed, and each send after reads
    // the round recorded in the period before.
    let _ = send_of(&mut machine);
    for period in 2..=8_u64 {
        let send = send_of(&mut machine);
        let rows = lower_rows(&send);
        let at: Vec<usize> = rows.iter().map(|(at, _)| *at).collect();
        let changed: &[usize] = if period == 2 { &[] } else { &[0] };
        assert_eq!(at, want_rows(changed, period), "period {period}");
        let steps = period - 2;
        let first = rows.iter().find(|(at, _)| *at == 0);
        let first = first.map_or_else(
            || {
                let round = sos_types::program::Round::new(steps);
                let held = machine.read_program(Name::Bytes(round.slot())).unwrap();
                String::from_utf8(held[16..96].to_vec())
                    .unwrap()
                    .trim_end()
                    .to_string()
            },
            |(_, said)| said.clone(),
        );
        assert_eq!(
            first,
            format!("counter: steps {steps:020}, keys {:020}", 0),
            "period {period}"
        );
        let status = text(&send.sent[0]);
        assert!(
            status.ends_with(&format!("lower: counter round {steps:020}")),
            "{status}"
        );
        let round = sos_types::program::Round::new(steps);
        let held = machine.read_program(Name::Bytes(round.slot())).unwrap();
        for row in send.sent.iter().filter(|row| lower(row).is_some()) {
            let at = lower(row).unwrap();
            let cells = &held[16 + at.index() * 80..16 + (at.index() + 1) * 80];
            let sent: Vec<u8> = row.cells().iter().map(|cell| cell.get()).collect();
            assert_eq!(sent, cells, "period {period}, row {}", at.index());
        }
    }
}

/// Decided 5, a program shown with no permit: nothing of the lower screen is sent, and the
/// status says whose answer stopped it. Here member 1's answer about the program, H0's
/// copy, is changed by hand before the send: H0's gate for the program finds it not there.
#[test]
fn with_a_program_shown_and_no_permit_nothing_of_the_lower_screen_is_sent() {
    let mut machine = Machine::boot_system(WITH_A_COUNTER).unwrap();
    machine.type_in(b" ");
    let _ = send_of(&mut machine);
    let _ = send_of(&mut machine);
    machine.tick().unwrap();
    let mut send = None;
    for entry in sos_period::program::with_a_program() {
        match entry {
            Scoped::Kernel(Entry::Send) => {
                let name = Name::About {
                    by: sos_types::Third::One,
                    copy: sos_types::Hart::H0,
                };
                let length = machine.read_program(name).unwrap().len();
                machine
                    .put_by_hand_program(name, &vec![0xEE; length])
                    .unwrap();
                send = Some(machine.run(Entry::Send, crate::Limit::Whole));
            }
            Scoped::Kernel(entry) => {
                let _ = machine.run(entry, crate::Limit::Whole);
            }
            Scoped::Program(entry) => {
                let _ = machine.run_program(entry, StepEnds::Calls(Call::InFirstHalf));
            }
        }
    }
    let send = send.unwrap();
    assert!(lower_rows(&send).is_empty());
    assert!(text(&send.sent[0]).ends_with("lower: counter round 00000000000000000001"));
    assert!(
        text(&send.sent[1]).ends_with("sides agree; stopped: OS member 1"),
        "{}",
        text(&send.sent[1])
    );
}

/// Decided 5: in the system alone a program chosen is no program, and nothing of the lower
/// screen is sent; the status says so, by the name the menu draws.
#[test]
fn in_the_system_alone_a_program_chosen_sends_nothing_of_the_lower_screen() {
    let mut machine = Machine::boot_system(ALONE).unwrap();
    machine.type_in(b" ");
    let _ = send_of(&mut machine);
    let send = send_of(&mut machine);
    assert!(lower_rows(&send).is_empty());
    let name = core::str::from_utf8(sos_parts::program::MACHINE_PROGRAM.name).unwrap();
    assert!(text(&send.sent[0]).ends_with(&format!("lower: {name}")));
    assert!(text(&send.sent[1]).ends_with("sides agree; stopped: no program"));
}
