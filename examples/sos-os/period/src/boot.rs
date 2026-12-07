//! What every name holds at boot. `protocol.md`, "Slots and labels": every hart's round
//! number 0; slot 0 of every instance labelled for round 0, made in period 0, with the
//! part's bytes at boot; slot 1 `Empty` and all zero. Answers, votes and stages are all
//! zero, and a stage says it was filled in period 0. Every piece of code and every page
//! table has bytes of its own, and every member's reference is a copy. Each input copy is
//! count zero, zeros and period 0 (`edge.md`, "Input").

//!
//! Boot is the system begun from outside, before any period, so it is no entry and has no
//! writer: whoever begins the system fills each place with what [`at_boot`] gives. The
//! simulator fills its array so, and the kernel its memory. No piece runs in period 0, so
//! those zeros are never read as a period's: `Period` cannot be made of period 0.
//!
//! In the simulator a piece of code or a page table has no bytes of its own, so each is
//! its id and then a fill, as here. On the machine all twenty are real, each its domain's
//! whole run of pages, which the link and boot's building of the tables make, and each
//! member's reference of one is boot's copy of it: there boot fills only the other names.
//!
//! So [`at_boot`] is handed a [`BootName`], which says the layout its place is long in: a
//! plain `Name`, in the simulator's packed run, where every name is filled; or a `OnePage`,
//! on the machine's pages, which is never a real thing's nor a reference of one. Each
//! place's length is that layout's, and a real thing on the machine, whose bytes no fill
//! gives, is refused by type: there is no `OnePage` of it.

use crate::Fault;
use sos_parts::fixed::Fixed;
use sos_parts::input::InputCopy;
use sos_parts::layout::{Layout, Packed, Paged};
use sos_parts::map::{Name, FIXED_LEN};
use sos_parts::one_page::OnePage;
use sos_types::{Label, Round, SlotId, Tick, ID_LEN};

// A fixed thing's id fits in its bytes, so no two have the same.
const _: () = assert!(ID_LEN <= FIXED_LEN);

/// What a fixed thing's bytes are filled with after its id.
const FILL: u8 = 0x5A;

/// A name boot fills, with the layout its place is long in.
pub trait BootName: Copy {
    /// The layout of the memory the name is filled in.
    type Layout: Layout;

    /// The name.
    fn name(self) -> Name;
}

/// In the simulator's packed run every name is filled, a piece of code and a page table
/// among them, each its few bytes.
impl BootName for Name {
    type Layout = Packed;

    fn name(self) -> Name {
        self
    }
}

/// On the machine's pages boot fills every name that lies in one page, and no real thing.
impl BootName for OnePage {
    type Layout = Paged;

    fn name(self) -> Name {
        OnePage::name(self)
    }
}

/// Fills `place`, which is `booted`'s place, with what the name holds at boot. `WrongLength`,
/// and nothing filled, if `place` is not the place's length in the name's layout.
pub fn at_boot<B: BootName>(booted: B, place: &mut [u8]) -> Result<(), Fault> {
    let name = booted.name();
    if place.len() != B::Layout::length(name) {
        return Err(Fault::WrongLength {
            name,
            length: place.len(),
        });
    }
    let label;
    let built;
    let round;
    let period;
    let input;
    let held: &[u8] = match name {
        Name::Label {
            slot: SlotId::Zero, ..
        } => {
            label = Label::For {
                round: Round::ZERO,
                made: Tick::BOOT,
            }
            .encode();
            &label
        }
        Name::Bytes {
            row,
            slot: SlotId::Zero,
            ..
        } => row.part_row().start(),
        Name::Label {
            slot: SlotId::One, ..
        } => {
            label = Label::Empty.encode();
            &label
        }
        Name::Round(_) => {
            round = Round::ZERO.encode();
            &round
        }
        Name::StagePeriod(_) => {
            period = Tick::BOOT.encode();
            &period
        }
        Name::Input(_) => {
            input = InputCopy::BOOT.encode();
            &input
        }
        Name::Fixed(thing) | Name::Reference { of: thing, .. } => {
            built = built_bytes(thing);
            &built
        }
        Name::Bytes {
            slot: SlotId::One, ..
        }
        | Name::First { .. }
        | Name::Second { .. }
        | Name::Vote { .. }
        | Name::Stage(_) => {
            place.fill(0);
            return Ok(());
        }
    };
    if held.len() != place.len() {
        return Err(Fault::WrongLength {
            name,
            length: held.len(),
        });
    }
    place.copy_from_slice(held);
    Ok(())
}

