//! The typed indexes a finding carries: a part, a step, a piece of code or a page table.
//! `design.md`, "The types"; `protocol.md`, "Everything that is stored".
//!
//! Each is an index below a fixed limit. An id past its limit cannot be made.

use crate::{CODE_AND_PAGE_TABLE, HARTS, OBSERVERS, SIDES};

/// How many part ids there are. The part table holds at most this many parts. The design
/// gives no number. This one is the crate's choice and can change here alone.
pub const PART_IDS: usize = 256;

/// How many step ids there are. Every part has one step, and a step makes one part.
pub const STEP_IDS: usize = PART_IDS;

/// How many fixed ids there are: a piece of code and a page table for each observer, for
/// each step on each side, and for each hart's kernel.
pub const FIXED_IDS: usize = CODE_AND_PAGE_TABLE * (OBSERVERS + SIDES * STEP_IDS + HARTS);

/// The length of an id's byte form, inside a finding or a part.
pub const ID_LEN: usize = 2;

// Every id fits its two bytes, so encoding one loses nothing.
const _: () = assert!(PART_IDS <= 1 << 16 && STEP_IDS <= 1 << 16 && FIXED_IDS <= 1 << 16);

/// Writes out one typed index. The three ids have one shape and are three types, so one
/// cannot be passed where another is wanted.
macro_rules! typed_index {
    ($(#[$doc:meta])* $name:ident, $limit:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $name(usize);

        impl $name {
            #[doc = concat!("The id at this index, or `None` at or past [`", stringify!($limit), "`].")]
            pub const fn new(index: usize) -> Option<$name> {
                if index < $limit {
                    Some($name(index))
                } else {
                    None
                }
            }

            #[doc = concat!("The id at index `I`, named when compiled. An `I` at or past [`", stringify!($limit), "`] does not build.")]
            pub const fn of<const I: usize>() -> $name {
                const { assert!(I < $limit, "the id is past its limit") };
                $name(I)
            }

            /// This id's index, below its limit.
            pub const fn index(self) -> usize {
                self.0
            }

            /// This id's byte form: its index, little-endian.
            pub const fn encode(&self) -> [u8; ID_LEN] {
                let [low, high, ..] = self.0.to_le_bytes();
                [low, high]
            }

            /// The id these bytes are, or `None` at or past the limit. All zero is id 0.
            pub fn decode(bytes: &[u8; ID_LEN]) -> Option<$name> {
                $name::new(usize::from(u16::from_le_bytes(*bytes)))
            }
        }
    };
}

typed_index!(
    /// A part: one row of the part table.
    ///
    /// An id named past its limit does not build:
    ///
    /// ```compile_fail,E0080
    /// const PAST: sos_types::PartId = sos_types::PartId::of::<{ sos_types::PART_IDS }>();
    /// ```
    ///
    /// The same at the last id builds and runs:
    ///
    /// ```
    /// const LAST: sos_types::PartId = sos_types::PartId::of::<{ sos_types::PART_IDS - 1 }>();
    /// assert_eq!(LAST.index(), sos_types::PART_IDS - 1);
    /// ```
    ///
    /// An id's byte form is public, for a part that refers to another part:
    ///
    /// ```
    /// use sos_types::{PartId, ID_LEN};
    /// let bytes: [u8; ID_LEN] = PartId::of::<7>().encode();
    /// assert_eq!(PartId::decode(&bytes), Some(PartId::of::<7>()));
    /// ```
    ///
    /// A step's id cannot be passed where a part's is wanted:
    ///
    /// ```compile_fail,E0308
    /// let part: sos_types::PartId = sos_types::StepId::of::<0>();
    /// ```
    ///
    /// The same with the right type builds and runs:
    ///
    /// ```
    /// let part: sos_types::PartId = sos_types::PartId::of::<0>();
    /// assert_eq!(part.index(), 0);
    /// ```
    PartId,
    PART_IDS
);

typed_index!(
    /// A step: the function that makes one part's next value.
    StepId,
    STEP_IDS
);

typed_index!(
    /// A piece of code or a page table: of an observer, of a step on one side, or of a
    /// hart's kernel.
    FixedId,
    FIXED_IDS
);

// A part and its step have one index, so each converts to the other without failing.
const _: () = assert!(STEP_IDS == PART_IDS);

impl PartId {
    /// The step that makes this part: the step with the same index.
    pub const fn step(self) -> StepId {
        StepId(self.0)
    }
}

impl StepId {
    /// The part this step makes: the part with the same index.
    pub const fn part(self) -> PartId {
        PartId(self.0)
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::{check, CODE_AND_PAGE_TABLE, HARTS, OBSERVERS, SIDES};

    #[test]
    fn every_part_has_one_step_so_there_are_as_many_step_ids_as_part_ids() {
        assert_eq!(STEP_IDS, PART_IDS);
    }

    #[test]
    fn fixed_ids_name_the_code_and_page_table_of_every_observer_step_side_and_hart() {
        assert_eq!(
            FIXED_IDS,
            CODE_AND_PAGE_TABLE * (OBSERVERS + SIDES * STEP_IDS + HARTS)
        );
    }

    #[test]
    fn an_id_below_its_limit_is_made_and_gives_back_its_index() {
        for i in [0, 1, PART_IDS - 1] {
            assert_eq!(PartId::new(i).unwrap().index(), i);
        }
        for i in [0, 1, STEP_IDS - 1] {
            assert_eq!(StepId::new(i).unwrap().index(), i);
        }
        for i in [0, 1, FIXED_IDS - 1] {
            assert_eq!(FixedId::new(i).unwrap().index(), i);
        }
    }

    #[test]
    fn an_id_at_or_past_its_limit_is_refused() {
        for i in [PART_IDS, PART_IDS + 1, usize::MAX] {
            assert_eq!(PartId::new(i), None);
        }
        for i in [STEP_IDS, STEP_IDS + 1, usize::MAX] {
            assert_eq!(StepId::new(i), None);
        }
        for i in [FIXED_IDS, FIXED_IDS + 1, usize::MAX] {
            assert_eq!(FixedId::new(i), None);
        }
    }

    #[test]
    fn an_id_named_when_compiled_is_the_same_id() {
        const PART: PartId = PartId::of::<7>();
        const STEP: StepId = StepId::of::<7>();
        const FIXED: FixedId = FixedId::of::<7>();
        assert_eq!(Some(PART), PartId::new(7));
        assert_eq!(Some(STEP), StepId::new(7));
        assert_eq!(Some(FIXED), FixedId::new(7));
    }

    #[test]
    fn a_part_s_step_has_its_index_and_gives_the_part_back() {
        for i in [0, 1, 0x80, PART_IDS - 1] {
            let part = PartId::new(i).unwrap();
            assert_eq!(part.step(), StepId::new(i).unwrap());
            assert_eq!(part.step().part(), part);
        }
        for i in 0..STEP_IDS {
            let step = StepId::new(i).unwrap();
            assert_eq!(step.part().index(), i);
            assert_eq!(step.part().step(), step);
        }
    }

    #[test]
    fn an_id_is_two_bytes_little_endian() {
        assert_eq!(crate::ID_LEN, 2);
        assert_eq!(PartId::new(0x12).unwrap().encode(), [0x12, 0x00]);
        assert_eq!(FixedId::new(0x0302).unwrap().encode(), [0x02, 0x03]);
    }

    #[test]
    fn an_id_has_one_byte_form() {
        let parts = [0, 1, 0x80, PART_IDS - 1].map(|i| PartId::new(i).unwrap());
        check::byte_form(&parts, PartId::encode, PartId::decode);
        let steps = [0, 1, 0x80, STEP_IDS - 1].map(|i| StepId::new(i).unwrap());
        check::byte_form(&steps, StepId::encode, StepId::decode);
        let fixed = [0, 1, 0x0302, FIXED_IDS - 1].map(|i| FixedId::new(i).unwrap());
        check::byte_form(&fixed, FixedId::encode, FixedId::decode);
    }

    #[test]
    fn zero_is_id_0_and_ff_and_the_pattern_are_past_every_limit() {
        check::fills(PartId::decode, PartId::new(0), None, None);
        check::fills(StepId::decode, StepId::new(0), None, None);
        check::fills(FixedId::decode, FixedId::new(0), None, None);
    }
}
