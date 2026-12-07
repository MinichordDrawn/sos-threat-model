//! The send held to `edge.md`, "The send", over the plain store: a clean period's rows, H0
//! silent where a first answer names its own kernel, the status's rows with no permit, the
//! sides that differ, and the order rows are handed out in, each at its place.

extern crate alloc;

use super::spent::Pair;
use super::*;
use crate::carry::LARGEST;
use crate::plain::{at, now, Plain};
use crate::value::value_rows;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use sos_parts::counter::Counter;
use sos_parts::fixed::Kind;
use sos_parts::input::{Input, END_KEY};
use sos_parts::kernel_part::{KernelPart, KERNEL_PART_LEN};
use sos_parts::map::Name;
use sos_parts::screen::row::Place;
use sos_parts::screen::shown::{STATUS, VALUE};
use sos_parts::tables::Row as TableRow;
use sos_parts::tables::{PARTS, PART_TABLE};
use sos_rules::gate::Reason;
use sos_rules::read::AnswerReason;
use sos_rules::row::STATUS_ROWS;
use sos_rules::status::Before;
use sos_rules::status::Sides;
use sos_rules::view::SlotView;
use sos_types::{Instance, Part, Phase, Round, Seat, Side, SlotId, Third, Tick};

/// One clean period before, so the send is in period 2, with round 1 held in slot 1.
fn before_send() -> Plain {
    at(1, Phase::SecondLook)
}

/// One thing a way out was handed: a row, or the leaving.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Handed {
    /// A row.
    Row(Row),
    /// The leaving.
    Leaving,
}

/// What a way out was handed, in order.
#[derive(Default)]
struct Kept(Vec<Handed>);

impl WayOut for Kept {
    type Refused = ();

    fn row(&mut self, row: &Row) -> Result<(), ()> {
        self.0.push(Handed::Row(*row));
        Ok(())
    }

    fn leave(&mut self, leaving: Leaving) -> Result<(), ()> {
        assert_eq!(leaving.bytes(), sos_parts::screen::LEAVING);
        self.0.push(Handed::Leaving);
        Ok(())
    }
}

/// What the send gives back, from `store`, in period 2.
fn sent(store: &Plain) -> Sent {
    send(store, now(2), &Alone).unwrap()
}

/// The rows `sent` hands out.
fn rows(sent: &Sent) -> Vec<Row> {
    rows_and_end(sent).0
}

/// Everything `sent` hands out, in order, the leaving among it.
fn handed(sent: &Sent) -> Vec<Handed> {
    let mut kept = Kept::default();
    let _ = sent.send(&mut kept).unwrap();
    kept.0
}

/// The rows `sent` hands out, and whether it asks the end.
fn rows_and_end(sent: &Sent) -> (Vec<Row>, TheEnd) {
    let mut kept = Kept::default();
    let end = sent.send(&mut kept).unwrap();
    let rows = kept
        .0
        .into_iter()
        .filter_map(|handed| match handed {
            Handed::Row(row) => Some(row),
            Handed::Leaving => None,
        })
        .collect();
    (rows, end)
}

/// A row's cells as text, without the spaces at its end.
fn text(row: &Row) -> String {
    let text: String = row
        .cells()
        .iter()
        .map(|cell| char::from(cell.get()))
        .collect();
    String::from(text.trim_end())
}

/// H0's copy of the first answer of the observer in `by`.
fn first_of(by: Seat) -> Name {
    Name::First { by, copy: OUT }
}

/// A first answer of period 2 saying `finding`.
fn found(finding: Finding) -> [u8; ANSWER_LEN] {
    First::new(Tick::new(2), Verdict::Found(finding)).encode()
}

/// A finding that `hart`'s own kernel's code or page table differs.
fn kernel_differs(hart: Hart, kind: Kind) -> Finding {
    Finding::FixedDiffers(Fixed::of(Owner::Kernel(hart), kind).unwrap().id())
}

