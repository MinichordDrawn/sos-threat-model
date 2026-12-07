//! What boot prints. `design.md`, "The types": the counts are in one place, and so is the
//! map. `harts.md`, "Boot": boot's lines say what boot did: the first names boot, and one
//! says how many page tables it built.
//!
//! Every number is read from the constant of the crate that owns it, so the lines show
//! that the OS's own `types` and `parts` are the ones built in. None is typed in here. The
//! lines a stop leaves are `stop`'s.

use crate::harts::Number;
use crate::table::TABLES;
use core::fmt::{self, Write};
use sos_parts::map::{MAP_LEN, NAMES};
use sos_parts::page::{PAGES, PAGE_LEN};
use sos_types::{HARTS, INSTANCES, MEMBERS, OBSERVERS, SIDES, SLOTS};

/// Writes what boot says on the machine's hart `hart`: a line that names boot and the
/// hart, the counts of `types`, and the map of `parts`. The first byte `out` refuses ends
/// the report there, with the error.
pub fn write(out: &mut impl Write, hart: Number) -> fmt::Result {
    let Number(hart) = hart;
    writeln!(out, "SOS OS boot, on hart {hart}")?;
    types(out, Counts::OF_TYPES)?;
    writeln!(out, "parts: a map of {MAP_LEN} bytes, {NAMES} names")
}

/// Writes boot's line of the pages: how many pages there are, of how many bytes, and how
/// many page tables boot built, `table::TABLES`.
pub fn pages(out: &mut impl Write) -> fmt::Result {
    writeln!(
        out,
        "pages: {PAGES} of {PAGE_LEN} bytes, {TABLES} page tables built"
    )
}

/// Writes boot's line of the clock: how many counts a period lasts, by the clock boot was
/// built with, which boot's link holds to the clock its build held every image to
/// (`records/briefs/103`, decided 6).
pub fn clock(out: &mut impl Write) -> fmt::Result {
    writeln!(
        out,
        "clock: a period of {} counts",
        sos_clock::THIS_BUILD.period_len()
    )
}

/// The counts the second line gives, each by its name. Several are equal in `types`, so
/// the line is written from these and not from the constants, and a test can give each a
/// different number and find it beside its own name.
struct Counts {
    harts: usize,
    sides: usize,
    members: usize,
    observers: usize,
    instances: usize,
    slots: usize,
}

impl Counts {
    /// The counts as `types` gives them.
    const OF_TYPES: Counts = Counts {
        harts: HARTS,
        sides: SIDES,
        members: MEMBERS,
        observers: OBSERVERS,
        instances: INSTANCES,
        slots: SLOTS,
    };
}

/// Writes the line of the counts of `types`.
fn types(out: &mut impl Write, counts: Counts) -> fmt::Result {
    let Counts {
        harts,
        sides,
        members,
        observers,
        instances,
        slots,
    } = counts;
    writeln!(
        out,
        "types: {harts} harts, {sides} sides, {members} members, {observers} observers, \
         {instances} instances, {slots} slots"
    )
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::text::{Refusing, RefusingAt, Text};

    fn report(hart: u64) -> Text {
        let mut text = Text::new();
        write(&mut text, Number(hart)).unwrap();
        text
    }

    #[test]
    fn the_report_is_three_lines() {
        assert_eq!(report(0).as_str().lines().count(), 3);
        assert!(report(0).as_str().ends_with('\n'));
    }

    #[test]
    fn the_first_line_names_boot_and_its_hart() {
        assert_eq!(report(7).line(0).unwrap(), "SOS OS boot, on hart 7");
    }

    #[test]
    fn the_second_line_gives_the_counts_of_types() {
        assert_eq!(
            report(0).line(1).unwrap(),
            "types: 4 harts, 2 sides, 3 members, 4 observers, 5 instances, 2 slots"
        );
    }

    #[test]
    fn each_count_is_printed_beside_its_own_name() {
        let mut text = Text::new();
        let counts = Counts {
            harts: 11,
            sides: 12,
            members: 13,
            observers: 14,
            instances: 15,
            slots: 16,
        };
        types(&mut text, counts).unwrap();
        assert_eq!(
            text.as_str(),
            "types: 11 harts, 12 sides, 13 members, 14 observers, 15 instances, 16 slots\n"
        );
    }

    #[test]
    fn the_third_line_gives_the_map_of_parts() {
        let mut expected = Text::new();
        write!(expected, "parts: a map of {MAP_LEN} bytes, {NAMES} names").unwrap();
        assert_eq!(report(0).line(2).unwrap(), expected.as_str());
    }

    #[test]
    fn the_line_of_the_pages_says_how_many_and_how_many_page_tables_boot_built() {
        let mut text = Text::new();
        pages(&mut text).unwrap();
        // Fifteen: the four harts' kernels', the six user domains' and the program's five
        // pieces'.
        assert_eq!(
            text.as_str(),
            "pages: 4389 of 4096 bytes, 15 page tables built\n"
        );
        let mut want = Text::new();
        writeln!(
            want,
            "pages: {PAGES} of {PAGE_LEN} bytes, {} page tables built",
            crate::table::TABLES
        )
        .unwrap();
        assert_eq!(text.as_str(), want.as_str());
        assert_eq!(pages(&mut Refusing), Err(fmt::Error));
    }

    /// Boot's line of the clock says how many counts a period of the clock it runs by lasts,
    /// which its build held every image to (`records/briefs/103`, decided 6).
    #[test]
    fn the_line_of_the_clock_says_the_period_s_length_in_counts() {
        let mut text = Text::new();
        clock(&mut text).unwrap();
        let mut want = Text::new();
        writeln!(
            want,
            "clock: a period of {} counts",
            sos_clock::THIS_BUILD.period_len()
        )
        .unwrap();
        assert_eq!(text.as_str(), want.as_str());
        assert!(text.as_str().starts_with("clock: a period of "));
        assert_eq!(clock(&mut Refusing), Err(fmt::Error));
    }

    #[test]
    fn a_refused_byte_ends_the_report_with_an_error() {
        assert_eq!(write(&mut Refusing, Number(0)), Err(fmt::Error));
    }

    #[test]
    fn any_one_refused_byte_of_the_report_is_an_error() {
        let length = report(0).as_str().len();
        for n in 0..length {
            assert_eq!(
                write(&mut RefusingAt::new(n), Number(0)),
                Err(fmt::Error),
                "byte {n}"
            );
        }
        assert_eq!(write(&mut RefusingAt::new(length), Number(0)), Ok(()));
    }
}
