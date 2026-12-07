//! The tests of a program's things in `parts`: the map of its stored things, their one
//! writers held to `programs.md`'s table written out apart, its pieces and their fixed
//! things, the counter and the two systems.

extern crate std;

use super::*;
use crate::input::{Count, Input, TYPED};
use crate::kernel_part::KernelPart;
use crate::screen::lower::CHANGED_LEN;
use sos_types::program::{self as ours, FixedId};
use sos_types::{
    Hart, Phase, Seat, Side, Third, ANSWER_LEN, HARTS, LABEL_LEN, MEMBERS, OBSERVERS, ROUND_LEN,
    TICK_LEN, VOTE_LEN,
};
use std::vec::Vec;

/// How many names of each kind there are, worked out from the counts: the value's labels,
/// bytes and rows that changed, the round numbers, the ring's first and second answers, the
/// OS members' answers, the votes, the references, the fixed things, and the stage's period,
/// head and body.
const KINDS: [usize; 13] = [
    2,
    2,
    2,
    HARTS,
    OBSERVERS * HARTS,
    OBSERVERS * HARTS,
    MEMBERS * HARTS,
    HARTS * HARTS,
    MEMBERS * ours::FIXED,
    ours::FIXED,
    1,
    1,
    1,
];

fn kind(name: Name) -> usize {
    match name {
        Name::Label(_) => 0,
        Name::Bytes(_) => 1,
        Name::Changed(_) => 2,
        Name::Round(_) => 3,
        Name::First { .. } => 4,
        Name::Second { .. } => 5,
        Name::About { .. } => 6,
        Name::Vote { .. } => 7,
        Name::Reference { .. } => 8,
        Name::Fixed(_) => 9,
        Name::StagePeriod => 10,
        Name::Head => 11,
        Name::Body => 12,
    }
}

#[test]
fn every_name_of_a_program_is_gone_through_once_and_as_many_as_the_counts_give() {
    let mut counts = [0; 13];
    let all: Vec<Name> = Name::all().collect();
    for name in &all {
        counts[kind(*name)] += 1;
        assert_eq!(
            all.iter().filter(|other| *other == name).count(),
            1,
            "{name:?}"
        );
    }
    assert_eq!(counts, KINDS);
    assert_eq!(all.len(), NAMES);
}

#[test]
fn a_program_s_places_run_end_to_end_from_zero_with_the_lengths_of_their_types() {
    let mut at = 0;
    for name in Name::all() {
        let place = name.place();
        assert_eq!(place.offset(), at, "{name:?}");
        let want = match name {
            Name::Label(_) => LABEL_LEN,
            Name::Bytes(_) | Name::Body => VALUE_LEN,
            Name::Changed(_) => CHANGED_LEN,
            Name::Round(_) => ROUND_LEN,
            Name::First { .. } | Name::Second { .. } | Name::About { .. } => ANSWER_LEN,
            Name::Vote { .. } => VOTE_LEN,
            Name::Reference { .. } | Name::Fixed(_) => crate::map::FIXED_LEN,
            Name::StagePeriod => TICK_LEN,
            Name::Head => HEAD_LEN,
        };
        assert_eq!(place.length(), want, "{name:?}");
        at = place.end();
    }
    assert_eq!(at, PROGRAM_MAP_LEN);
}

/// `records/briefs/141`, decided 2: a slot is the value's bytes, then the rows that
/// changed, then the label.
#[test]
fn a_slot_is_its_bytes_then_the_rows_that_changed_then_its_label() {
    let slots: Vec<Name> = Name::all().take(6).collect();
    for (at, slot) in sos_types::SlotId::ALL.into_iter().enumerate() {
        assert_eq!(
            slots[3 * at..3 * at + 3],
            [Name::Bytes(slot), Name::Changed(slot), Name::Label(slot)]
        );
    }
}

/// Decided 2: a program's value is its state and then its rows, eighteen of eighty bytes;
/// the state's room is the largest a program of the tables says.
#[test]
fn a_program_s_value_is_its_state_then_eighteen_rows_of_eighty() {
    assert_eq!(ROWS_LEN, 18 * 80);
    assert_eq!(VALUE_LEN, STATE_LEN + ROWS_LEN);
    assert_eq!(STATE_LEN, 16, "the counter's, the larger of the two");
    assert_eq!(COUNTER.state, 16);
    assert_eq!(BONK.state, bonk::STATE_LEN);
}

#[test]
fn a_program_s_map_is_as_long_as_its_things_added_by_hand() {
    let value = 16 + 18 * 80;
    let slots = 2 * (value + 8 + 17);
    let rounds = 4 * 8;
    let ring = 2 * 4 * 4 * 18;
    let about = 3 * 4 * 18;
    let votes = 4 * 4 * 18;
    let references = 3 * 10 * 8;
    let fixed = 10 * 8;
    let stage = 8 + 24 + value;
    assert_eq!(
        PROGRAM_MAP_LEN,
        slots + rounds + ring + about + votes + references + fixed + stage
    );
}