#[test]
fn a_clean_period_sends_its_status_s_rows_with_a_permit_and_then_the_value_s_rows_each_at_its_place(
) {
    let sent = sent(&before_send());
    let rows = rows(&sent);
    // The kernel's rows, the menu's four, its title's, the blank one and its two choices',
    // and the scan's group of period 2, the lower screen's seventh to ninth rows
    // (`records/briefs/141`, decided 5; `records/briefs/150`, decided 6).
    assert_eq!(rows.len(), STATUS_ROWS + 2 + 4 + 3);
    let texts: Vec<String> = rows.iter().map(text).collect();
    assert_eq!(
        texts,
        [
            "status of period 00000000000000000002 lower: menu",
            "permit for 00000000000000000001, sides agree",
            "before: all yes for 00000000000000000000",
            "",
            "value: counter 00000000000000000001",
            "value: typed 00000000000000000000 last ................................ end no",
            "SOS OS",
            "",
            "> bonk <",
            "> exit",
            "",
            "",
            "",
        ]
    );
    let places: Vec<_> = rows.iter().map(Row::place).collect();
    assert_eq!(places[..STATUS_ROWS], STATUS);
    assert_eq!(places[STATUS_ROWS..STATUS_ROWS + 2], VALUE);
    let lower = sos_parts::screen::lower::LOWER;
    assert_eq!(
        places[STATUS_ROWS + 2..],
        [lower[0], lower[1], lower[2], lower[3], lower[6], lower[7], lower[8]]
    );
}

/// The status of `period`'s send, with a clean period 2's gate and reading of the period
/// before: what the scan reads the period from.
fn a_status_of(period: u64) -> Status {
    let clean = a_status();
    status::status(
        Tick::new(period),
        clean.gate(),
        &[[0; sos_types::VOTE_LEN]; sos_types::HARTS],
        &[[0; ANSWER_LEN]; OBSERVERS],
    )
}

/// `records/briefs/121`, decided 2: the value's rows a send hands out are those the scan
/// gives for its period, in the scan's order, after the status's rows: in an even period
/// the first row and then the second, in an odd one the second and then the first.
#[test]
fn the_value_s_rows_are_handed_out_in_the_order_the_scan_gives_for_the_send_s_period() {
    let part = KernelPart::START
        .next(&Input::of(b"hello").unwrap())
        .unwrap();
    let rows_of_part = sos_parts::screen::shown::value(&part);
    for period in [2, 3, 4, 7, u64::MAX] {
        let status = a_status_of(period);
        let sent = Sent::rows_of(Rows {
            status,
            value: Some(Twice::of_bytes(side_of(part), side_of(part))),
            lower: Lower::NOTHING,
        });
        let mut want = shown::status(&status).to_vec();
        for which in shown::scan(Tick::new(period)) {
            want.push(rows_of_part[which]);
        }
        let first = usize::try_from(period % 2).unwrap();
        assert_eq!(want[STATUS_ROWS], rows_of_part[first], "{period}");
        assert_eq!(want[STATUS_ROWS + 1], rows_of_part[1 - first], "{period}");
        assert_eq!(rows(&sent), want, "{period}");
    }
}

/// `records/briefs/121`, decided 3: each row is compared as the last act before its call,
/// and rows that differ are not sent, nor any after them in that send. Two sides with the
/// same counter and the end set on both, typed apart, agree on the first row and differ on
/// the second: an even period hands out the first and stops; an odd one, whose scan begins
/// with the second, hands out no value's row. Neither asks the end.
#[test]
fn a_row_whose_two_workings_differ_is_not_sent_nor_any_row_after_it_and_no_end_is_asked() {
    let a = KernelPart::START
        .next(&Input::of(&[END_KEY]).unwrap())
        .unwrap();
    let b = KernelPart::START
        .next(&Input::of(&[b'x', END_KEY]).unwrap())
        .unwrap();
    assert!(a.end() && b.end() && a.counter() == b.counter());
    let (rows_a, rows_b) = (
        sos_parts::screen::shown::value(&a),
        sos_parts::screen::shown::value(&b),
    );
    assert_eq!(rows_a[0], rows_b[0]);
    assert_ne!(rows_a[1], rows_b[1]);
    for (period, value) in [(2, vec![rows_a[0]]), (3, vec![])] {
        let status = a_status_of(period);
        let sent = Sent::rows_of(Rows {
            status,
            value: Some(Twice::of_bytes(side_of(a), side_of(b))),
            lower: Lower::NOTHING,
        });
        let mut want = shown::status(&status).to_vec();
        want.extend(value);
        let (got, end) = rows_and_end(&sent);
        assert_eq!(got, want, "{period}");
        assert!(!end.asked(), "{period}");
        assert!(!handed(&sent).contains(&Handed::Leaving), "{period}");
    }
}

