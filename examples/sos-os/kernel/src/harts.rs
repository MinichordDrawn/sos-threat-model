//! Which of the machine's harts carries each hart of the design: data, said once.
//! `harts.md`, "The harts": four harts of the machine carry H0, H1, H2 and H3, and which
//! carries which is written once, because machines number their harts differently.
//!
//! The firmware hands a hart its number as the machine gives it, a [`Number`], and is asked
//! to start a hart by that number. [`Carriers`] turns a number into the [`Hart`] it carries
//! and back, from the data alone, and [`CARRIERS`] is the data for the machine the kernel is
//! built for. A number the data does not hold is no hart's: [`Carriers::hart`] gives `None`
//! for it, and the hart that was handed it stops. No two harts are carried by one number:
//! [`Carriers::of`] makes none that would be, and the build fails if [`CARRIERS`] has two
//! the same.

use sos_types::{Hart, HARTS};

/// A hart's number as the machine and its firmware give it: what the firmware hands a hart
/// it starts in `a0`, and what it is asked to start a hart by. It is not a [`Hart`]: which
/// hart of the design a number carries is [`Carriers`]' to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Number(pub u64);

/// Which of the machine's harts carries each hart of the design: one number for each, in
/// the order of [`Hart::ALL`], no two the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Carriers {
    numbers: [Number; HARTS],
}

impl Carriers {
    /// The carriers of H0 to H3, in that order, by their numbers, or `None` if two of the
    /// numbers are the same, so that one number would carry two harts.
    pub const fn of(numbers: [u64; HARTS]) -> Option<Carriers> {
        let [h0, h1, h2, h3] = numbers;
        let carriers = Carriers {
            numbers: [Number(h0), Number(h1), Number(h2), Number(h3)],
        };
        if carriers.apart() {
            Some(carriers)
        } else {
            None
        }
    }

    /// Whether no two harts are carried by one number.
    const fn apart(&self) -> bool {
        let [Number(h0), Number(h1), Number(h2), Number(h3)] = self.numbers;
        h0 != h1 && h0 != h2 && h0 != h3 && h1 != h2 && h1 != h3 && h2 != h3
    }

    /// The number of the machine's hart that carries `hart`.
    pub const fn number(&self, hart: Hart) -> Number {
        *hart.pick(&self.numbers)
    }

    /// The hart that the machine's hart `number` carries, or `None` if the data holds no
    /// such number.
    pub fn hart(&self, number: Number) -> Option<Hart> {
        Hart::ALL
            .into_iter()
            .find(|hart| self.number(*hart) == number)
    }

    /// Every hart but `hart`, in the order of [`Hart::ALL`]: the three the hart that boots
    /// asks the firmware to start.
    pub fn others(&self, hart: Hart) -> impl Iterator<Item = Hart> {
        Hart::ALL.into_iter().filter(move |other| *other != hart)
    }
}

/// The carriers on the machine the kernel is built for, QEMU's `virt` machine: its harts 0
/// to 3 carry H0 to H3. The runner in `.cargo/config.toml` gives it four harts, which a
/// test holds to the data: as many as there are harts of the design, each number below it.
pub const CARRIERS: Carriers = Carriers {
    numbers: [Number(0), Number(1), Number(2), Number(3)],
};

