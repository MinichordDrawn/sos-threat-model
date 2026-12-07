//! The measure's side of the emulator's debug stub (`records/briefs/144`): it holds the
//! machine and lets it go, types the measure's script, and hands each stop to the plain
//! reading, `measure::Reader`. It is the one part of the measure with no test of its own:
//! it is what the stub does, and the runs show it.
//!
//! Before the machine's first instruction it sets one breakpoint at each of the measure's
//! places, as every hart's kernel has its first code page linked, at `KERNEL_AT`: the
//! ordinary trap entry, the wait for the edge and the call that ends the run; and the
//! return of H0's call that writes a line, found in H0's kernel's code as it lies in memory
//! from the start: the instruction after the one `ecall` between `hart_layout::LINE` and
//! `hart_layout::TIMER`, since the number steps before it have no fixed length. It never
//! changes one. Then, until the emulator ends: let go, the machine stops by itself at a
//! breakpoint, the counter is read, every hart whose program counter is at one of the
//! places is a stop, handed to the reading in the harts' order, and stepped one instruction
//! past it with the breakpoint in place. The counter stands still while the machine is
//! held, but a step lets it run a little: what the steps added, in all, is kept and said.
//!
//! The machine's first period is H0's first with an entry. After its `k`th, at the first
//! stop in its last slice, the script's keys for `k` are typed, by `keys`' one function that
//! types, with a fifth of a second for the emulator to take them before the machine goes
//! on. A machine that comes to no place in the time a reply is given, stops where no hart is
//! at a place, comes to a stop the reading cannot place, or has not ended two periods after
//! the last the script types for, fails the run, said.

use super::{Place, Reader, Script, Stop};
use crate::emulator::Emulator;
use crate::failure::Failure;
use crate::keys::Keys;
use crate::qemu::{Halted, Qemu};
use sos_clock::Reading;
use sos_clock::{Clock, Slice};
use sos_kernel::hart_layout::{END, LINE, TIMER, TRAP, WAIT};
use sos_kernel::routine;
use sos_parts::address::KERNEL_AT;
use sos_types::{Hart, Tick};
use std::time::Duration;

/// How long the emulator is given to take what was typed, with the machine held.
const TAKE: Duration = Duration::from_millis(200);

/// The `ecall` instruction, as its four bytes lie in memory.
const ECALL: [u8; 4] = [0x73, 0, 0, 0];

/// The smallest step between two instructions: compressed instructions are two bytes.
const ALIGN: usize = 2;

/// What one run of the measure gives back.
#[derive(Clone, Debug)]
pub struct Measured {
    /// The reading of every stop.
    pub reader: Reader,
    /// The machine's first period: H0's first with an entry.
    pub first: Option<u64>,
    /// How many stops were read.
    pub stops: u64,
    /// How many counts the steps past the breakpoints added, in all.
    pub stepped: u64,
    /// What was typed, after which period of the machine's.
    pub keys: Keys,
    /// Whether the emulator ended by itself, with success.
    pub ended_well: bool,
}

/// Where each place is, as every hart's kernel has it linked: the trap entry, the wait, the
/// end, and the row's, the return of H0's line call, found in H0's kernel's code in `qemu`'s
/// memory.
fn places(qemu: &mut Qemu) -> Result<[(u64, Place); 4], Failure> {
    let linked = |offset: usize| {
        u64::try_from(KERNEL_AT.saturating_add(offset))
            .map_err(|_| Failure::Measure("an address past a word".to_string()))
    };
    let start = routine::start(Hart::H0)
        .and_then(|start| usize::try_from(start).ok())
        .ok_or_else(|| Failure::Measure("no place for H0's kernel's code".to_string()))?;
    let mut line = vec![0; TIMER.saturating_sub(LINE)];
    qemu.read(start.saturating_add(LINE), &mut line)?;
    let calls: Vec<usize> = (0..line.len())
        .step_by(ALIGN)
        .filter(|at| line.get(*at..at.saturating_add(ECALL.len())) == Some(&ECALL[..]))
        .collect();
    let [call] = calls.as_slice() else {
        return Err(Failure::Measure(format!(
            "H0's line call holds {} ecall instructions, not one: {line:02x?}",
            calls.len()
        )));
    };
    let row = LINE.saturating_add(*call).saturating_add(ECALL.len());
    Ok([
        (linked(TRAP)?, Place::Trap),
        (linked(WAIT)?, Place::Wait),
        (linked(END)?, Place::End),
        (linked(row)?, Place::Row),
    ])
}

/// Runs the measure on `qemu`, just started with its machine held before its first
/// instruction, of a kernel built by `clock`, typing `script`, until the emulator ends.
pub fn measure(qemu: &mut Qemu, clock: &Clock, script: Script) -> Result<Measured, Failure> {
    let places = places(qemu)?;
    for (at, _) in places {
        qemu.breakpoint(at)?;
    }
    let last = Slice::every()
        .last()
        .ok_or_else(|| Failure::Measure("a period of no slices".to_string()))?;
    let mut measured = Measured {
        reader: Reader::new(*clock),
        first: None,
        stops: 0,
        stepped: 0,
        keys: Keys::default(),
        ended_well: false,
    };
    let mut next: u64 = 1;
    loop {
        qemu.go_on()?;
        let halted = qemu.halted();
        let ended = measured.reader.ended().is_some();
        match (halted, ended) {
            (Ok(Halted::Stopped), _) => {}
            (Ok(Halted::Ended) | Err(_), true) => break,
            (Ok(Halted::Ended), false) => {
                return Err(Failure::Measure(
                    "the emulator ended before the send that asks the end".to_string(),
                ))
            }
            (Err(failure), false) => return Err(failure),
        }
        let reading = qemu.counter()?;
        let pcs = qemu.pcs()?;
        let mut held: u64 = 0;
        for (hart, pc) in Hart::ALL.into_iter().zip(pcs) {
            let Some((_, place)) = places.iter().find(|(at, _)| *at == pc) else {
                continue;
            };
            let stop = Stop {
                hart,
                place: *place,
                reading,
            };
            measured.reader.take(stop).map_err(|unplaced| {
                Failure::Measure(format!("a stop it cannot place: {unplaced:?}"))
            })?;
            qemu.step(hart)?;
            held = held.saturating_add(1);
        }
        if held == 0 {
            return Err(Failure::Measure(format!(
                "the machine stopped with no hart at a place: {pcs:x?}"
            )));
        }
        measured.stops = measured.stops.saturating_add(held);
        measured.stepped = measured
            .stepped
            .saturating_add(qemu.counter()?.saturating_sub(reading));
        measured.first = measured.first.or(measured.reader.first_period(Hart::H0));
        let Some(first) = measured.first else {
            continue;
        };
        while next <= script.periods() {
            let period = first.saturating_add(next).saturating_sub(1);
            let typed_at = clock
                .start_of(Tick::new(period))
                .saturating_add(clock.start(last));
            if reading < typed_at {
                break;
            }
            let keys = script.after(next);
            if !keys.is_empty() {
                measured.keys.type_after(qemu, period, &keys)?;
                std::thread::sleep(TAKE);
            }
            next = next.saturating_add(1);
        }
        let past = first.saturating_add(script.periods()).saturating_add(1);
        if clock.at(Reading::from_counter(reading)).period.get() > past {
            return Err(Failure::Measure(format!(
                "no end by period {past}, two after the last the script types for"
            )));
        }
    }
    measured.ended_well = qemu.ended_well()?;
    Ok(measured)
}
