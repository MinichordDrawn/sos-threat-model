//! What every name of a program holds at boot, as the kernel's do. `protocol.md`, "Slots and
//! labels", said for a program: every hart's round number for it 0; slot 0 labelled for
//! its round 0, made in period 0, with its value at boot, the start's state and rows, and
//! no row changed (`records/briefs/141`, decided 3); slot 1 `Empty` and all zero;
//! answers, votes and the stage all zero, and the stage's period period 0. Every piece of
//! its code and every page table has bytes of its own, and every OS member's reference is a
//! copy. In the simulator a fixed thing is its id and then a fill of its own, apart from the
//! kernel's fill, so no thing of a program's is the bytes of a thing of the kernel's.

use super::store::ProgramFault;
use sos_parts::map::FIXED_LEN;
use sos_parts::program::{Fixed, Name, ProgramRow};
use sos_types::program::{Label, Round};
use sos_types::{SlotId, Tick, ID_LEN};

// A fixed thing's id fits in its bytes.
const _: () = assert!(ID_LEN <= FIXED_LEN);

/// What a program's fixed thing's bytes are filled with after its id: not the kernel's.
const FILL: u8 = 0xC3;

/// Fills `place`, `name`'s place, with what it holds at boot for `row`'s program.
/// `WrongLength`, and nothing filled, if `place` is not its length.
pub fn program_at_boot(row: &ProgramRow, name: Name, place: &mut [u8]) -> Result<(), ProgramFault> {
    if place.len() != name.place().length() {
        return Err(ProgramFault::WrongLength {
            name,
            length: place.len(),
        });
    }
    let label;
    let round;
    let period;
    let built;
    let start;
    let held: &[u8] = match name {
        Name::Label(SlotId::Zero) => {
            label = Label::For {
                round: Round::ZERO,
                made: Tick::BOOT,
            }
            .encode();
            &label
        }
        Name::Bytes(SlotId::Zero) => {
            start = (row.start)().encode();
            &start
        }
        Name::Round(_) => {
            round = Round::ZERO.encode();
            &round
        }
        Name::StagePeriod => {
            period = Tick::BOOT.encode();
            &period
        }
        Name::Fixed(thing) | Name::Reference { of: thing, .. } => {
            built = built_bytes(thing);
            &built
        }
        // No row has changed at boot: the rows that changed are empty, all zero.
        Name::Changed(_)
        | Name::Label(SlotId::One)
        | Name::Bytes(SlotId::One)
        | Name::First { .. }
        | Name::Second { .. }
        | Name::About { .. }
        | Name::Vote { .. }
        | Name::Head
        | Name::Body => {
            place.fill(0);
            return Ok(());
        }
    };
    if held.len() != place.len() {
        return Err(ProgramFault::WrongLength {
            name,
            length: held.len(),
        });
    }
    place.copy_from_slice(held);
    Ok(())
}

/// The bytes a program's fixed thing is built with: its id, then the fill.
fn built_bytes(fixed: Fixed) -> [u8; FIXED_LEN] {
    let mut bytes = [FILL; FIXED_LEN];
    for (to, from) in bytes.iter_mut().zip(fixed.id().encode()) {
        *to = from;
    }
    bytes
}
