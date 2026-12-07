//! What a run of a system with a program keeps of the program's scope, as plain data: the
//! simulator's note of its own, which is no part of the system. `records/briefs/132`,
//! decided 3: for claim 3 the note gains, for each of the program's gate and vote entries,
//! what it read; for claim 2, every byte the kernel's scope stores at the end of every
//! period; and for the rest, the program's round numbers at the start and end of the record
//! phase, every program's entry run with what it did and wrote, and every byte of the
//! program's scope at the period's end. The kernel's scope's note is the kernel's run's,
//! `note::Note`, kept as the run without a program keeps it.

use crate::note::Run;
use crate::program::ProgramOutcome;
use sos_parts::kernel_part::KERNEL_PART_LEN;
use sos_parts::program::Name;
use sos_types::program::Round;
use sos_types::{Hart, Tick, ANSWER_LEN, HARTS, LABEL_LEN, MEMBERS, OBSERVERS, ROUND_LEN, SLOTS};

/// What the program's doing, its gate, read, by the simulator's own reading before it ran:
/// the step's hart's round for the kernel's scope and its own copies of the kernel's four
/// first answers, from which the kernel's permit is made; and its round for the program and
/// its own copies of the seven answers about the program. And whether the step ran, and
/// whether its result was copied, by what the doing's pieces gave back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GateRead {
    /// The step's hart's round number for the kernel's scope.
    pub kernel_held: [u8; ROUND_LEN],
    /// Its own copies of the kernel's four first answers, in seat order.
    pub kernel_first: [[u8; ANSWER_LEN]; OBSERVERS],
    /// Its round number for the program.
    pub held: [u8; ROUND_LEN],
    /// Its own copies of the program's ring's four first answers, in seat order.
    pub first: [[u8; ANSWER_LEN]; OBSERVERS],
    /// Its own copies of the OS members' three answers about the program, in member order.
    pub about: [[u8; ANSWER_LEN]; MEMBERS],
    /// Whether the step ran.
    pub stepped: bool,
    /// Whether the step's result was copied into the program's value.
    pub copied: bool,
}

/// One slot of the kernel's part as a vote read it: its label's bytes and its value's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShownRead {
    /// The label's bytes.
    pub label: [u8; LABEL_LEN],
    /// The value's bytes.
    pub bytes: [u8; KERNEL_PART_LEN],
}

/// What a hart's vote for the program read, by the simulator's own reading before it ran:
/// its own copies of the kernel's eight answers, of the program's ring's eight and of the OS
/// members' three, and both slots of its own side's instance of the kernel's part, from
/// which what is shown is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VoteRead {
    /// The hart that voted.
    pub hart: Hart,
    /// The kernel's four first answers.
    pub kernel_first: [[u8; ANSWER_LEN]; OBSERVERS],
    /// The kernel's four second answers.
    pub kernel_second: [[u8; ANSWER_LEN]; OBSERVERS],
    /// The program's ring's four first answers.
    pub first: [[u8; ANSWER_LEN]; OBSERVERS],
    /// The OS members' three answers about the program.
    pub about: [[u8; ANSWER_LEN]; MEMBERS],
    /// The program's ring's four second answers.
    pub second: [[u8; ANSWER_LEN]; OBSERVERS],
    /// Its own side's two slots of the kernel's part, in slot order.
    pub slots: [ShownRead; SLOTS],
}

/// What a run keeps of the program's scope in one period.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramNote {
    /// The period.
    pub period: Tick,
    /// The program's four round numbers at the start of the record phase.
    pub record_start: [Round; HARTS],
    /// The program's four round numbers at its end.
    pub record_end: [Round; HARTS],
    /// Every program's entry that ran, whole or not, in the order it ran.
    pub ran: Vec<ProgramOutcome>,
    /// In the fault's period, for a change of the program's stored things landing between
    /// entries, how many of `ran` came before it landed; for one landing inside the doing,
    /// how many came before the doing.
    pub landed_after: Option<usize>,
    /// What each run of the program's doing read, and did.
    pub gates: Vec<GateRead>,
    /// What each hart's vote for the program read.
    pub votes: Vec<VoteRead>,
    /// Every byte of the kernel's scope at the period's end, in the order of its map.
    pub kernel: Vec<u8>,
    /// Every byte of the program's scope at the period's end, in the order of its map.
    pub end: Vec<u8>,
}

impl ProgramNote {
    /// The bytes `name` held at the period's end.
    pub fn at_end(&self, name: Name) -> Option<&[u8]> {
        let place = name.place();
        self.end.get(place.offset()..place.end())
    }

    /// The program's round recorded in this period: the one three or more harts hold at the
    /// end of its record phase when fewer than three held it at the start.
    pub fn recorded(&self) -> Option<Round> {
        let holding = |rounds: &[Round; HARTS], round: Round| {
            rounds.iter().filter(|held| **held == round).count()
        };
        self.record_end.iter().copied().find(|round| {
            holding(&self.record_end, *round) >= 3 && holding(&self.record_start, *round) < 3
        })
    }

    /// The program's four round numbers at the period's end.
    pub fn rounds_at_end(&self) -> Option<[Round; HARTS]> {
        let mut rounds = [Round::ZERO; HARTS];
        for (hart, round) in Hart::ALL.into_iter().zip(rounds.iter_mut()) {
            *round = Round::decode(&self.at_end(Name::Round(hart))?.try_into().ok()?);
        }
        Some(rounds)
    }
}

/// Everything one run of a system with a program gives back: the kernel's scope's run, as
/// the run without a program gives it, and the program's notes, one for each of its periods.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopedRun {
    /// The kernel's scope's run.
    pub kernel: Run,
    /// The program's scope, period by period, as the kernel's.
    pub program: Vec<ProgramNote>,
}
