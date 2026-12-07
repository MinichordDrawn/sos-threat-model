//! What the program types into the machine, and after which period: the end key, so that a
//! run of the periods asked ends by it, and before that, with a seed, bytes that are not the
//! end key, so that a run with a fault has input in it, or a script's bytes.
//! `records/briefs/115`, decided 5: the program types, and ends its runs by the end key.
//!
//! The end key typed while the machine is held at the end of a period is drained in the
//! next, taken into that period's round, and asked by the send of the period after, where
//! the menu is shown: from the menu it chooses `exit`. Where a program is shown it shows the
//! menu instead, and a second is needed (`records/briefs/138`, decided 2 and 6). So a run of
//! `n` periods, from the machine's first, has the end key typed alone after its `n - 2`th,
//! and after its `n - 3`th too where the machine's kernel's value, as read after that period,
//! says a program is shown; nothing else after the `n - 3`th, so nothing there can choose a
//! program the last end key would only leave. No run of fewer than [`FEWEST`] periods can be
//! ended by the end key. Before the `n - 3`th, with a seed, after every period at most
//! sixteen bytes are typed, as many as one drain takes, so a drain that is made leaves
//! nothing for the next and the end key is drained where it is typed for. A script types
//! what it says after the periods it names, at most sixteen bytes each, all before the
//! `n - 3`th. Nothing is typed after the last end key. A script's own keys may choose
//! `exit`, `s` and a space from the menu: the run then ends in the period whose send asks
//! the end, before the end key is typed (`run`, `records/briefs/144`, item 4).
//!
//! A typed byte is drawn from every value but four: the end key, 04, typed only where it is
//! put; the emulator's escape, 01, which its input shares with its monitor; the carriage
//! return, 0D, which the runner's way drops (`records/briefs/93-handback.md`, try 3); and the
//! menu's key down, `s`, 73, as the simulator's draw keeps it out: with the mark never moved
//! down from the first choice, a choosing key drawn chooses the machine's program and never
//! `exit`, so no drawn byte sets the end (`records/briefs/138`, part 5 of the hand-back).
//! The draw is `sim`'s small generator, so a seed and a run's number give the same bytes.
//!
//! What is typed is handed to the emulator, and kept, by `keys`' one function that types.

use sos_parts::input::{END_KEY, TYPED};
use sos_parts::menu::DOWN;
use sos_sim::draw;

/// The fewest periods a run can have and end by the end key: the period after which it is
/// typed, the one it is drained in, and the one whose send asks the end.
pub const FEWEST: u64 = 3;

/// The bytes never drawn: the end key, the emulator's escape, the carriage return and the
/// menu's key down.
const NEVER: [u8; 4] = [END_KEY, 0x01, 0x0D, DOWN];

/// What the program types in a run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Typing {
    /// What it types before the end.
    before: Before,
}

/// What a typing types before the end key at a run's end.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Before {
    /// Nothing.
    Nothing,
    /// Bytes drawn by a seed for a run's number.
    Drawn {
        /// The seed.
        seed: u64,
        /// The run's number.
        run: u64,
    },
    /// A script: after which period, and what, in the order of the periods.
    Script(Vec<(u64, Vec<u8>)>),
}

impl Typing {
    /// The end key alone.
    pub const END_ALONE: Typing = Typing {
        before: Before::Nothing,
    };

    /// Bytes drawn by `seed` for the run numbered `run`, and the end key.
    pub const fn drawn(seed: u64, run: u64) -> Typing {
        Typing {
            before: Before::Drawn { seed, run },
        }
    }

    /// `typed`, each the bytes typed after a period counted from 1, and the end key, for a
    /// run of `periods`; none where a period is 0, named twice, or the one three before the
    /// last or later, or where its bytes are none or more than one drain takes.
    pub fn script(mut typed: Vec<(u64, Vec<u8>)>, periods: u64) -> Option<Typing> {
        typed.sort_by_key(|(held, _)| *held);
        let last = periods.checked_sub(3)?;
        let each = typed
            .iter()
            .all(|(held, bytes)| (1..last).contains(held) && (1..=TYPED).contains(&bytes.len()));
        let once = typed
            .windows(2)
            .all(|pair| matches!(pair, [one, two] if one.0 != two.0));
        (each && once).then_some(Typing {
            before: Before::Script(typed),
        })
    }

