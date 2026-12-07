//! Memory at boot. `protocol.md`, "Slots and labels". What every name holds at boot is
//! `period`'s, [`sos_period::at_boot`], written once for the simulator and the kernel; the
//! simulator fills its array with it, name by name.
//!
//! Boot is the system begun from outside, before any period, so it puts its bytes in with
//! no writer: there is no phase yet for a writer to be in.

use crate::fault::from_period;
use crate::memory::Memory;
use crate::Fault;
use sos_parts::map::Name;

/// Memory as it is at boot: every name's place filled as `period` says.
pub(crate) fn memory() -> Result<Memory, Fault> {
    let mut memory = Memory::zero();
    for name in Name::all() {
        sos_period::at_boot(name, memory.place_mut(name)?).map_err(from_period)?;
    }
    Ok(memory)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::Machine;
    use sos_parts::fixed::Fixed;
    use sos_parts::input::InputCopy;
    use sos_parts::map::Name;

    use sos_types::{Label, Round, SlotId, Tick};

    #[test]
    fn boot_is_as_the_page_says_name_by_name() {
        let machine = Machine::boot().unwrap();
        assert_eq!(machine.now(), Tick::BOOT);
        let zero = |name: Name| vec![0; name.place().length()];
        for name in Name::all() {
            let held = machine.read(name).unwrap().to_vec();
            let want = match name {
                Name::Label {
                    slot: SlotId::Zero, ..
                } => Label::For {
                    round: Round::ZERO,
                    made: Tick::BOOT,
                }
                .encode()
                .to_vec(),
                Name::Bytes {
                    row,
                    slot: SlotId::Zero,
                    ..
                } => row.part_row().start().to_vec(),
                Name::Label {
                    slot: SlotId::One, ..
                } => Label::Empty.encode().to_vec(),
                Name::StagePeriod(_) => Tick::BOOT.encode().to_vec(),
                Name::Bytes {
                    slot: SlotId::One, ..
                }
                | Name::Round(_)
                | Name::First { .. }
                | Name::Second { .. }
                | Name::Vote { .. }
                | Name::Stage(_) => zero(name),
                // Count zero, zeros and period 0: every byte zero.
                Name::Input(_) => InputCopy::BOOT.encode().to_vec(),
                Name::Reference { of, .. } => machine.read(Name::Fixed(of)).unwrap().to_vec(),
                Name::Fixed(_) => held.clone(),
            };
            assert_eq!(held, want, "{name:?}");
        }
    }

    #[test]
    fn every_fixed_thing_has_bytes_of_its_own() {
        let machine = Machine::boot().unwrap();
        let things: Vec<Vec<u8>> = Fixed::all()
            .map(|fixed| machine.read(Name::Fixed(fixed)).unwrap().to_vec())
            .collect();
        for (i, one) in things.iter().enumerate() {
            assert_ne!(one, &vec![0; one.len()], "fixed thing {i} is all zero");
            for (j, other) in things.iter().enumerate().skip(i + 1) {
                assert_ne!(one, other, "fixed things {i} and {j} are alike");
            }
        }
    }
}