/// The one writer of each of a program's names in `phase`, from `programs.md`, "Everything
/// stored for a program", written out apart from the code: the value by the kernel of the
/// step's hart, H2, in the work; a round number and a vote by its hart; an answer of the
/// program's ring by its observer, and an OS member's by that member; a reference by its
/// member; a piece's code or page table by nobody, and in repair by the hart that enters it;
/// the stage by H2's kernel in the work, and its body by the step as well.
fn page_writers(name: Name, phase: Phase) -> Vec<Writer> {
    let work = phase == Phase::Work;
    match name {
        Name::Label(_) | Name::Bytes(_) | Name::Changed(_) | Name::StagePeriod | Name::Head
            if work =>
        {
            std::vec![Writer::Kernel(Hart::H2)]
        }
        Name::Body if work => std::vec![Writer::Kernel(Hart::H2), Writer::Step],
        Name::Label(_)
        | Name::Bytes(_)
        | Name::Changed(_)
        | Name::StagePeriod
        | Name::Head
        | Name::Body => std::vec![],
        Name::Round(hart) | Name::Vote { by: hart, .. } => std::vec![Writer::Kernel(hart)],
        Name::First { by, .. } | Name::Second { by, .. } => std::vec![Writer::Observer(by)],
        Name::About { by, .. } | Name::Reference { member: by, .. } => {
            std::vec![Writer::Member(by)]
        }
        Name::Fixed(fixed) if phase == Phase::Repair => {
            let hart = match fixed.piece() {
                Piece::Step => Hart::H2,
                Piece::Observer(Seat::Coordinator) => Hart::H0,
                Piece::Observer(Seat::Member(Third::Zero)) => Hart::H1,
                Piece::Observer(Seat::Member(Third::One)) => Hart::H2,
                Piece::Observer(Seat::Member(Third::Two)) => Hart::H3,
            };
            std::vec![Writer::Kernel(hart)]
        }
        Name::Fixed(_) => std::vec![],
    }
}

/// Every writer there is for a program's names.
fn writers() -> Vec<Writer> {
    let mut all: Vec<Writer> = Hart::ALL.map(Writer::Kernel).to_vec();
    all.extend(Third::ALL.map(Writer::Member));
    all.extend(Seat::ALL.map(Writer::Observer));
    all.extend([Writer::Step, Writer::Nobody]);
    all
}

#[test]
fn every_name_of_a_program_is_written_by_the_writers_the_page_gives_and_no_other() {
    for phase in Phase::ALL {
        for name in Name::all() {
            let want = page_writers(name, phase);
            for by in writers() {
                assert_eq!(
                    name.written_by(phase, by),
                    want.contains(&by),
                    "{phase:?} {name:?} {by:?}"
                );
            }
        }
    }
}

#[test]
fn the_step_is_done_on_h2_never_h0_and_of_the_side_h0_is_not_of() {
    assert_eq!(STEP_HART, Hart::H2);
    assert_ne!(STEP_HART, Hart::H0);
    assert_ne!(STEP_HART.side(), Hart::H0.side());
    assert_eq!(STEP_HART.side(), Side::B);
}

#[test]
fn a_program_has_ten_fixed_things_in_id_order_each_entered_by_its_piece_s_hart() {
    let all: Vec<Fixed> = Fixed::all().collect();
    assert_eq!(all.len(), ours::FIXED);
    for (index, fixed) in all.iter().enumerate() {
        assert_eq!(fixed.id(), FixedId::new(index).unwrap());
        assert_eq!(Fixed::of(fixed.id()), *fixed);
    }
    for piece in Piece::ALL {
        let of: Vec<Fixed> = all.iter().copied().filter(|f| f.piece() == piece).collect();
        assert_eq!(of.len(), 2, "{piece:?}");
        assert_eq!(of[0].kind(), crate::fixed::Kind::Code);
        assert_eq!(of[1].kind(), crate::fixed::Kind::PageTable);
    }
    assert_eq!(Piece::Step.hart(), STEP_HART);
    for seat in Seat::ALL {
        assert_eq!(Piece::Observer(seat).hart(), seat.hart());
    }
}