#[test]
fn the_status_row_is_the_status_of_what_the_send_read() {
    let store = before_send();
    let Some(rows) = sent(&store).rows().copied() else {
        unreachable!()
    };
    let first = Seat::ALL.map(|by| store.read(first_of(by)).unwrap().try_into().unwrap());
    let votes = Hart::ALL.map(|by| {
        store
            .read(Name::Vote { by, copy: OUT })
            .unwrap()
            .try_into()
            .unwrap()
    });
    let seconds = Seat::ALL.map(|by| {
        store
            .read(Name::Second { by, copy: OUT })
            .unwrap()
            .try_into()
            .unwrap()
    });
    let permit = gate::permit_or_reason(Tick::new(2), OUT, Round::new(1), &first).unwrap();
    let spent = permit.spend(Tick::new(2), OUT, Round::new(1)).unwrap();
    let row = TableRow::all().next().unwrap();
    let view = |side| {
        let (instance, slot) = (Instance::Side(side), SlotId::One);
        let label = store.read(Name::Label {
            row,
            instance,
            slot,
        });
        let bytes = store.read(Name::Bytes {
            row,
            instance,
            slot,
        });
        [SlotView::new(
            label.unwrap().try_into().unwrap(),
            bytes.unwrap(),
        )]
    };
    let (a, b) = (view(Side::A), view(Side::B));
    let gate = Gate::permitted(spent, &PART_TABLE, &a, &b);
    assert!(matches!(gate, Gate::Permit(permitted) if permitted.sides() == Sides::Agree));
    // The kernel's value says the menu is shown (`records/briefs/141`, decided 6).
    let gate = gate.with_lower(sos_rules::status::Lower::Menu);
    let want = status::status(Tick::new(2), gate, &votes, &seconds);
    assert_eq!(rows.status(), want);
    assert_eq!(want.before(), Before::Yes { round: Round::ZERO });
}

#[test]
fn a_first_answer_naming_h0_s_own_kernel_silences_the_send_whether_or_not_it_is_the_reason() {
    for kind in [Kind::Code, Kind::PageTable] {
        for by in Seat::ALL {
            let mut store = before_send();
            store.put(first_of(by), &found(kernel_differs(Hart::H0, kind)));
            assert_eq!(sent(&store), Sent::NOTHING, "{by:?} {kind:?}");
            assert!(rows(&Sent::NOTHING).is_empty());
            // With the coordinator's answer not there, the reason is the coordinator's,
            // and the send is still silent.
            if by != Seat::Coordinator {
                store.put(first_of(Seat::Coordinator), &[0; ANSWER_LEN]);
                assert_eq!(sent(&store), Sent::NOTHING, "{by:?} {kind:?}");
            }
            // Of another period, the same.
            let old = First::new(Tick::new(1), Verdict::Found(kernel_differs(Hart::H0, kind)));
            let mut store = before_send();
            store.put(first_of(by), &old.encode());
            assert_eq!(sent(&store), Sent::NOTHING, "{by:?} {kind:?}, old");
        }
    }
}