// No two harts of the data share a number: data with two the same fails the build here.
const _: () = assert!(
    CARRIERS.apart(),
    "two harts of the design are carried by one hart of the machine"
);

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    #[test]
    fn on_the_emulator_the_machine_s_harts_0_to_3_carry_h0_to_h3() {
        for (number, hart) in [(0, Hart::H0), (1, Hart::H1), (2, Hart::H2), (3, Hart::H3)] {
            assert_eq!(CARRIERS.hart(Number(number)), Some(hart));
            assert_eq!(CARRIERS.number(hart), Number(number));
        }
    }

    #[test]
    fn a_number_the_data_does_not_hold_is_no_hart_s() {
        for number in [4, 5, 7, 255, u64::MAX] {
            assert_eq!(CARRIERS.hart(Number(number)), None, "{number}");
        }
    }

    #[test]
    fn a_hart_s_number_turns_back_into_that_hart_for_any_data() {
        for numbers in [
            [0, 1, 2, 3],
            [1, 2, 3, 4],
            [3, 2, 1, 0],
            [9, 0, 7, u64::MAX],
        ] {
            let carriers = Carriers::of(numbers).unwrap();
            for hart in Hart::ALL {
                assert_eq!(carriers.number(hart), Number(numbers[hart.index()]));
                assert_eq!(carriers.hart(carriers.number(hart)), Some(hart));
            }
        }
    }

    #[test]
    fn a_board_whose_first_hart_cannot_run_a_kernel_says_so_in_its_data() {
        let board = Carriers::of([1, 2, 3, 4]).unwrap();
        assert_eq!(board.hart(Number(0)), None);
        assert_eq!(board.hart(Number(1)), Some(Hart::H0));
        assert_eq!(board.hart(Number(4)), Some(Hart::H3));
    }

    #[test]
    fn no_two_harts_are_carried_by_one_number() {
        for at in 0..HARTS {
            for again in 0..HARTS {
                if at == again {
                    continue;
                }
                let mut numbers = [10, 11, 12, 13];
                numbers[again] = numbers[at];
                assert_eq!(Carriers::of(numbers), None, "{numbers:?}");
            }
        }
    }

    /// The workspace's Cargo settings, where the runner gives the emulator its harts.
    const CONFIG: &str = include_str!("../../.cargo/config.toml");

    /// How many harts the runner gives the emulator: the number after the `-smp` of its one
    /// line. `None` if there is not one runner with one `-smp`, or the word is not a number.
    fn runner_harts(config: &str) -> Option<u64> {
        let mut runners = config
            .lines()
            .filter(|line| line.trim_start().starts_with("runner"));
        let runner = runners.next()?;
        let smp = |word: &&str| *word == "-smp";
        if runners.next().is_some() || runner.split_whitespace().filter(smp).count() != 1 {
            return None;
        }
        let mut words = runner.split_whitespace().skip_while(|word| !smp(word));
        words.nth(1)?.parse::<u64>().ok()
    }

    #[test]
    fn the_runner_gives_the_machine_the_harts_the_data_names_and_no_more() {
        let harts = runner_harts(CONFIG).unwrap();
        assert_eq!(harts, u64::try_from(HARTS).unwrap());
        // On the emulator the machine's harts are numbered from 0, so each number the data
        // holds must be below how many it has.
        for hart in Hart::ALL {
            let Number(number) = CARRIERS.number(hart);
            assert!(number < harts, "{hart:?}: {number}");
        }
    }

    #[test]
    fn the_runner_s_harts_are_read_from_its_one_smp_alone() {
        assert_eq!(
            runner_harts("runner = \"emulator -smp 3 -kernel\""),
            Some(3)
        );
        for config in [
            "",
            "runner = \"emulator -kernel\"",
            "runner = \"emulator -smp 4 -smp 4\"",
            "runner = \"emulator -smp four\"",
            "runner = \"emulator -smp\"",
            "runner = \"emulator -smp 4\"\nrunner = \"emulator -smp 4\"",
        ] {
            assert_eq!(runner_harts(config), None, "{config}");
        }
    }

    #[test]
    fn the_others_are_the_three_harts_but_the_one_named_in_order() {
        for hart in Hart::ALL {
            let mut others = [None; HARTS];
            for (place, other) in CARRIERS.others(hart).enumerate() {
                others[place] = Some(other);
            }
            let want: [Option<Hart>; HARTS] = {
                let mut want = [None; HARTS];
                let mut place = 0;
                for other in Hart::ALL {
                    if other != hart {
                        want[place] = Some(other);
                        place += 1;
                    }
                }
                want
            };
            assert_eq!(others, want);
            assert_eq!(CARRIERS.others(hart).count(), HARTS - 1);
            assert!(CARRIERS.others(hart).all(|other| other != hart));
        }
    }
}
