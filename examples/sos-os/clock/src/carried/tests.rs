//! The tests of the carried lengths: one name for each field, each named for it, read back
//! from symbols by name, and none read where one is missing.

use super::*;
use crate::presets::CAUTIOUS;

#[test]
fn each_length_is_carried_by_a_symbol_named_for_its_field_in_the_fields_order() {
    assert_eq!(
        NAMES,
        [
            "sos_clock_input",
            "sos_clock_first_look",
            "sos_clock_program_first_look",
            "sos_clock_work",
            "sos_clock_program_work",
            "sos_clock_out",
            "sos_clock_second_look",
            "sos_clock_program_second_look",
            "sos_clock_vote",
            "sos_clock_record",
            "sos_clock_repair",
        ]
    );
    let lengths = CAUTIOUS.lengths.optimised;
    let named = lengths.by_name();
    assert_eq!(named.map(|(name, _)| name), NAMES);
    assert_eq!(
        named.map(|(_, length)| length),
        [
            lengths.input,
            lengths.first_look,
            lengths.program_first_look,
            lengths.work,
            lengths.program_work,
            lengths.out,
            lengths.second_look,
            lengths.program_second_look,
            lengths.vote,
            lengths.record,
            lengths.repair,
        ]
    );
}

/// What a file's symbols read as is the lengths whose names they carry, each by its own
/// name; one missing reads as none.
#[test]
fn a_file_s_symbols_read_as_the_lengths_they_carry_and_one_missing_as_none() {
    for lengths in [CAUTIOUS.lengths.optimised, CAUTIOUS.lengths.unoptimised] {
        let named = lengths.by_name();
        let value = |name: &str| named.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
        assert_eq!(Lengths::carried(value), Some(lengths));
        for missing in NAMES {
            let less = |name: &str| (name != missing).then(|| value(name)).flatten();
            assert_eq!(Lengths::carried(less), None, "{missing}");
        }
    }
}