#[test]
fn a_first_answer_naming_another_hart_s_kernel_is_the_reason_in_the_status_row() {
    for hart in [Hart::H1, Hart::H2, Hart::H3] {
        let mut store = before_send();
        let finding = kernel_differs(hart, Kind::Code);
        store.put(first_of(Seat::Member(Third::One)), &found(finding));
        let rows = rows(&sent(&store));
        assert_eq!(rows.len(), STATUS_ROWS, "{hart:?}");
        let want = Gate::refused(Reason::Answer(AnswerReason::Found(
            Seat::Member(Third::One),
            finding,
        )));
        assert_eq!(text(&rows[0]), "status of period 00000000000000000002");
        assert!(text(&rows[1]).starts_with("member 1 found fixed differs, "));
        let Some(got) = sent(&store).rows().copied() else {
            unreachable!()
        };
        assert_eq!(got.status().gate(), want, "{hart:?}");
        assert_eq!(got.value(), None, "{hart:?}");
    }
}

#[test]
fn a_round_number_h0_does_not_hold_gives_the_status_row_alone_with_both_rounds() {
    let mut store = before_send();
    store.put(Name::Round(OUT), &Round::new(5).encode());
    let rows = rows(&sent(&store));
    assert_eq!(rows.len(), STATUS_ROWS);
    assert_eq!(
        text(&rows[1]),
        "all clear for 00000000000000000001, held 00000000000000000005"
    );
}

#[test]
fn a_side_s_slot_for_the_round_changed_after_the_look_differs_and_sends_no_value_row() {
    let row = TableRow::all().next().unwrap();
    for side in Side::ALL {
        let mut store = before_send();
        let name = Name::Bytes {
            row,
            instance: Instance::Side(side),
            slot: SlotId::One,
        };
        store.put(name, &KernelPart::untyped(Counter::new(9)).encode());
        let got = rows(&sent(&store));
        assert_eq!(got.len(), STATUS_ROWS, "{side:?}");
        assert_eq!(
            text(&got[1]),
            "permit for 00000000000000000001, sides differ"
        );
        let label = Name::Label {
            row,
            instance: Instance::Side(side),
            slot: SlotId::One,
        };
        let mut store = before_send();
        store.put(label, &sos_types::Label::Empty.encode());
        let got = rows(&sent(&store));
        assert!(text(&got[1]).ends_with("sides not labelled"), "{side:?}");
        let store = before_send().not_there(name);
        let got = rows(&sent(&store));
        assert!(text(&got[1]).ends_with("sides not labelled"), "{side:?}");
    }
}

/// `records/briefs/98-handback.md`, break P4: by the count of rows handed out, no value's
/// row where the sides for the round are not labelled, differ, or are no value, each read
/// from the store as the send reads it.
#[test]
fn no_value_s_row_is_handed_out_where_the_sides_are_not_labelled_differ_or_are_no_value() {
    let row = TableRow::all().next().unwrap();
    let place = |side| (row, Instance::Side(side), SlotId::One);
    let bytes = |side| {
        let (row, instance, slot) = place(side);
        Name::Bytes {
            row,
            instance,
            slot,
        }
    };
    let label = |side| {
        let (row, instance, slot) = place(side);
        Name::Label {
            row,
            instance,
            slot,
        }
    };
    let mut no_value = before_send();
    for side in Side::ALL {
        no_value.put(bytes(side), &[sos_types::PATTERN; KERNEL_PART_LEN]);
    }
    let mut cases = vec![("no value", no_value, Sides::NotAValue)];
    for side in Side::ALL {
        let mut empty = before_send();
        empty.put(label(side), &sos_types::Label::Empty.encode());
        let other = sos_types::Label::For {
            round: Round::new(7),
            made: Tick::new(1),
        };
        let mut another = before_send();
        another.put(label(side), &other.encode());
        let mut differ = before_send();
        differ.put(bytes(side), &KernelPart::untyped(Counter::new(9)).encode());
        cases.push(("label empty", empty, Sides::NotLabelled));
        cases.push(("labelled for another round", another, Sides::NotLabelled));
        cases.push((
            "not there",
            before_send().not_there(bytes(side)),
            Sides::NotLabelled,
        ));
        cases.push(("differ", differ, Sides::Differ));
    }
    for (what, store, sides) in cases {
        let got = sent(&store);
        assert_eq!(rows(&got).len(), STATUS_ROWS, "{what}");
        let Some(made) = got.rows().copied() else {
            unreachable!("{what}")
        };
        let Gate::Permit(permitted) = made.status().gate() else {
            unreachable!("{what}")
        };
        assert_eq!(permitted.sides(), sides, "{what}");
        assert_eq!(made.value(), None, "{what}");
    }
}

