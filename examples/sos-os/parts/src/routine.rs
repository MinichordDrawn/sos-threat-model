//! The routine a hart begins at, and where its places lie in every kernel's image.
//! `harts.md`, "The harts", how a hart begins: every kernel has one routine a hart begins
//! at, the same in all four, and each of its three places lies at a distance from the start
//! of the kernel's image that is written once, here. Each kernel's own link holds its places
//! there, boot's link holds a stop at the third, and boot takes where a kernel's
//! code lies from the pages and adds the first.
//!
//! The three places are: its start, [`START`], where a hart begins; the stop that lies just
//! after its write of the table's word, [`STOP`], which a hart whose write did not take
//! runs, and whose place in the machine's memory the routine compares with where the
//! machine says the hart was at the fault that follows a write that took; and the place it
//! goes on at, [`ON`], which that fault comes to, under the kernel's own table.
//!
//! Each of its other three stops on no stack lies at a place of its own too, so that where a
//! hart ended says which stopped it and the reader of a built kernel, the library's `built`,
//! finds each comparison going to its own: the stop of act 3, [`ACT_3_STOP`], just after the
//! stop after the write; and the stops of acts 6 and 7, [`ACT_6_STOP`] and [`ACT_7_STOP`],
//! past the place it goes on at. Each has [`STOP_ROOM`].
//!
//! One more place is no place of the routine's acts: [`NUMBER`], where every kernel's image
//! holds a word, the number of the machine's hart its routine compares, written by the
//! assembler from the same constant as the comparison. It lies between the first half's
//! stops and the place the routine goes on at, where no hart runs, since each stop ends in a
//! jump back. Each kernel's own link holds it there, and boot reads it at each kernel's
//! pages and compares it with the number the data gives for the hart whose pages those are:
//! so a kernel's image says whose it is, and boot holds it to its pages.

use crate::page::{KERNEL_CODE_PAGES, PAGE_LEN};
use crate::paged::WORD_LEN;

/// How many bytes from the start of every kernel's image the routine's start lies: none,
/// its first byte, so nothing lies before it. Each hart's kernel's own link holds its start
/// there, and the link that lays the four holds every image to begin where it is linked.
pub const START: usize = 0;

/// How many bytes from the start of every kernel's image the stop that lies just after the
/// routine's write of the table's word lies. The write is one instruction of four bytes,
/// so it lies four bytes before. Past every act from the start to the write, with room
/// for each kernel's numbers, whose instructions differ in length from kernel to kernel.
pub const STOP: usize = 0x80;

/// How many bytes from the start of every kernel's image the place the routine goes on at
/// lies: where the fault after the write comes, and the trap address the routine writes
/// first. Past the stop after the write and the routine's other stop before it.
pub const ON: usize = 0xC0;

/// How many bytes each of the routine's stops on no stack has room for: five instructions
/// of four bytes, which is the stop on a machine with the hypervisor's registers. On one
/// without, the stop is four, and the fifth's room is zeros.
pub const STOP_ROOM: usize = 5 * 4;

/// How many bytes from the start of every kernel's image the stop of act 3 lies, where the
/// comparison of the number handed goes when the two differ: just after the stop after the
/// write, so that a hart that stopped at either is told apart by where it ended.
pub const ACT_3_STOP: usize = STOP + STOP_ROOM;

/// How many bytes from the start of every kernel's image the stop of act 6 lies, where each
/// of act 6's four comparisons goes when the two differ: past the place the routine goes on
/// at, with room for acts 6 to 9 before it.
pub const ACT_6_STOP: usize = 0x180;

/// How many bytes from the start of every kernel's image the stop of act 7 lies, where the
/// comparison of the table's word read back goes when the two differ: just past the room of
/// the stop of act 6, on a multiple of 32.
pub const ACT_7_STOP: usize = 0x1A0;

/// What a place of the routine is a multiple of: an instruction's four bytes, so that an
/// instruction of either length can begin there and the place can be a trap address.
pub const ON_A_MULTIPLE_OF: usize = 4;

/// How many bytes from the start of every kernel's image the word that says the kernel's
/// number lies: the number of the machine's hart the routine compares at acts 3 and 6, as
/// the assembler writes it from the same constant. Past the first half's two stops, which
/// end before it, and before the place the routine goes on at, on a multiple of a word, so
/// that boot reads it as one word. No hart runs it: the stop before it ends in a jump back.
pub const NUMBER: usize = 0xB0;

/// How many bytes the word that says a kernel's number is: one word of the machine's, which
/// holds a whole register's value.
pub const NUMBER_LEN: usize = WORD_LEN;

/// How many bytes from the start of every kernel's image the complement of the word that
/// says the kernel's number lies: just after the word, as long as it, every bit of it the
/// other way. Boot reads both and holds each to the other, so no run of one byte, zeros
/// among them, is a right pair for any hart: a number and its complement differ in every
/// byte. No hart runs it either.
pub const COMPLEMENT: usize = NUMBER + NUMBER_LEN;