#[test]
fn the_counter_adds_one_step_and_the_keys_handed_and_any_bytes_are_a_value() {
    let value = Counter::new(41, 7);
    let typed = Input::of(&[1, 2, 3]).unwrap();
    assert_eq!(value.next(&typed), Counter::new(42, 10));
    assert_eq!(value.next(&Input::NONE), Counter::new(42, 7));
    let at_end = Counter::new(u64::MAX, u64::MAX);
    assert_eq!(
        at_end.next(&typed),
        Counter::new(0, 2),
        "a bare program's own glitch"
    );
    for bytes in [
        [0; counter::STATE_LEN],
        [0xFF; counter::STATE_LEN],
        [0xA5; counter::STATE_LEN],
    ] {
        assert_eq!(Counter::read(&bytes).encode(), bytes);
    }
    assert_eq!(Counter::new(5, 9).encode()[..8], 5_u64.to_le_bytes());
    assert_eq!(Counter::new(5, 9).encode()[8..], 9_u64.to_le_bytes());
}

#[test]
fn the_head_is_the_taking_and_is_read_by_the_one_function_a_copy_is_read_by() {
    let input = Input::new(Count::new(3).unwrap(), &[9; TYPED]);
    let head = head_of(&input);
    assert_eq!(head.len(), HEAD_LEN);
    assert_eq!(keys_of(&head), input);
    let mut above = head;
    above[0] = 17;
    assert_eq!(
        keys_of(&above),
        Input::NONE,
        "a count above sixteen is no keys"
    );
    let mut past = head;
    past[8 + 5] = 1;
    assert_eq!(
        keys_of(&past),
        Input::NONE,
        "a byte past the count is no keys"
    );
    assert_eq!(keys_of(&[0xA5; HEAD_LEN]), Input::NONE);
}

/// A lower row of a value's bytes, as text.
fn row_text(value: &[u8; VALUE_LEN], row: usize) -> std::string::String {
    let row = crate::screen::lower::LowerRow::new(row).unwrap();
    value::cells_of(value, row)
        .iter()
        .map(|cell| char::from(cell.get()))
        .collect()
}

/// A state's bytes in the room for a state: the program's own, then zeros.
fn in_room(state: &[u8]) -> [u8; STATE_LEN] {
    let mut room = [0; STATE_LEN];
    room[..state.len()].copy_from_slice(state);
    room
}

/// Decided 8: the counter draws its two numbers in the first lower row and spaces in the
/// rest; its step writes its next state and those rows.
#[test]
fn the_counter_s_step_gives_the_next_state_and_its_two_numbers_in_the_first_row() {
    let before = in_room(&Counter::new(3, 4).encode());
    let next = (COUNTER.step)(&before, &Input::of(&[7, 8]).unwrap()).encode();
    assert_eq!(
        value::state_of(&next),
        in_room(&Counter::new(4, 6).encode())
    );
    let first = std::format!(
        "{:<80}",
        "counter: steps 00000000000000000004, keys 00000000000000000006"
    );
    assert_eq!(row_text(&next, 0), first);
    for row in 1..18 {
        assert_eq!(row_text(&next, row), " ".repeat(80), "{row}");
    }
}

/// Decided 8: Bonk's step is `bonk`'s: the state read, the keys of the head taken, the state
/// and its rows written.
#[test]
fn bonk_s_step_reads_its_state_takes_the_keys_and_writes_its_next_state_and_rows() {
    let start = bonk::Bonk::START;
    let keys = Input::of(b"ws l").unwrap();
    let next = (BONK.step)(&in_room(&start.encode()), &keys).encode();
    let played = start.next(&keys);
    assert_eq!(value::state_of(&next), in_room(&played.encode()));
    for (at, row) in played.rows().iter().enumerate() {
        let want: std::string::String = row.iter().map(|cell| char::from(cell.get())).collect();
        assert_eq!(row_text(&next, at), want, "{at}");
    }
}

/// Decided 8: a value at boot is the program's start and the start's rows.
#[test]
fn a_program_s_value_at_boot_is_its_start_and_the_start_s_rows() {
    let bonk = (BONK.start)().encode();
    assert_eq!(value::state_of(&bonk), in_room(&bonk::Bonk::START.encode()));
    assert!(row_text(&bonk, 0).contains("first to 9 wins"));
    let counter = (COUNTER.start)().encode();
    assert_eq!(value::state_of(&counter), [0; STATE_LEN]);
    assert!(row_text(&counter, 0).starts_with("counter: steps 00000000000000000000"));
}

/// Decided 3: the rows that changed between two values are those whose eighty bytes differ.
#[test]
fn the_rows_that_changed_are_the_rows_whose_bytes_differ_and_not_the_state() {
    use crate::screen::lower::Changed;
    let before = (BONK.start)().encode();
    assert_eq!(value::changed(&before, &before), Changed::NONE);
    let mut after = before;
    after[0] ^= 1;
    assert_eq!(value::changed(&before, &after), Changed::NONE, "the state");
    after[STATE_LEN + 80 * 5 + 7] = b'x';
    after[VALUE_LEN - 1] = b'y';
    let rows: Vec<usize> = value::changed(&before, &after)
        .rows()
        .map(|row| row.index())
        .collect();
    assert_eq!(rows, [5, 17]);
}