/// The status of a clean period 2's send.
fn a_status() -> Status {
    let Some(rows) = sent(&before_send()).rows().copied() else {
        unreachable!()
    };
    rows.status()
}

/// One side's bytes holding the counter `value`.
fn side(value: u64) -> [[u8; LARGEST]; PARTS] {
    [KernelPart::untyped(Counter::new(value)).encode()]
}

#[test]
fn the_value_s_rows_are_handed_out_only_where_their_two_workings_agree_and_after_the_status_s_rows()
{
    let status = a_status();
    let status_rows = shown::status(&status).to_vec();
    let one = value_rows(&[&KernelPart::untyped(Counter::new(1)).encode()]).unwrap();
    let with = |a, b| {
        Sent::rows_of(Rows {
            status,
            value: Some(Twice::of_bytes(a, b)),
            lower: Lower::NOTHING,
        })
    };
    let mut both = status_rows.clone();
    both.extend(one);
    assert_eq!(rows(&with(side(1), side(1))), both);
    assert_eq!(rows(&with(side(1), side(2))), status_rows);
    let mut not_a_value = side(1);
    not_a_value[0][15] ^= 0x01;
    assert_eq!(rows(&with(not_a_value, not_a_value)), status_rows);
    let none = Sent::rows_of(Rows {
        status,
        value: None,
        lower: Lower::NOTHING,
    });
    assert_eq!(rows(&none), status_rows);
}

/// A permit for round 1 spent in period 2, as a clean period 2's send spends it.
fn spent() -> gate::Spent {
    let store = before_send();
    let first = Seat::ALL.map(|by| store.read(first_of(by)).unwrap().try_into().unwrap());
    let permit = gate::permit_or_reason(Tick::new(2), OUT, Round::new(1), &first).unwrap();
    permit.spend(Tick::new(2), OUT, Round::new(1)).unwrap()
}

/// The label a clean period 2's sides have on their slot for round 1.
fn label_for_round_1() -> [u8; sos_types::LABEL_LEN] {
    let row = TableRow::all().next().unwrap();
    before_send()
        .read(Name::Label {
            row,
            instance: Instance::Side(Side::A),
            slot: SlotId::One,
        })
        .unwrap()
        .try_into()
        .unwrap()
}

/// Each side's bytes are copied out of that side's own slots: side B's rows are worked out
/// from B's bytes, never from A's, so the two workings of each value's row are of two
/// copyings-out.
/// The break of step 3's check (`records/briefs/102-handback.md`, part 7, break 1), side B's
/// bytes taken from side A's, makes the two workings one, and is caught here.
#[test]
fn each_side_s_working_is_of_its_own_copying_out() {
    let label = [0x5A; sos_types::LABEL_LEN];
    let one = KernelPart::untyped(Counter::new(1)).encode();
    let two = KernelPart::untyped(Counter::new(2)).encode();
    let pair = Pair::given([SlotView::new(&label, &one)], [SlotView::new(&label, &two)]);
    let twice = Twice::of(&pair).unwrap();
    assert_eq!(twice.rows_of_a(), value_rows(&[&one]));
    assert_eq!(twice.rows_of_b(), value_rows(&[&two]));
    assert_ne!(twice.rows_of_a(), twice.rows_of_b());
    let status = a_status();
    let sent = Sent::rows_of(Rows {
        status,
        value: Some(twice),
        lower: Lower::NOTHING,
    });
    assert_eq!(rows(&sent), shown::status(&status).to_vec());
}

