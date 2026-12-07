//! Tests that a piece takes every name's length from its store's layout, and copies a fixed
//! thing back whole through its store's copy. `spaces.md`, "Code and page tables become
//! real": "How long a named thing is, is the layout's to say", "The rules compare what they
//! are handed, whatever its length", and "A copy back is one write of the whole thing".
//!
//! The store here lays every piece of code, page table and reference out as three words, as
//! the machine's layout lays a real thing out as its run of pages, and every other name as
//! the simulator's map does. A thing changed past its first word is then found only if the
//! look compares the whole of it, and put right only if repair copies the whole of it.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::plain::now;
    use crate::{at_boot, run_entry, schedule, Copying, Fault, Seen, Store, Writing};
    use sos_parts::fixed::{Fixed, Kind, Owner, FIXED};
    use sos_parts::layout::Layout;
    use sos_parts::map::{Name, MAP_LEN};
    use sos_parts::tables::Doing;
    use sos_types::{Hart, Round, Side, Third, MEMBERS};

    /// How long a piece of code, a page table or a reference is in this layout.
    const WIDE: usize = 24;

    /// The test's layout: every fixed thing and reference three words, every other name as
    /// the map has it.
    enum Wide {}

    impl Layout for Wide {
        fn length(name: Name) -> usize {
            match name {
                Name::Fixed(_) | Name::Reference { .. } => WIDE,
                _ => name.place().length(),
            }
        }
    }

    /// Memory laid out by [`Wide`]: the map for every name but the fixed things and the
    /// references, which are kept apart at their wider length; and a count of how each of
    /// those was written.
    struct Wider {
        map: [u8; MAP_LEN],
        things: [[u8; WIDE]; FIXED],
        references: [[[u8; WIDE]; FIXED]; MEMBERS],
        /// Writes of a fixed thing or a reference handed its bytes.
        written: usize,
        /// Copies to a fixed thing or a reference, from where the bytes lay.
        copied: usize,
    }

    impl Wider {
        /// Memory at boot: every name of the map as `at_boot` gives it, and each fixed thing
        /// three words of its own, each reference a copy of its thing.
        fn boot() -> Wider {
            let mut map = [0; MAP_LEN];
            for name in Name::all() {
                let place = name.place();
                at_boot(name, &mut map[place.offset()..place.end()]).unwrap();
            }
            let things: [[u8; WIDE]; FIXED] =
                core::array::from_fn(|k| [u8::try_from(k + 1).unwrap(); WIDE]);
            Wider {
                map,
                things,
                references: [things; MEMBERS],
                written: 0,
                copied: 0,
            }
        }

        /// The bytes at `name`, to write.
        fn at(&mut self, name: Name) -> &mut [u8] {
            match name {
                Name::Fixed(thing) => &mut self.things[thing.id().index()],
                Name::Reference { member, of } => {
                    &mut self.references[member.index()][of.id().index()]
                }
                _ => {
                    let place = name.place();
                    &mut self.map[place.offset()..place.end()]
                }
            }
        }

        /// Every hart's round number.
        fn rounds(&self) -> [u64; 4] {
            Hart::ALL.map(|hart| {
                Round::decode(self.read(Name::Round(hart)).unwrap().try_into().unwrap()).get()
            })
        }

        /// Runs every entry of period `period`.
        fn period(&mut self, period: u64) {
            for entry in schedule() {
                run_entry(self, now(period), entry).unwrap();
            }
        }
    }

    impl Wider {
        /// The bytes at `name`, as the store holds them.
        fn read(&self, name: Name) -> Result<&[u8], Fault> {
            Ok(match name {
                Name::Fixed(thing) => &self.things[thing.id().index()],
                Name::Reference { member, of } => &self.references[member.index()][of.id().index()],
                _ => {
                    let place = name.place();
                    &self.map[place.offset()..place.end()]
                }
            })
        }
    }

    impl Store for Wider {
        type Stop = Fault;
        type Layout = Wide;

        fn word(&self, name: Name) -> Result<[u8; 8], Fault> {
            Ok(self.read(name)?.try_into().unwrap())
        }

        fn twice(&self, name: Name, into: &mut [u8]) -> Result<Seen, Fault> {
            into.copy_from_slice(self.read(name)?);
            Ok(Seen::There)
        }

        fn equal(&self, a: Name, b: Name) -> Result<bool, Fault> {
            Ok(self.read(a)? == self.read(b)?)
        }

        fn write(&mut self, writing: Writing<'_>) -> Result<(), Fault> {
            let name = writing.name();
            if matches!(name, Name::Fixed(_) | Name::Reference { .. }) {
                self.written += 1;
            }
            self.at(name).copy_from_slice(writing.bytes());
            Ok(())
        }

        fn copy(&mut self, copying: Copying) -> Result<(), Fault> {
            let bytes: [u8; WIDE] = self.read(copying.from())?.try_into().unwrap();
            self.copied += 1;
            self.at(copying.to()).copy_from_slice(&bytes);
            Ok(())
        }

        /// Nothing is typed into this store: it answers none.
        fn way_in(&mut self, _: &mut [u8; sos_parts::input::TYPED]) -> Result<usize, Fault> {
            Ok(0)
        }
    }

    /// Side A's step's code.
    fn step_code() -> Fixed {
        let side_a = Doing::all().find(|doing| doing.side() == Side::A).unwrap();
        Fixed::of(Owner::Doing(side_a), Kind::Code).unwrap()
    }

    #[test]
    fn over_a_wider_layout_three_clean_periods_record_and_nothing_fixed_is_written() {
        let mut store = Wider::boot();
        for period in 1..=3 {
            store.period(period);
        }
        assert_eq!(store.rounds(), [3; 4]);
        assert_eq!((store.written, store.copied), (0, 0));
    }

    #[test]
    fn a_thing_changed_past_its_first_word_is_found_and_copied_back_whole_by_one_copy() {
        let mut store = Wider::boot();
        store.period(1);
        let thing = Name::Fixed(step_code());
        store.at(thing)[WIDE - 1] ^= 0xFF;
        store.period(2);
        // Found by the members at the first look: nothing recorded.
        assert_eq!(store.rounds(), [1; 4]);
        // Put right in repair by one copy from a reference, and by no write of its bytes.
        assert_eq!((store.written, store.copied), (0, 1));
        let reference = Name::Reference {
            member: Third::Zero,
            of: step_code(),
        };
        assert_eq!(store.read(thing).unwrap(), store.read(reference).unwrap());
        store.period(3);
        assert_eq!(store.rounds(), [2; 4]);
    }

    #[test]
    fn a_reference_changed_past_its_first_word_is_found_and_set_again_by_its_member_by_one_copy() {
        let mut store = Wider::boot();
        store.period(1);
        let kernel = Fixed::of(Owner::Kernel(Hart::H0), Kind::Code).unwrap();
        let reference = Name::Reference {
            member: Third::One,
            of: kernel,
        };
        store.at(reference)[WIDE - 1] ^= 0xFF;
        store.period(2);
        assert_eq!(store.rounds(), [1; 4]);
        assert_eq!((store.written, store.copied), (0, 1));
        let other = Name::Reference {
            member: Third::Two,
            of: kernel,
        };
        assert_eq!(store.read(reference).unwrap(), store.read(other).unwrap());
        store.period(3);
        assert_eq!(store.rounds(), [2; 4]);
    }
}
