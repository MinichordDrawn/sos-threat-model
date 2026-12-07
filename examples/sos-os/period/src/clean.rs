//! Tests of whole clean periods run entry by entry over the plain store from boot: each
//! entry writes exactly the places `protocol.md` says, by their one writer, in its order,
//! and after `n` periods every hart holds round `n` and every instance the counter `n`.
//! The simulator's tests hold its machine to the same writes from the same boot.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::plain::{Plain, Stop};
    use crate::{run_entry, schedule, Entry, Period};
    use sos_parts::counter::Counter;
    use sos_parts::input::CopyId;
    use sos_parts::kernel_part::KernelPart;
    use sos_parts::map::{Name, Writer};
    use sos_parts::tables::Row;
    use sos_types::{Hart, Instance, Label, Part, Round, Seat, SlotId, Tick};

    /// Runs `entry` over `store` in period `now`, its pieces one after another.
    fn run(store: &mut Plain, now: Period, entry: Entry) -> Result<(), Stop> {
        run_entry(store, now, entry)
    }

    /// The bytes and the label of `instance`'s slot `slot` of the one part.
    fn slot(instance: Instance, slot: SlotId) -> [Name; 2] {
        let row = Row::all().next().unwrap();
        [
            Name::Bytes {
                row,
                instance,
                slot,
            },
            Name::Label {
                row,
                instance,
                slot,
            },
        ]
    }

    /// The writes the page gives `entry` in a clean period whose result is made in slot
    /// `n`: who writes, and where, in order.
    fn want(entry: Entry, n: SlotId) -> [Option<(Writer, Name)>; 6] {
        let mut want = [None; 6];
        let mut at = 0;
        let mut put = |by, name| {
            want[at] = Some((by, name));
            at += 1;
        };
        match entry {
            // `edge.md`, "Input": the three copies in order, by H0's kernel.
            Entry::Drain => {
                for copy in CopyId::ALL {
                    put(Writer::Kernel(Hart::H0), Name::Input(copy));
                }
            }
            Entry::FirstLook(seat) => {
                for copy in Hart::ALL {
                    put(Writer::Observer(seat), Name::First { by: seat, copy });
                }
            }

            Entry::Doing(one) => {
                let by = Writer::Kernel(one.hart());
                put(by, Name::Stage(one));
                put(by, Name::StagePeriod(one));
                put(Writer::Step(one), Name::Stage(one));
                for name in slot(Instance::Side(one.side()), n) {
                    put(by, name);
                }
            }
            Entry::SecondLook(seat) => {
                let by = Writer::Observer(seat);
                if let Seat::Member(me) = seat {
                    for name in slot(Instance::Member(me), n) {
                        put(by, name);
                    }
                }
                for copy in Hart::ALL {
                    put(by, Name::Second { by: seat, copy });
                }
            }
            Entry::Vote(hart) => {
                for copy in Hart::ALL {
                    put(Writer::Kernel(hart), Name::Vote { by: hart, copy });
                }
            }
            Entry::Record(hart) => put(Writer::Kernel(hart), Name::Round(hart)),
            // The send writes nothing stored: what it sends goes to the way out.
            Entry::Repair(_) | Entry::Send => {}
        }
        want
    }

    #[test]
    fn clean_periods_from_boot_write_what_the_page_says_entry_by_entry() {
        let mut store = Plain::boot();
        for period in 1..=4_u64 {
            let now = Tick::new(period);
            let n = Round::new(period).slot();
            let period_runs = crate::plain::now(period);
            for entry in schedule() {
                store = store.refusing_after(None);
                assert_eq!(
                    run(&mut store, period_runs, entry),
                    Ok(()),
                    "{period} {entry:?}"
                );
                assert!(store.writes().count() <= 6, "{period} {entry:?}");
                let mut made = [None; 6];
                for (place, write) in made.iter_mut().zip(store.writes()) {
                    *place = Some(write);
                }
                assert_eq!(made, want(entry, n), "{period} {entry:?}");
            }
            for hart in Hart::ALL {
                assert_eq!(
                    store.read(Name::Round(hart)).unwrap(),
                    Round::new(period).encode()
                );
            }
            for instance in Instance::ALL {
                let [bytes, label] = slot(instance, n);
                assert_eq!(
                    store.read(bytes).unwrap(),
                    KernelPart::untyped(Counter::new(period)).encode(),
                    "{period} {instance:?}"
                );
                assert_eq!(
                    store.read(label).unwrap(),
                    Label::For {
                        round: Round::new(period),
                        made: now
                    }
                    .encode(),
                    "{period} {instance:?}"
                );
            }
            for doing in sos_parts::tables::Doing::all() {
                assert_eq!(
                    store.read(Name::StagePeriod(doing)).unwrap(),
                    now.encode(),
                    "{period} {doing:?}"
                );
            }
        }
    }
}