/// `records/briefs/124-handback.md`, B17: the gate and the two copyings-out are made of one
/// pair of sides, each side's of its own. Of two sides that differ, the gate finds them
/// differing, and each copying-out is its own side's; of two alike, the gate finds them
/// agreeing. So a pair whose gate or copyings-out named one side twice is caught here, and
/// no call can name a side: the reading hands the one pair to both.
#[test]
fn the_gate_and_the_two_copyings_out_are_made_of_one_pair_each_side_its_own() {
    let label = label_for_round_1();
    let one = KernelPart::untyped(Counter::new(1)).encode();
    let two = KernelPart::untyped(Counter::new(2)).encode();
    let differ = Pair::given([SlotView::new(&label, &one)], [SlotView::new(&label, &two)]);
    let Gate::Permit(permitted) = differ.gate(spent()) else {
        unreachable!()
    };
    assert_eq!(
        (permitted.round(), permitted.sides()),
        (Round::new(1), Sides::Differ)
    );
    let twice = Twice::of(&differ).unwrap();
    assert_eq!(twice.rows_of_a(), value_rows(&[&one]));
    assert_eq!(twice.rows_of_b(), value_rows(&[&two]));
    let alike = Pair::given([SlotView::new(&label, &one)], [SlotView::new(&label, &one)]);
    let Gate::Permit(permitted) = alike.gate(spent()) else {
        unreachable!()
    };
    assert_eq!(permitted.sides(), Sides::Agree);
    // The other way round: side A's of the two, and side B's.
    let turned = Pair::given([SlotView::new(&label, &two)], [SlotView::new(&label, &one)]);
    let twice = Twice::of(&turned).unwrap();
    assert_eq!(twice.rows_of_a(), value_rows(&[&two]));
    assert_eq!(twice.rows_of_b(), value_rows(&[&one]));
}

#[test]
fn a_refused_row_hands_out_nothing_more() {
    /// A way out that takes `take` rows and refuses the next, counting every row handed it.
    struct Refusing {
        take: usize,
        handed: usize,
    }
    impl WayOut for Refusing {
        type Refused = ();
        fn row(&mut self, _: &Row) -> Result<(), ()> {
            self.handed += 1;
            if self.handed > self.take {
                Err(())
            } else {
                Ok(())
            }
        }
        fn leave(&mut self, _: Leaving) -> Result<(), ()> {
            self.handed += 1;
            Ok(())
        }
    }
    let sent = Sent::rows_of(Rows {
        status: a_status(),
        value: Some(Twice::of_bytes(side(1), side(1))),
        lower: Lower::NOTHING,
    });
    for take in 0..=STATUS_ROWS + 1 {
        let mut refusing = Refusing { take, handed: 0 };
        assert_eq!(sent.send(&mut refusing), Err(()));
        assert_eq!(refusing.handed, take + 1);
    }
}

/// The value with counter 1 after the end key alone was typed: its end is set.
fn ended() -> KernelPart {
    KernelPart::START
        .next(&Input::of(&[END_KEY]).unwrap())
        .unwrap()
}

/// One side's bytes holding `value`.
fn side_of(value: KernelPart) -> [[u8; LARGEST]; PARTS] {
    [value.encode()]
}

/// `records/briefs/114`, decided 1, and `121`, decided 4: the end is asked only where the
/// value's rows the scan gives are all handed out and each side's bytes, decoded apart, have
/// the end set. A side with the end and a side without differ on the second row, so no
/// end is asked and the first row alone is handed out, in period 2.
#[test]
fn the_end_is_asked_only_where_the_value_s_rows_are_handed_out_and_each_side_apart_has_it_set() {
    let status = a_status();
    let with = |a, b| {
        Sent::rows_of(Rows {
            status,
            value: Some(Twice::of_bytes(a, b)),
            lower: Lower::NOTHING,
        })
    };
    let end = side_of(ended());
    let no_end = side_of(KernelPart::untyped(Counter::new(1)));
    assert!(ended().end());
    assert_eq!(rows(&with(end, no_end)).len(), STATUS_ROWS + 1);
    assert_eq!(rows(&with(end, end)).len(), STATUS_ROWS + 2);
    let asked = |sent: &Sent| rows_and_end(sent).1.asked();
    assert!(asked(&with(end, end)));
    assert!(!asked(&with(end, no_end)));
    assert!(!asked(&with(no_end, end)));
    assert!(!asked(&with(no_end, no_end)));
    let mut not_a_value = end;
    not_a_value[0][15] ^= 0x01;
    assert!(!asked(&with(end, not_a_value)));
    assert!(!asked(&with(not_a_value, not_a_value)));
    let none = Sent::rows_of(Rows {
        status,
        value: None,
        lower: Lower::NOTHING,
    });
    assert!(!asked(&none));
    assert!(!asked(&Sent::NOTHING));
}

