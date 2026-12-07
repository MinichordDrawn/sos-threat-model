//! The run held to what was typed (`records/briefs/123`, decided 1 and 2), on a double whose
//! input is changed between the program and the machine: what the program types is handed
//! to a change, and what that gives is what the double's machine is typed. So the machine's
//! copies can hold what the program never typed, or not hold what it did, while every name
//! is still held to the simulator, which is given what the copies held.

use super::*;
use crate::double::Double;
use crate::keys::ByKeys;
use crate::stopped::Seen;
use sos_clock::THIS_BUILD;
use sos_parts::input::END_KEY;
use sos_types::HARTS;
use std::path::Path;

/// A change of what is typed, between the program and the machine.
type Change = fn(&[u8]) -> Vec<u8>;

/// The double, with what the program types changed by `change` before its machine is typed.
struct Typist {
    /// The double.
    double: Double,
    /// The change.
    change: Change,
}

impl Typist {
    /// A double whose first period is 1, typed through `change`.
    fn new(change: Change) -> Typist {
        Typist {
            double: Double::new(1, None),
            change,
        }
    }
}

impl Emulator for Typist {
    fn start(_: &Path) -> Result<Typist, Failure> {
        Err(Failure::Start("a typist is made by hand".to_string()))
    }

    fn go_on(&mut self) -> Result<(), Failure> {
        self.double.go_on()
    }

    fn stop(&mut self) -> Result<(), Failure> {
        self.double.stop()
    }

    fn heard(&mut self, limit: Duration) -> Result<Heard, Failure> {
        self.double.heard(limit)
    }

    fn pass(&mut self, counts: u64) -> Result<(), Failure> {
        self.double.pass(counts)
    }

    fn counter(&mut self) -> Result<u64, Failure> {
        self.double.counter()
    }

    fn harts(&mut self) -> Result<[Seen; HARTS], Failure> {
        self.double.harts()
    }

    fn read(&mut self, at: usize, into: &mut [u8]) -> Result<(), Failure> {
        self.double.read(at, into)
    }

    fn write(&mut self, at: usize, bytes: &[u8]) -> Result<(), Failure> {
        self.double.write(at, bytes)
    }

    fn type_in(&mut self, by: ByKeys, bytes: &[u8]) -> Result<(), Failure> {
        self.double.type_in(by, &(self.change)(bytes))
    }

    fn ended_well(&mut self) -> Result<bool, Failure> {
        self.double.ended_well()
    }

    fn end(&mut self) -> Result<(), Failure> {
        self.double.end()
    }

    fn stopped_for(&self) -> Duration {
        self.double.stopped_for()
    }
}

/// A clean run of six periods on a typist with `change`, typed as `typing` says.
fn typed_through(change: Change, typing: Typing) -> Ran {
    let mut typist = Typist::new(change);
    run(&mut typist, Plan::Clean, 6, &THIS_BUILD, typing).unwrap()
}

/// The differences of `ran`, said.
fn said(ran: &Ran) -> Vec<String> {
    ran.differences.iter().map(ToString::to_string).collect()
}

/// A seed and a run whose first two typings, after periods 1 and 2, are of three bytes or
/// more each, the first two of the first unlike, so that a change of a byte, a byte left out
/// and two bytes swapped each meet the first. Run 3, since the menu's key down was kept out
/// of the draw (`records/briefs/138`): run 1's first two bytes are now alike.
const DRAWN: Typing = Typing::drawn(1_231_206, 3);

/// `records/briefs/119-handback.md`, part 5, the break B18, made on the double: a machine
/// whose drain takes nothing typed sends no end, every name held. With nothing put in, an
/// end by the program is a failure, which says which period's send asked no end and how
/// many of the bytes typed the copies never held (`records/briefs/123`, decided 2).
#[test]
fn a_clean_run_whose_machine_takes_nothing_typed_fails_saying_its_last_period_and_the_bytes_never_held(
) {
    let nothing: Change = |_| Vec::new();
    let ran = typed_through(nothing, Typing::END_ALONE);
    assert_eq!(
        said(&ran),
        [
            "with nothing put in, period 6's send asked no end: the run did not end by the key \
          it typed, and the copies never held 1 of the 1 bytes typed"
        ]
    );
    assert_eq!(ran.read.len(), 6);
    let ran = typed_through(nothing, DRAWN);
    let typed: usize = (1..=4).map(|held| DRAWN.after(held, 6, false).len()).sum();
    assert!(typed > 6, "{typed}");
    assert_eq!(
        said(&ran),
        [format!(
            "with nothing put in, period 6's send asked no end: the run did not end by the key \
             it typed, and the copies never held {typed} of the {typed} bytes typed"
        )]
    );
}

/// What the copies held, joined in the order of the periods, must be the first so many
/// bytes typed (`records/briefs/123`, decided 1): a byte changed, a byte added, a byte left
/// out and two bytes out of order are each a difference of the first period whose copies
/// hold them, and the run ends there.
#[test]
fn copies_that_hold_what_was_not_typed_next_are_a_difference_of_their_period_and_end_the_run() {
    let first = DRAWN.after(1, 6, false);
    assert!(first.len() >= 3, "{first:x?}");
    let changes: [(Change, &str); 4] = [
        (
            |bytes| {
                let mut bytes = bytes.to_vec();
                bytes[0] ^= 0x20;
                bytes
            },
            "changed",
        ),
        (|bytes| [bytes, b"+"].concat(), "added"),
        (
            |bytes| {
                let mut bytes = bytes.to_vec();
                bytes.remove(1);
                bytes
            },
            "left out",
        ),
        (
            |bytes| {
                let mut bytes = bytes.to_vec();
                bytes.swap(0, 1);
                bytes
            },
            "out of order",
        ),
    ];
    for (change, how) in changes {
        let ran = typed_through(change, DRAWN);
        let taken = change(&first);
        assert_eq!(
            said(&ran),
            [format!(
                "in period 2, the copies held {}, which are not the bytes typed next: of the {} \
                 typed, 0 were held before, and the next are {}",
                hex(&taken),
                first.len(),
                hex(&first)
            )],
            "{how}"
        );
        assert_eq!(ran.read.len(), 1, "{how}");
        assert_eq!(ran.end, None, "{how}");
    }
    // The end key turned on its way in: held in period 5, where it is drained.
    let turned: Change = |bytes| bytes.iter().map(|byte| byte ^ 0x20).collect();
    let ran = typed_through(turned, Typing::END_ALONE);
    assert_eq!(
        said(&ran),
        [format!(
            "in period 5, the copies held {:02x}, which are not the bytes typed next: of the 1 \
             typed, 0 were held before, and the next are {END_KEY:02x}",
            END_KEY ^ 0x20
        )]
    );
}

/// Bytes as hex, two digits each, with nothing between.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
