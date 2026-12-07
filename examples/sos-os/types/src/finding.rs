//! Everything a look can find. `design.md`, "The types" and "The checks".

use crate::bytes::{join, split};
use crate::id::ID_LEN;
use crate::{FixedId, Instance, PartId, Side, StepId};

/// The length of a finding's byte form: a tag, an id, and one byte for an instance or a
/// side. What a finding does not use is zero.
pub const FINDING_LEN: usize = 1 + ID_LEN + 1;

pub(crate) const ROUNDS_DIFFER: u8 = 0x01;
pub(crate) const WRONG_LABEL: u8 = 0x02;
pub(crate) const PART_DIFFERS: u8 = 0x03;
pub(crate) const FIXED_DIFFERS: u8 = 0x04;
pub(crate) const REFERENCE_DIFFERS: u8 = 0x05;
pub(crate) const RESULT_MISSING: u8 = 0x06;
pub(crate) const RESULTS_DIFFER: u8 = 0x07;
pub(crate) const NOT_A_VALUE: u8 = 0x08;
pub(crate) const NOT_ALLOWED: u8 = 0x09;

/// Everything that can be found. No strings, no codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finding {
    /// The four round numbers are not all equal.
    RoundsDiffer,
    /// An instance's slot for the round is not labelled for it.
    WrongLabel(PartId, Instance),
    /// An instance is not the copy it is held to.
    PartDiffers(PartId, Instance),
    /// Code or a page table is not my reference.
    FixedDiffers(FixedId),
    /// The reference of the member I check is not mine.
    ReferenceDiffers(FixedId),
    /// A doing left nothing made this period.
    ResultMissing(StepId, Side),
    /// The two doings disagree.
    ResultsDiffer(StepId),
    /// A result does not decode.
    NotAValue(StepId),
    /// A result may not follow the value before.
    NotAllowed(StepId),
}

impl Finding {
    /// This finding's byte form.
    pub fn encode(&self) -> [u8; FINDING_LEN] {
        let none = [0; ID_LEN];
        let (tag, id, last) = match *self {
            Finding::RoundsDiffer => (ROUNDS_DIFFER, none, 0),
            Finding::WrongLabel(part, instance) => (WRONG_LABEL, part.encode(), instance.byte()),
            Finding::PartDiffers(part, instance) => (PART_DIFFERS, part.encode(), instance.byte()),
            Finding::FixedDiffers(fixed) => (FIXED_DIFFERS, fixed.encode(), 0),
            Finding::ReferenceDiffers(fixed) => (REFERENCE_DIFFERS, fixed.encode(), 0),
            Finding::ResultMissing(step, side) => (RESULT_MISSING, step.encode(), side.byte()),
            Finding::ResultsDiffer(step) => (RESULTS_DIFFER, step.encode(), 0),
            Finding::NotAValue(step) => (NOT_A_VALUE, step.encode(), 0),
            Finding::NotAllowed(step) => (NOT_ALLOWED, step.encode(), 0),
        };
        let head: [u8; 1 + ID_LEN] = join([tag], id);
        join(head, [last])
    }