/// `ended()`'s twin with the end not set: the same counter, count typed and last bytes,
/// differing only in the end's word, the one before what is shown, the part's last word.
fn ended_but_not_set() -> KernelPart {
    let mut bytes = ended().encode();
    let end = KERNEL_PART_LEN - 16..KERNEL_PART_LEN - 8;
    bytes[end].copy_from_slice(&0_u64.to_le_bytes());
    KernelPart::decode(&bytes).unwrap()
}

/// `records/briefs/124-handback.md`, B16: the end is asked of the two sides themselves, not
/// through the rows, only where each has it set. Two sides that differ only in the end
/// differ on a row too, so through the rows a side's end alone is never reached; asked of
/// the sides, either alone asks nothing. The day a send sends fewer rows than the value
/// has, this is what holds it.
#[test]
fn the_end_asked_of_two_sides_that_differ_only_in_the_end_is_asked_only_where_each_has_it_set() {
    let (end, not) = (ended(), ended_but_not_set());
    assert!(end.end() && !not.end());
    assert_eq!(
        (end.counter(), end.typed(), end.last()),
        (not.counter(), not.typed(), not.last())
    );
    let asked = |a, b| Twice::of_bytes(side_of(a), side_of(b)).end().asked();
    assert!(asked(end, end));
    assert!(!asked(end, not));
    assert!(!asked(not, end));
    assert!(!asked(not, not));
}

/// Over the store: both sides' slots for the round holding a value with the end set ask the
/// end; one side's alone makes the sides differ, and nothing is asked; with no permit, or a
/// first answer naming H0's own kernel, nothing is asked.
#[test]
fn the_send_asks_the_end_where_both_sides_slots_for_the_round_hold_it_and_not_where_one_does() {
    let row = TableRow::all().next().unwrap();
    let bytes = |side| Name::Bytes {
        row,
        instance: Instance::Side(side),
        slot: SlotId::One,
    };
    let mut both = before_send();
    for side in Side::ALL {
        both.put(bytes(side), &ended().encode());
    }
    let (got, end) = rows_and_end(&sent(&both));
    // The kernel's rows and the menu's four and the scan's group of three, before the end.
    assert_eq!(got.len(), STATUS_ROWS + 2 + 4 + 3);
    assert!(end.asked());
    assert_eq!(handed(&sent(&both)).last(), Some(&Handed::Leaving));
    for side in Side::ALL {
        let mut one = before_send();
        one.put(bytes(side), &ended().encode());
        let (got, end) = rows_and_end(&sent(&one));
        assert_eq!(got.len(), STATUS_ROWS, "{side:?}");
        assert!(!end.asked(), "{side:?}");
        assert!(!handed(&sent(&one)).contains(&Handed::Leaving), "{side:?}");
    }
    let mut no_permit = both.clone();
    no_permit.put(Name::Round(OUT), &Round::new(5).encode());
    assert!(!rows_and_end(&sent(&no_permit)).1.asked());
    let mut silent = both;
    silent.put(
        first_of(Seat::Coordinator),
        &found(kernel_differs(Hart::H0, Kind::Code)),
    );
    assert_eq!(sent(&silent), Sent::NOTHING);
    assert!(!rows_and_end(&sent(&silent)).1.asked());
}