    /// A script from `words`, each a period, `=` and the bytes typed after it in hex, two
    /// digits a byte, for a run of `periods`; none where a word is not so, or as
    /// [`Typing::script`] refuses.
    pub fn script_of(words: &[&str], periods: u64) -> Option<Typing> {
        let typed = words
            .iter()
            .map(|word| {
                let (held, hex) = word.split_once('=')?;
                Some((held.parse().ok()?, bytes_of_hex(hex)?))
            })
            .collect::<Option<Vec<_>>>()?;
        Typing::script(typed, periods)
    }

    /// What is typed after the `held`th period of a run of `periods`, both counted from 1,
    /// where `shown` says whether the machine's kernel's value, as read after that period,
    /// shows a program: the end key alone after the period two before the last, and after
    /// the one three before it where a program is shown; before that, with a seed, at most
    /// sixteen drawn bytes after every period, or with a script, its bytes; nothing else.
    pub fn after(&self, held: u64, periods: u64, shown: bool) -> Vec<u8> {
        let end_after = periods.saturating_sub(2);
        let leave_after = periods.saturating_sub(3);
        if held == end_after || (held == leave_after && shown) {
            return vec![END_KEY];
        }
        if held >= leave_after {
            return Vec::new();
        }
        match &self.before {
            Before::Nothing => Vec::new(),
            Before::Drawn { seed, run } => drawn(*seed, *run, held),
            Before::Script(typed) => typed
                .iter()
                .find(|(after, _)| *after == held)
                .map_or_else(Vec::new, |(_, bytes)| bytes.clone()),
        }
    }
}

/// The bytes `hex` says, two digits each with nothing between; none where it is not so.
fn bytes_of_hex(hex: &str) -> Option<Vec<u8>> {
    let digits = hex.as_bytes();
    if digits.len().checked_rem(2) != Some(0) {
        return None;
    }
    digits
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok())
        .collect()
}

