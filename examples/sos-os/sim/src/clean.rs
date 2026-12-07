//! Tests of clean periods: what `protocol.md` says the state is after `n` of them, with no
//! fault. `simulator.md`, "The system for the run", and `S(r)`.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::outcome::{Ended, Outcome};
    use crate::{Entry, Machine};
    use sos_parts::counter::Counter;
    use sos_parts::fixed::Fixed;
    use sos_parts::kernel_part::KernelPart;
    use sos_parts::map::Name;
    use sos_parts::tables::Row;
    use sos_types::{
        First, Hart, Instance, Label, Part, Round, Say, Seat, Second, Third, Tick, Verdict, Vote,
    };

    /// A label for round `round`, made in period `round`: in a clean run every round is
    /// made in the period of its own number.
    fn label(round: u64) -> Vec<u8> {
        Label::For {
            round: Round::new(round),
            made: Tick::new(round),
        }
        .encode()
        .to_vec()
    }

    fn read(machine: &Machine, name: Name) -> Vec<u8> {
        machine.read(name).unwrap().to_vec()
    }

    /// Checks everything the brief asks of the state after `n` clean periods, `last` being
    /// what the last period's entries gave back.
    fn check_after(n: u64, machine: &Machine, boot: &Machine, last: &[Outcome]) {
        assert_eq!(machine.now(), Tick::new(n));
        for hart in Hart::ALL {
            assert_eq!(
                read(machine, Name::Round(hart)),
                Round::new(n).encode(),
                "{n} {hart:?}"
            );
        }
        let round = Round::new(n);
        for row in Row::all() {
            for instance in Instance::ALL {
                let slot = round.slot();
                let other = slot.other();
                let at = |slot| {
                    (
                        read(
                            machine,
                            Name::Label {
                                row,
                                instance,
                                slot,
                            },
                        ),
                        read(
                            machine,
                            Name::Bytes {
                                row,
                                instance,
                                slot,
                            },
                        ),
                    )
                };
                assert_eq!(
                    at(slot),
                    (
                        label(n),
                        KernelPart::untyped(Counter::new(n)).encode().to_vec()
                    ),
                    "{n} {instance:?}"
                );
                assert_eq!(
                    at(other),
                    (
                        label(n - 1),
                        KernelPart::untyped(Counter::new(n - 1)).encode().to_vec()
                    ),
                    "{n} {instance:?}"
                );
            }
        }
        let now = Tick::new(n);
        let clear = Verdict::Clear {
            round: Round::new(n - 1),
        };
        for by in Seat::ALL {
            for copy in Hart::ALL {
                assert_eq!(
                    read(machine, Name::First { by, copy }),
                    First::new(now, clear).encode()
                );
                assert_eq!(
                    read(machine, Name::Second { by, copy }),
                    Second::new(now, clear).encode()
                );
            }
        }
        let yes = Vote::new(
            now,
            Say::Yes {
                round: Round::new(n - 1),
            },
        );
        for by in Hart::ALL {
            for copy in Hart::ALL {
                assert_eq!(read(machine, Name::Vote { by, copy }), yes.encode());
            }
        }
        assert_eq!(last.len(), crate::schedule().len());
        for outcome in last {
            assert_eq!(outcome.ended, Ended::Whole, "{n} {:?}", outcome.entry);
            if let Entry::Repair(_) = outcome.entry {
                assert!(outcome.writes.is_empty(), "{n} {:?}", outcome.entry);
            }
        }
        for thing in Fixed::all() {
            let name = Name::Fixed(thing);
            assert_eq!(read(machine, name), read(boot, name));
            for member in Third::ALL {
                let reference = Name::Reference { member, of: thing };
                assert_eq!(read(machine, reference), read(boot, reference));
            }
        }
    }

    #[test]
    fn after_n_clean_periods_every_hart_holds_n_and_every_instance_the_counter_n() {
        let boot = Machine::boot().unwrap();
        for n in 1..=7 {
            let mut machine = boot.clone();
            let mut last = Vec::new();
            for _ in 0..n {
                last = machine.clean_period().unwrap();
            }
            check_after(n, &machine, &boot, &last);
        }
    }

    #[test]
    fn two_machines_run_alike_are_alike_byte_for_byte() {
        let mut one = Machine::boot().unwrap();
        let mut two = Machine::boot().unwrap();
        for _ in 0..6 {
            let a = one.clean_period().unwrap();
            let b = two.clean_period().unwrap();
            assert_eq!(a, b);
            assert_eq!(one, two);
        }
    }

    #[test]
    fn a_clean_period_refuses_no_write() {
        let mut machine = Machine::boot().unwrap();
        for _ in 0..5 {
            for outcome in machine.clean_period().unwrap() {
                assert!(
                    !matches!(outcome.ended, Ended::Fault(_)),
                    "{:?}",
                    outcome.entry
                );
            }
        }
    }

    /// A plain store over the simulator's memory: the one-writer check and the bytes, with
    /// no limit, no hand and no list but the writes it is asked for.
    struct Bare {
        memory: crate::memory::Memory,
        made: Vec<crate::Write>,
    }

    impl sos_period::Store for Bare {
        type Stop = crate::writes::Stop;
        type Layout = sos_parts::layout::Packed;

        fn word(&self, name: Name) -> Result<[u8; 8], Self::Stop> {
            Ok(self.memory.read(name)?.try_into().unwrap())
        }

        fn twice(&self, name: Name, into: &mut [u8]) -> Result<sos_period::Seen, Self::Stop> {
            into.copy_from_slice(self.memory.read(name)?);
            Ok(sos_period::Seen::There)
        }

        fn equal(&self, a: Name, b: Name) -> Result<bool, Self::Stop> {
            Ok(self.memory.read(a)? == self.memory.read(b)?)
        }

        fn write(&mut self, writing: sos_period::Writing<'_>) -> Result<(), Self::Stop> {
            self.make(writing.by(), writing.name(), writing.bytes())
        }

        fn copy(&mut self, copying: sos_period::Copying) -> Result<(), Self::Stop> {
            let bytes = self.memory.read(copying.from())?.to_vec();
            self.make(copying.by(), copying.to(), &bytes)
        }

        /// Nothing is typed in the clean runs this store is held to: it answers none, as
        /// the machine's empty device does.
        fn way_in(&mut self, _: &mut [u8; sos_parts::input::TYPED]) -> Result<usize, Self::Stop> {
            Ok(0)
        }
    }

    impl Bare {
        /// Makes a write of `bytes` at `name` by `by`, and lists it.
        fn make(
            &mut self,
            by: sos_parts::map::Writer,
            name: Name,
            bytes: &[u8],
        ) -> Result<(), crate::writes::Stop> {
            let before = self.memory.put(name, bytes)?;
            self.made.push(crate::Write {
                by,
                name,
                before,
                after: bytes.to_vec(),
            });
            Ok(())
        }
    }

    /// Runs `entry` over `bare` in period `now` by `period`'s own way of running a whole
    /// entry, its pieces one after another, and gives back its writes.
    fn run_bare(bare: &mut Bare, now: Tick, entry: Entry) -> Vec<crate::Write> {
        bare.made.clear();
        let now = sos_period::Period::new(now).unwrap();
        let end = sos_period::run_entry(bare, now, entry);
        assert_eq!(end, Ok(()), "{entry:?}");
        std::mem::take(&mut bare.made)
    }

    #[test]
    fn each_entry_over_a_plain_store_makes_the_writes_the_machine_makes_from_boot() {
        let mut machine = Machine::boot().unwrap();
        let mut bare = Bare {
            memory: crate::boot::memory().unwrap(),
            made: Vec::new(),
        };
        for _ in 0..3 {
            let now = machine.tick().unwrap();
            for entry in crate::schedule() {
                let outcome = machine.run(entry, crate::Limit::Whole);
                assert_eq!(outcome.ended, Ended::Whole, "{entry:?}");
                assert_eq!(run_bare(&mut bare, now, entry), outcome.writes, "{entry:?}");
                for name in Name::all() {
                    assert_eq!(bare.memory.read(name).ok(), machine.read(name), "{name:?}");
                }
            }
        }
    }
}