    /// The finding these bytes are, or `None` if they are not exactly one finding's form.
    pub fn decode(bytes: &[u8; FINDING_LEN]) -> Option<Finding> {
        let (head, [last]): ([u8; 1 + ID_LEN], [u8; 1]) = split(*bytes);
        let ([tag], id): ([u8; 1], [u8; ID_LEN]) = split(head);
        let unused = last == 0;
        match tag {
            ROUNDS_DIFFER => (id == [0; ID_LEN] && unused).then_some(Finding::RoundsDiffer),
            WRONG_LABEL => Some(Finding::WrongLabel(
                PartId::decode(&id)?,
                Instance::from_byte(last)?,
            )),
            PART_DIFFERS => Some(Finding::PartDiffers(
                PartId::decode(&id)?,
                Instance::from_byte(last)?,
            )),
            FIXED_DIFFERS if unused => Some(Finding::FixedDiffers(FixedId::decode(&id)?)),
            REFERENCE_DIFFERS if unused => Some(Finding::ReferenceDiffers(FixedId::decode(&id)?)),
            RESULT_MISSING => Some(Finding::ResultMissing(
                StepId::decode(&id)?,
                Side::from_byte(last)?,
            )),
            RESULTS_DIFFER if unused => Some(Finding::ResultsDiffer(StepId::decode(&id)?)),
            NOT_A_VALUE if unused => Some(Finding::NotAValue(StepId::decode(&id)?)),
            NOT_ALLOWED if unused => Some(Finding::NotAllowed(StepId::decode(&id)?)),
            _ => None,
        }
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
    use crate::{
        check, FixedId, Instance, PartId, Side, StepId, Third, FIXED_IDS, PART_IDS, STEP_IDS,
    };

    /// Every variant, with each id at both ends of its range and every instance and side.
    fn some_findings() -> [Finding; 26] {
        let part_first = PartId::new(0).unwrap();
        let part_last = PartId::new(PART_IDS - 1).unwrap();
        let step_first = StepId::new(0).unwrap();
        let step_last = StepId::new(STEP_IDS - 1).unwrap();
        let fixed_first = FixedId::new(0).unwrap();
        let fixed_last = FixedId::new(FIXED_IDS - 1).unwrap();
        let [i0, i1, i2, i3, i4] = Instance::ALL;
        let [a, b] = Side::ALL;
        [
            Finding::RoundsDiffer,
            Finding::WrongLabel(part_first, i0),
            Finding::WrongLabel(part_last, i1),
            Finding::WrongLabel(part_first, i2),
            Finding::WrongLabel(part_last, i3),
            Finding::WrongLabel(part_first, i4),
            Finding::PartDiffers(part_last, i0),
            Finding::PartDiffers(part_first, i1),
            Finding::PartDiffers(part_last, i2),
            Finding::PartDiffers(part_first, i3),
            Finding::PartDiffers(part_last, i4),
            Finding::FixedDiffers(fixed_first),
            Finding::FixedDiffers(fixed_last),
            Finding::ReferenceDiffers(fixed_first),
            Finding::ReferenceDiffers(fixed_last),
            Finding::ResultMissing(step_first, a),
            Finding::ResultMissing(step_last, a),
            Finding::ResultMissing(step_first, b),
            Finding::ResultMissing(step_last, b),
            Finding::ResultsDiffer(step_first),
            Finding::ResultsDiffer(step_last),
            Finding::NotAValue(step_first),
            Finding::NotAValue(step_last),
            Finding::NotAllowed(step_first),
            Finding::NotAllowed(step_last),
            Finding::PartDiffers(PartId::new(0x80).unwrap(), i2),
        ]
    }

    #[test]
    fn a_finding_is_laid_out_as_its_tag_its_id_little_endian_and_its_instance() {
        let finding =
            Finding::PartDiffers(PartId::new(0x12).unwrap(), Instance::Member(Third::One));
        assert_eq!(finding.encode(), [0x03, 0x12, 0x00, 0x03]);
    }

    #[test]
    fn a_finding_is_a_tag_an_id_and_one_more_byte() {
        assert_eq!(FINDING_LEN, 4);
    }

    #[test]
    fn a_finding_has_one_byte_form() {
        check::byte_form(&some_findings(), Finding::encode, Finding::decode);
    }

    #[test]
    fn zero_ff_and_the_pattern_are_not_findings() {
        check::fills(Finding::decode, None, None, None);
    }

    #[test]
    fn an_id_past_its_limit_is_not_a_finding() {
        let mut bytes = Finding::FixedDiffers(FixedId::new(0).unwrap()).encode();
        let past = u16::try_from(FIXED_IDS).unwrap().to_le_bytes();
        bytes[1] = past[0];
        bytes[2] = past[1];
        assert_eq!(Finding::decode(&bytes), None);
    }
}