/// The bytes drawn by `seed` for run `run` after its `held`th period: a count from none to
/// sixteen, and that many bytes of any value but those never drawn.
fn drawn(seed: u64, run: u64, held: u64) -> Vec<u8> {
    let base = run
        .wrapping_mul(1 << 20)
        .wrapping_add(held.wrapping_mul(1 << 8));
    let most = u64::try_from(TYPED).unwrap_or(u64::MAX);
    let count = draw::number(seed, base)
        .checked_rem(most.saturating_add(1))
        .unwrap_or(0);
    let allowed: Vec<u8> = (0..=u8::MAX).filter(|byte| !NEVER.contains(byte)).collect();
    let choices = u64::try_from(allowed.len()).unwrap_or(1);
    (1..=count)
        .filter_map(|n| {
            let at = draw::number(seed, base.wrapping_add(n)).checked_rem(choices)?;
            allowed.get(usize::try_from(at).ok()?).copied()
        })
        .collect()
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    /// Where the menu is shown after the period three before the last, the end key is typed
    /// once, after the period two before the last, and nothing after the period three before
    /// it; with no seed nothing else is typed (`records/briefs/138`, decided 6).
    #[test]
    fn with_the_menu_shown_the_end_key_is_typed_once_after_the_period_two_before_the_last() {
        for periods in [FEWEST, 6, 30] {
            for typing in [Typing::END_ALONE, Typing::drawn(7, 1)] {
                let typed: Vec<Vec<u8>> = (1..=periods)
                    .map(|held| typing.after(held, periods, false))
                    .collect();
                let ends: Vec<u64> = (1..=periods)
                    .filter(|held| typed[usize::try_from(held - 1).unwrap()].contains(&END_KEY))
                    .collect();
                assert_eq!(ends, [periods - 2], "{periods} {typing:?}");
                assert_eq!(typed[usize::try_from(periods - 3).unwrap()], [END_KEY]);
                assert!(typed[usize::try_from(periods - 2).unwrap()..]
                    .iter()
                    .all(Vec::is_empty));
                if periods > FEWEST {
                    assert!(typed[usize::try_from(periods - 4).unwrap()].is_empty());
                }
            }
            assert!((1..=periods)
                .filter(|held| *held != periods - 2)
                .all(|held| Typing::END_ALONE.after(held, periods, false).is_empty()));
        }
    }

    /// Where a program is shown after the period three before the last, the end key is typed
    /// alone after it too, which shows the menu, and again after the period two before the
    /// last, which chooses `exit` there (`records/briefs/138`, decided 6).
    #[test]
    fn with_a_program_shown_the_end_key_is_typed_after_the_periods_three_and_two_before_the_last() {
        for periods in [6, 30] {
            for typing in [Typing::END_ALONE, Typing::drawn(7, 1)] {
                assert_eq!(typing.after(periods - 3, periods, true), [END_KEY]);
                assert_eq!(typing.after(periods - 2, periods, true), [END_KEY]);
                assert!(typing.after(periods - 1, periods, true).is_empty());
                for held in 1..periods - 3 {
                    assert_eq!(
                        typing.after(held, periods, true),
                        typing.after(held, periods, false),
                        "what is shown matters only after the period three before the last"
                    );
                }
            }
        }
    }

    /// A script types its bytes after its periods, before the period three before the last,
    /// and the end as every typing does.
    #[test]
    fn a_script_types_its_bytes_after_its_periods_and_the_end_as_every_typing() {
        let script = Typing::script(vec![(1, b" ".to_vec()), (3, vec![END_KEY])], 10).unwrap();
        assert_eq!(script.after(1, 10, false), b" ");
        assert!(script.after(2, 10, true).is_empty());
        assert_eq!(script.after(3, 10, true), [END_KEY]);
        assert!(script.after(6, 10, false).is_empty());
        assert_eq!(script.after(7, 10, true), [END_KEY]);
        assert_eq!(script.after(8, 10, false), [END_KEY]);
        // Refused: bytes at or after the period three before the last, more than a drain
        // takes, a period twice, none, and a period 0.
        assert!(Typing::script(vec![(7, b"a".to_vec())], 10).is_none());
        assert!(Typing::script(vec![(1, vec![b'a'; TYPED + 1])], 10).is_none());
        assert!(Typing::script(vec![(1, b"a".to_vec()), (1, b"b".to_vec())], 10).is_none());
        assert!(Typing::script(vec![(1, Vec::new())], 10).is_none());
        assert!(Typing::script(vec![(0, b"a".to_vec())], 10).is_none());
    }

    /// A script's words: a period, `=`, and the bytes in hex.
    #[test]
    fn a_script_is_read_from_words_of_a_period_and_hex_bytes() {
        let script = Typing::script_of(&["1=20", "3=616263", "5=04"], 10).unwrap();
        assert_eq!(
            script,
            Typing::script(
                vec![(1, b" ".to_vec()), (3, b"abc".to_vec()), (5, vec![END_KEY])],
                10
            )
            .unwrap()
        );
        assert!(Typing::script_of(&["1=2"], 10).is_none());
        assert!(Typing::script_of(&["1=zz"], 10).is_none());
        assert!(Typing::script_of(&["x=20"], 10).is_none());
        assert!(Typing::script_of(&["120"], 10).is_none());
    }

    /// Drawn bytes are at most sixteen a period, never a byte kept out, the same for the
    /// same seed and run, and other for another run.
    #[test]
    fn drawn_bytes_are_sixteen_at_most_and_never_the_bytes_kept_out() {
        let mut all = 0;
        for run in 0..50 {
            let typing = Typing::drawn(115, run);
            for held in 1..27 {
                let bytes = typing.after(held, 30, false);
                assert!(bytes.len() <= TYPED, "{run} {held}");
                assert!(bytes.iter().all(|byte| !NEVER.contains(byte)), "{bytes:x?}");
                assert_eq!(bytes, Typing::drawn(115, run).after(held, 30, false));
                all += bytes.len();
            }
        }
        assert!(all > 50 * 26 * 4, "{all}");
        let one: Vec<Vec<u8>> = (1..27)
            .map(|h| Typing::drawn(1, 1).after(h, 30, false))
            .collect();
        let two: Vec<Vec<u8>> = (1..27)
            .map(|h| Typing::drawn(1, 2).after(h, 30, false))
            .collect();
        assert_ne!(one, two);
    }

    /// `records/briefs/119-handback.md`, part 5, the break B20: the bytes never drawn are
    /// written out here, not taken from the constant this test is of. The end key 04, the
    /// emulator's escape 01, the carriage return 0D and the menu's key down, `s`, 73
    /// (`records/briefs/138`, part 5 of the hand-back), are never drawn, and every other
    /// byte is.
    #[test]
    fn the_end_key_the_escape_the_carriage_return_and_the_key_down_are_never_drawn_and_all_else_is()
    {
        let kept_out: [u8; 4] = [0x04, 0x01, 0x0D, 0x73];
        let mut drawn = [false; 256];
        for run in 0..200 {
            for held in 1..27 {
                for byte in Typing::drawn(123, run).after(held, 30, false) {
                    drawn[usize::from(byte)] = true;
                }
            }
        }
        for byte in 0..=u8::MAX {
            assert_eq!(
                drawn[usize::from(byte)],
                !kept_out.contains(&byte),
                "{byte:#04x}"
            );
        }
    }
}