/// Either of the value's rows refused asks no end: the sending ends there, and nothing
/// follows it.
#[test]
fn a_refused_row_asks_no_end() {
    struct Refusing(Place);
    impl WayOut for Refusing {
        type Refused = ();
        fn row(&mut self, row: &Row) -> Result<(), ()> {
            if row.place() == self.0 {
                Err(())
            } else {
                Ok(())
            }
        }
        fn leave(&mut self, _: Leaving) -> Result<(), ()> {
            unreachable!("the leaving after a refused row")
        }
    }
    let sent = Sent::rows_of(Rows {
        status: a_status(),
        value: Some(Twice::of_bytes(side_of(ended()), side_of(ended()))),
        lower: Lower::NOTHING,
    });
    for place in VALUE {
        assert_eq!(sent.send(&mut Refusing(place)), Err(()), "{place:?}");
    }
}

/// `records/briefs/115`, decided 3: a send that asks the end hands out one thing more, after
/// its rows and last, the leaving; once. No send that does not ask the end hands it out:
/// one side's end alone, a value that is no value, no value, or nothing at all.
#[test]
fn the_leaving_is_handed_out_once_and_last_by_a_send_that_asks_the_end_and_by_no_other() {
    let status = a_status();
    let with = |a, b| {
        Sent::rows_of(Rows {
            status,
            value: Some(Twice::of_bytes(a, b)),
            lower: Lower::NOTHING,
        })
    };
    let end = side_of(ended());
    let no_end = side_of(KernelPart::untyped(Counter::new(1)));
    let all = handed(&with(end, end));
    assert_eq!(all.len(), STATUS_ROWS + 3);
    assert_eq!(all.last(), Some(&Handed::Leaving));
    assert_eq!(all.iter().filter(|h| **h == Handed::Leaving).count(), 1);
    assert!(matches!(all[STATUS_ROWS], Handed::Row(row) if row.place() == VALUE[0]));
    assert!(matches!(all[STATUS_ROWS + 1], Handed::Row(row) if row.place() == VALUE[1]));
    let mut not_a_value = end;
    not_a_value[0][15] ^= 0x01;
    let none = Sent::rows_of(Rows {
        status,
        value: None,
        lower: Lower::NOTHING,
    });
    for sent in [
        with(end, no_end),
        with(no_end, end),
        with(no_end, no_end),
        with(end, not_a_value),
        none,
        Sent::NOTHING,
    ] {
        assert!(!handed(&sent).contains(&Handed::Leaving), "{sent:?}");
    }
}

/// A leaving the way out refuses ends the sending with the refusal, as a refused row does:
/// the send gives back no end, so nothing asks the shutdown.
#[test]
fn a_refused_leaving_is_the_send_s_refusal_and_asks_no_end() {
    struct Refusing(usize);
    impl WayOut for Refusing {
        type Refused = ();
        fn row(&mut self, _: &Row) -> Result<(), ()> {
            self.0 += 1;
            Ok(())
        }
        fn leave(&mut self, _: Leaving) -> Result<(), ()> {
            Err(())
        }
    }
    let sent = Sent::rows_of(Rows {
        status: a_status(),
        value: Some(Twice::of_bytes(side_of(ended()), side_of(ended()))),
        lower: Lower::NOTHING,
    });
    let mut refusing = Refusing(0);
    assert_eq!(sent.send(&mut refusing), Err(()));
    assert_eq!(refusing.0, STATUS_ROWS + 2);
}

#[test]
fn the_send_writes_nothing() {
    let mut store = before_send();
    let before = *store.memory();
    let ran = crate::run_piece(&mut store, now(2), crate::Piece::Send);
    assert_eq!(ran.end, crate::End::Ends);
    assert_eq!(ran.did, crate::Did::Send(true));
    assert!(crate::run_send(&store, now(2)).unwrap().rows().is_some());
    assert_eq!(store.memory(), &before);
    assert_eq!(store.writes().count(), 0);
}