/// The bytes a fixed thing is built with: its id, then the fill. Different for each.
fn built_bytes(fixed: Fixed) -> [u8; FIXED_LEN] {
    let mut bytes = [FILL; FIXED_LEN];
    for (to, from) in bytes.iter_mut().zip(fixed.id().encode()) {
        *to = from;
    }
    bytes
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::plain::Plain;
    use sos_parts::input::{Count, InputCopy, TYPED};
    use sos_parts::map::MAP_LEN;

    use sos_types::Instance;

    /// Bytes no place holds at boot, to fill a place with before boot fills it.
    const NOISE: u8 = 0xEE;

    #[test]
    fn boot_is_as_the_page_says_name_by_name() {
        let store = Plain::boot();
        for name in Name::all() {
            let held = store.read(name).unwrap();
            let length = name.place().length();
            match name {
                Name::Label {
                    slot: SlotId::Zero, ..
                } => assert_eq!(
                    Label::decode(held.try_into().unwrap()),
                    Some(Label::For {
                        round: Round::ZERO,
                        made: Tick::BOOT
                    }),
                    "{name:?}"
                ),
                Name::Bytes {
                    row,
                    slot: SlotId::Zero,
                    ..
                } => assert_eq!(held, row.part_row().start(), "{name:?}"),
                Name::Label {
                    slot: SlotId::One, ..
                } => {
                    assert_eq!(
                        Label::decode(held.try_into().unwrap()),
                        Some(Label::Empty),
                        "{name:?}"
                    );
                    assert!(held.iter().all(|byte| *byte == 0), "{name:?}");
                }
                Name::Round(_) => assert_eq!(
                    Round::decode(held.try_into().unwrap()),
                    Round::ZERO,
                    "{name:?}"
                ),
                Name::StagePeriod(_) => assert_eq!(
                    Tick::decode(held.try_into().unwrap()),
                    Tick::BOOT,
                    "{name:?}"
                ),
                // `edge.md`, "Input": "Boot fills each with count zero, zeros and period 0."
                Name::Input(_) => {
                    let copy = InputCopy::decode(held.try_into().unwrap()).unwrap();
                    assert_eq!(copy.count(), Count::ZERO, "{name:?}");
                    assert_eq!(copy.bytes(), &[0; TYPED], "{name:?}");
                    assert_eq!(copy.period(), Tick::BOOT, "{name:?}");
                }
                Name::Bytes {
                    slot: SlotId::One, ..
                }
                | Name::First { .. }
                | Name::Second { .. }
                | Name::Vote { .. }
                | Name::Stage(_) => {
                    assert_eq!(held.len(), length, "{name:?}");
                    assert!(held.iter().all(|byte| *byte == 0), "{name:?}");
                }
                Name::Reference { of, .. } => {
                    assert_eq!(held, store.read(Name::Fixed(of)).unwrap(), "{name:?}")
                }
                Name::Fixed(thing) => {
                    assert_eq!(held[..ID_LEN], thing.id().encode(), "{name:?}");
                    assert!(held[ID_LEN..].iter().all(|byte| *byte == FILL), "{name:?}");
                }
            }
        }
    }

    #[test]
    fn the_five_instances_of_a_part_are_alike_at_boot() {
        let store = Plain::boot();
        for name in Name::all() {
            let (Name::Label { row, slot, .. } | Name::Bytes { row, slot, .. }) = name else {
                continue;
            };
            for instance in Instance::ALL {
                let other = match name {
                    Name::Label { .. } => Name::Label {
                        row,
                        instance,
                        slot,
                    },
                    _ => Name::Bytes {
                        row,
                        instance,
                        slot,
                    },
                };
                assert_eq!(store.read(name), store.read(other), "{name:?}");
            }
        }
    }

    #[test]
    fn every_fixed_thing_has_bytes_of_its_own() {
        let store = Plain::boot();
        for one in Fixed::all() {
            for other in Fixed::all().filter(|other| *other != one) {
                assert_ne!(
                    store.read(Name::Fixed(one)),
                    store.read(Name::Fixed(other)),
                    "{one:?} {other:?}"
                );
            }
        }
    }

    #[test]
    fn boot_fills_every_byte_whatever_was_there() {
        let mut noisy = [NOISE; MAP_LEN];
        for name in Name::all() {
            let place = name.place();
            at_boot(name, &mut noisy[place.offset()..place.end()]).unwrap();
        }
        assert_eq!(&noisy, Plain::boot().memory());
    }

    #[test]
    fn on_the_machine_every_name_in_one_page_is_filled_at_its_paged_length_and_no_real_one_can_be()
    {
        let mut filled = 0;
        for name in Name::all() {
            let Some(one) = OnePage::of(name) else {
                assert!(name.real().is_some(), "{name:?}");
                continue;
            };
            assert_eq!(one.name(), name);
            let length = Paged::length(name);
            let mut on_pages = [NOISE; 128];
            assert_eq!(at_boot(one, &mut on_pages[..length]), Ok(()), "{name:?}");
            let mut packed = [!NOISE; 128];
            at_boot(name, &mut packed[..Packed::length(name)]).unwrap();
            assert_eq!(on_pages[..length], packed[..length], "{name:?}");
            assert!(on_pages[length..].iter().all(|byte| *byte == NOISE));
            filled += 1;
        }
        assert_eq!(filled, OnePage::all().count());
        // Every fixed thing is real, and each has a name and a reference with each member:
        // none of those is filled.
        let real_names = sos_parts::real::REAL * (1 + sos_types::MEMBERS);
        assert_eq!(filled, Name::all().count() - real_names);
    }

    #[test]
    fn a_place_not_of_its_name_s_length_is_refused_and_left_as_it_was() {
        for name in Name::all() {
            let length = name.place().length();
            for wrong in [length - 1, length + 1] {
                let mut place = [NOISE; 128];
                assert_eq!(
                    at_boot(name, &mut place[..wrong]),
                    Err(Fault::WrongLength {
                        name,
                        length: wrong
                    }),
                    "{name:?}"
                );
                assert!(place.iter().all(|byte| *byte == NOISE), "{name:?}");
            }
        }
    }
}