// The three places lie inside a kernel's code pages, in order, each on a multiple of four;
// and the word that says the kernel's number, with its complement after it, lies past the
// stop after the write and wholly before the place the routine goes on at, on a multiple of
// a word. Places that break this do not build.
const _: () = assert!(
    START < STOP && STOP < ON && ON < KERNEL_CODE_PAGES * PAGE_LEN,
    "the routine's places do not lie in order inside a kernel's code"
);
const _: () = assert!(
    STOP < NUMBER
        && COMPLEMENT + NUMBER_LEN <= ON
        && NUMBER.is_multiple_of(NUMBER_LEN)
        && COMPLEMENT.is_multiple_of(NUMBER_LEN),
    "the word that says a kernel's number, and its complement, do not lie between the stop \
     after the write and the place the routine goes on at, on a multiple of a word"
);
const _: () = assert!(
    START.is_multiple_of(ON_A_MULTIPLE_OF)
        && STOP.is_multiple_of(ON_A_MULTIPLE_OF)
        && ON.is_multiple_of(ON_A_MULTIPLE_OF),
    "a place of the routine is not on a multiple of four"
);
// The routine's four stops each have room of their own, in order: the two of the first half
// before the word that says the kernel's number, the two of the second past the place the
// routine goes on at; each on a multiple of four, as an instruction's place must be.
const _: () = assert!(
    STOP + STOP_ROOM <= ACT_3_STOP
        && ACT_3_STOP + STOP_ROOM <= NUMBER
        && ON < ACT_6_STOP
        && ACT_6_STOP + STOP_ROOM <= ACT_7_STOP
        && ACT_3_STOP.is_multiple_of(ON_A_MULTIPLE_OF)
        && ACT_6_STOP.is_multiple_of(ON_A_MULTIPLE_OF)
        && ACT_7_STOP.is_multiple_of(ON_A_MULTIPLE_OF),
    "the routine's stops do not each lie at a place of their own, in order"
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_routine_s_start_is_the_first_byte_of_every_kernel_s_image() {
        assert_eq!(START, 0);
    }

    /// The places, written out: the write of the table's word at 0x7c, so the stop just
    /// after it at 0x80, and the place it goes on at 0xc0, past both of the first half's
    /// stops of five instructions each.
    #[test]
    fn the_stop_after_the_write_lies_at_0x80_and_the_place_it_goes_on_at_at_0xc0() {
        assert_eq!((STOP, ON), (0x80, 0xC0));
        assert_eq!(ON_A_MULTIPLE_OF, 4);
    }

    #[test]
    fn the_first_half_has_room_for_its_two_stops_before_the_place_it_goes_on_at() {
        // A stop on no stack is at most five instructions of four bytes, and the first half
        // holds two: the stop after the write, and the stop of the comparison of numbers.
        const { assert!(STOP + 2 * 5 * 4 <= ON) };
    }

    /// The word that says a kernel's number, written out: eight bytes at 0xb0, past the two
    /// stops of the first half, which end by 0xa8, and ending at 0xb8, before the place the
    /// routine goes on at, 0xc0. No hart runs there: each stop before it ends in a jump back.
    #[test]
    fn the_word_that_says_the_kernel_s_number_lies_at_0xb0_between_the_stops_and_the_place_it_goes_on_at(
    ) {
        assert_eq!((NUMBER, NUMBER_LEN), (0xB0, 8));
        const { assert!(STOP + 2 * 5 * 4 <= NUMBER && NUMBER + 8 <= ON) };
        assert_eq!(NUMBER % 8, 0);
    }

    /// The routine's four stops, written out: the stop after the write at 0x80 and the stop
    /// of act 3 just after it at 0x94, both before the word at 0xb0; the stops of acts 6 and
    /// 7 at 0x180 and 0x1a0, past the place it goes on at and its 41 instructions there,
    /// which end at 0x164. Each has room for a stop of five instructions of four bytes, and
    /// no two meet.
    #[test]
    fn each_of_the_routine_s_four_stops_lies_at_a_place_of_its_own() {
        assert_eq!(
            (STOP, ACT_3_STOP, ACT_6_STOP, ACT_7_STOP),
            (0x80, 0x94, 0x180, 0x1A0)
        );
        assert_eq!(STOP_ROOM, 5 * 4);
        assert_eq!(STOP + STOP_ROOM, ACT_3_STOP);
        const {
            assert!(ACT_3_STOP + STOP_ROOM <= NUMBER);
            assert!(ON + 41 * 4 <= ACT_6_STOP);
            assert!(ACT_6_STOP + STOP_ROOM <= ACT_7_STOP);
        };
        for stop in [STOP, ACT_3_STOP, ACT_6_STOP, ACT_7_STOP] {
            assert_eq!(stop % 4, 0, "{stop:#x}");
        }
    }

    /// The word's complement, written out: eight bytes at 0xb8, just after the word, ending
    /// at 0xc0, the place the routine goes on at.
    #[test]
    fn the_complement_of_the_kernel_s_number_lies_just_after_it_and_ends_at_the_place_it_goes_on_at(
    ) {
        assert_eq!(COMPLEMENT, 0xB8);
        assert_eq!(COMPLEMENT, NUMBER + NUMBER_LEN);
        assert_eq!(COMPLEMENT + NUMBER_LEN, ON);
        assert_eq!(COMPLEMENT % 8, 0);
    }
}
