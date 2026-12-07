//! The tests of the script's lines for the carried lengths: every name asked for once and
//! refused where it is not made, and boot's own held to the lengths it is handed.

use super::*;
use crate::text::Text;
use sos_clock::PRESETS;

#[test]
fn the_link_asks_for_every_carried_length_and_refuses_a_program_that_makes_none() {
    let mut script = Text::new();
    named(&mut script).unwrap();
    let script = script.as_str();
    let mut lines = script.lines().skip(1);
    assert_eq!(
        lines.next(),
        Some(
            "EXTERN(sos_clock_input sos_clock_first_look sos_clock_program_first_look \
             sos_clock_work sos_clock_program_work sos_clock_out sos_clock_second_look \
             sos_clock_program_second_look sos_clock_vote sos_clock_record sos_clock_repair)"
        )
    );
    for name in CARRIED {
        let mut want = Text::new();
        writeln!(
            want,
            "ASSERT(DEFINED({name}), \"the program carries no {name}: it holds no clock\")"
        )
        .unwrap();
        assert_eq!(script.matches(want.as_str()).count(), 1, "{name}");
    }
    assert_eq!(script.matches("ASSERT(").count(), CARRIED.len());
}

/// Lengths made here, each kind's its own, so a line that names one kind's length under
/// another's name is seen; and none a preset's, so no length of a build is said here a
/// second time.
const MADE: Lengths = Lengths {
    input: 0x1_1000,
    first_look: 0x2_2000,
    program_first_look: 0x9_9000,
    work: 0x3_3000,
    program_work: 0xA_A000,
    out: 0x4_4000,
    second_look: 0x5_5000,
    program_second_look: 0xB_B000,
    vote: 0x6_6000,
    record: 0x7_7000,
    repair: 0x8_8000,
};

#[test]
fn boot_s_own_clock_is_held_to_each_length_its_build_held_every_image_to() {
    let mut script = Text::new();
    held_to(&mut script, &MADE).unwrap();
    let script = script.as_str();
    assert_eq!(script.lines().count(), CARRIED.len());
    assert!(script.lines().next().unwrap().starts_with(
        "ASSERT(sos_clock_input == 0x11000, \"boot's clock is not the clock its build \
         held every image to: sos_clock_input\")"
    ));
    assert!(script.contains("ASSERT(sos_clock_first_look == 0x22000, "));
    assert!(script.contains("ASSERT(sos_clock_out == 0x44000, "));
    assert!(script.contains("ASSERT(sos_clock_vote == 0x66000, "));
    assert!(script.contains("ASSERT(sos_clock_repair == 0x88000, "));
    assert!(script.contains("ASSERT(sos_clock_program_first_look == 0x99000, "));
    assert!(script.contains("ASSERT(sos_clock_program_work == 0xaa000, "));
    assert!(script.contains("ASSERT(sos_clock_program_second_look == 0xbb000, "));
    assert!(!PRESETS
        .iter()
        .any(|preset| [preset.lengths.optimised, preset.lengths.unoptimised].contains(&MADE)));
}