/// `records/briefs/143-handback.md`, break 4: the rows are compared as the bytes stored, not
/// as the cells they are drawn as. Two values whose row differs only in a byte that does not
/// print, drawn a dot either way, or a dot against a byte drawn a dot, have that row changed.
#[test]
fn a_row_that_differs_only_in_a_byte_drawn_alike_has_changed() {
    let before = (COUNTER.start)().encode();
    let at = STATE_LEN + 80 * 4 + 11;
    for (one, other) in [(0x07, 0x08), (0x00, 0x7F), (b'.', 0x1B), (0xFF, b'.')] {
        let mut a = before;
        let mut b = before;
        a[at] = one;
        b[at] = other;
        assert_eq!(row_text(&a, 4), row_text(&b, 4), "drawn alike");
        let rows: Vec<usize> = value::changed(&a, &b)
            .rows()
            .map(|row| row.index())
            .collect();
        assert_eq!(rows, [4], "{one:#x} {other:#x}");
    }
}

/// A cell of a value's rows that does not print is shown as a dot.
#[test]
fn a_byte_of_the_rows_that_does_not_print_is_drawn_a_dot() {
    let mut value = (COUNTER.start)().encode();
    value[STATE_LEN + 80 + 3] = 0x07;
    assert_eq!(&row_text(&value, 1)[..5], "   . ");
}

/// The kernel's value after `keys` typed in one period from boot.
fn after(keys: &[u8]) -> [u8; crate::kernel_part::KERNEL_PART_LEN] {
    use sos_types::Part;
    KernelPart::START
        .next(&Input::of(keys).unwrap())
        .unwrap()
        .encode()
}

/// `records/briefs/138`, decided 4: what is shown is read from the kernel's value, its
/// field, and from nowhere else. At boot the menu is shown, so the counter is not.
#[test]
fn the_counter_is_shown_exactly_where_the_kernel_s_value_says_it_is() {
    use sos_types::{Label, Part, Round, Tick};
    let round = Round::new(4);
    let label = Label::For {
        round,
        made: Tick::new(9),
    }
    .encode();
    assert!(!is_shown(round, &label, &KernelPart::START.encode()));
    assert!(is_shown(round, &label, &after(b" ")));
    assert!(is_shown(round, &label, &after(b"\n")));
    assert!(!is_shown(round, &label, &after(b"s ")), "exit chosen");
    assert!(!is_shown(round, &label, &after(b"s")), "the mark on exit");
    assert!(
        !is_shown(round, &label, &after(b"\x04")),
        "exit by the end key"
    );
    assert_eq!(MACHINE_PROGRAM_AT, crate::menu::ProgramAt::FIRST);
}

#[test]
fn a_reading_says_shown_only_of_a_slot_labelled_for_the_round_that_is_a_value() {
    use sos_types::{Label, Round, Tick};
    let round = Round::new(4);
    let label = Label::For {
        round,
        made: Tick::new(9),
    }
    .encode();
    let value = after(b" ");
    assert!(is_shown(round, &label, &value));
    assert!(!is_shown(Round::new(5), &label, &value));
    assert!(!is_shown(round, &Label::Empty.encode(), &value));
    let mut changed = value;
    changed[64] = 3;
    assert!(!is_shown(round, &label, &changed));
    assert!(!is_shown(
        round,
        &label,
        &[0xA5; crate::kernel_part::KERNEL_PART_LEN]
    ));
}

#[test]
fn the_system_without_a_program_has_none_and_the_one_with_has_the_counter() {
    assert!(ALONE.program().is_none());
    let row = WITH_A_COUNTER.program().unwrap();
    assert_eq!(row.shape, sos_types::Shape::Bare);
    assert_eq!(row.name, b"counter");
    assert_eq!(
        value::state_of(&(row.start)().encode()),
        in_room(&Counter::new(0, 0).encode())
    );
}

/// Decided 8: the machine's system has Bonk, in the counter's place, and the menu names it.
#[test]
fn the_machine_s_system_has_bonk_and_the_menu_names_each_system_s_program() {
    let row = MACHINE.program().unwrap();
    assert_eq!(row.name, b"bonk");
    assert_eq!(MACHINE_PROGRAM.name, b"bonk");
    assert_eq!(WITH_BONK.program().unwrap().name, b"bonk");
    assert_eq!(MACHINE.names(), [b"bonk".as_slice()]);
    assert_eq!(WITH_A_COUNTER.names(), [b"counter".as_slice()]);
    assert_eq!(ALONE.names(), MACHINE.names(), "the machine's table's");
}
