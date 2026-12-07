//! The machine: memory and the clock, and the one way each entry is run against them.
//! `design.md`, "How it is built and tested"; `protocol.md`, "One period".

use crate::device::Device;
use crate::hand::Hand;
use crate::landing::Landing;
use crate::memory::Memory;
use crate::outcome::{
    Did, Done, Ended, Limit, Looked, LookedAsTold, Outcome, ProgramSendRead, Recorded, Repaired,
    SendRead, Sending, SlotRead, Voted,
};
use crate::program::{Program, ProgramHow, ProgramOutcome, Scopes, StepEnds};
use crate::told::{Leaves, Told};
use crate::writes::{Stop, Telling, Writes};
use crate::{boot, schedule, Entry, Fault};
use sos_parts::kernel_part::KERNEL_PART_LEN;
use sos_parts::map::Name;
use sos_parts::program::{Name as ProgramName, System, ALONE};
use sos_parts::tables::{Row, PARTS};
use sos_period::program::{with_a_program, Call, ProgramEntry, Scoped};
use sos_period::{
    Begins, Copied, Did as PieceDid, Drained, End, Filled, Period, Piece, Ran, Sent, Stepped, OUT,
};
use sos_types::{Hart, Instance, Round, Seat, Side, Third, Tick, LABEL_LEN};

/// The simulated machine: the kernel's scope's memory, cut by the map in `parts`, its clock,
/// and its device, the bytes typed and not yet drained (`edge.md`, "Input"); and, for a
/// system that has one, a program's memory beside it, cut by `parts`' map of a program.
/// There is no other stored state, and the device is none: no look reads it and no repair
/// writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Machine {
    memory: Memory,
    now: Tick,
    device: Device,
    program: Option<Program>,
}

impl Machine {
    /// The machine as `protocol.md` has it at boot, in period 0, with nothing typed: the
    /// kernel's scope alone, the system built today.
    pub fn boot() -> Result<Machine, Fault> {
        Machine::boot_system(ALONE)
    }

    /// The machine of `system` at boot, in period 0, with nothing typed: the kernel's scope
    /// as `protocol.md` has it at boot, and the program beside it, if `system` has one, as
    /// `period` says a program's things are at boot.
    pub fn boot_system(system: System) -> Result<Machine, Fault> {
        Ok(Machine {
            memory: boot::memory()?,
            now: Tick::BOOT,
            device: Device::new(),
            program: system.program().map(Program::boot).transpose()?,
        })
    }

    /// Types `bytes` into the device, after every byte typed before them: what the next
    /// drain takes from, the oldest first.
    pub fn type_in(&mut self, bytes: &[u8]) {
        self.device.type_in(bytes);
    }

    /// The device: the bytes typed and not yet drained.
    pub const fn device(&self) -> &Device {
        &self.device
    }

    /// The period the clock is in.
    pub const fn now(&self) -> Tick {
        self.now
    }

    /// Moves the clock on by one period, and gives the period it is now in. The clock is
    /// the machine's and only this moves it. At its largest count it does not move.
    pub fn tick(&mut self) -> Result<Tick, Fault> {
        let next = self.now.get().checked_add(1).ok_or(Fault::ClockAtEnd)?;
        self.now = Tick::new(next);
        Ok(self.now)
    }

    /// The bytes at `name`'s place, as they are.
    pub fn read(&self, name: Name) -> Option<&[u8]> {
        self.memory.read(name).ok()
    }

    /// Runs `entry` against memory and the clock, making at most `limit` of its writes in
    /// the order the page gives, and gives back what it did.
    pub fn run(&mut self, entry: Entry, limit: Limit) -> Outcome {
        self.go(What::Entry(entry), limit, None, None)
    }

    /// Runs `entry` as [`Machine::run`] does, with `hand` landing right after its count of
    /// the entry's writes. The hand is not one of the entry's writes; the outcome gives it
    /// back apart.
    pub fn run_with_hand(&mut self, entry: Entry, limit: Limit, hand: Hand) -> Outcome {
        self.go(What::Entry(entry), limit, Some(hand), None)
    }

    /// Runs `entry` as [`Machine::run`] does, with `landing` landing in its user piece just
    /// after the comparison lets the piece in, if it does. The landing is not one of the
    /// entry's writes; the outcome gives it back apart.
    pub fn run_landing(&mut self, entry: Entry, limit: Limit, landing: Landing) -> Outcome {
        self.go(What::Entry(entry), limit, None, Some(landing))
    }

    /// Runs a look or a doing as told: the told answers, or the told stage, take the place
    /// of what the rules or the step would give, and every write is still made by the
    /// entry's own writer, in the entry's own order, at most `limit` of them.
    pub fn run_as_told(&mut self, told: &Told, limit: Limit) -> Outcome {
        self.go(What::Told(told), limit, None, None)
    }

    /// Runs a look or a doing as told, as [`Machine::run_as_told`] does, with `hand`
    /// landing right after its count of the entry's writes.
    pub fn run_as_told_with_hand(&mut self, told: &Told, limit: Limit, hand: Hand) -> Outcome {
        self.go(What::Told(told), limit, Some(hand), None)
    }

    /// Runs a look or a doing as told, as [`Machine::run_as_told`] does, with `landing`
    /// landing in its user piece just after the comparison lets the piece in, if it does:
    /// the owner changed while its piece runs, and doing in it what it is told.
    pub fn run_as_told_landing(&mut self, told: &Told, limit: Limit, landing: Landing) -> Outcome {
        self.go(What::Told(told), limit, None, Some(landing))
    }

    /// The one way an entry is run: by the rules or as told, under `limit`, with a hand or
    /// none, and a landing or none. The hand due before any write lands before the entry
    /// reads anything; the landing lands between the comparison that lets its piece in and
    /// the piece. The entry's pieces are `period`'s, run one after another over the
    /// simulator's store, each from memory alone; what each gives back is gathered into
    /// what the entry did.
    fn go(
        &mut self,
        what: What<'_>,
        limit: Limit,
        hand: Option<Hand>,
        landing: Option<Landing>,
    ) -> Outcome {
        let entry = what.entry();
        let mut gathered = Gathered::default();
        // The store is made before anything else, so the limit the outcome keeps is the
        // one the store counted against, given back by it, on every way out of here.
        let telling = what.telling(self.now);
        let period = Period::new(self.now);
        let mut writes = Writes::new(
            &mut self.memory,
            &mut self.device,
            limit,
            hand,
            landing,
            telling,
        );
        let end = match period {
            // The period from the clock. In period 0, boot, no piece is begun: every answer,
            // vote and stage's period holds period 0 at boot, and would read as this
            // period's.
            None => Err(Stop::Fault(Fault::Boot)),
            Some(now) => writes.start().and_then(|()| {
                gathered.notes(writes.memory(), self.program.as_ref(), entry);
                pieces(&mut writes, self.program.as_ref(), now, what, &mut gathered)
            }),
        };
        let did = gathered.did(what);
        let (writes, hand, landed, kept) = writes.finish();
        Outcome {
            entry,
            limit: kept.limit,
            ended: ended(end),
            writes,
            did,
            not_entered: gathered.not_entered,
            hand,
            landed,
            sent: kept.sent,
            leaving: kept.leaving,
            send_read: gathered.send_read,
            #[cfg(test)]
            touched: gathered.touched,
        }
    }

    /// One clean period: moves the clock on by one and runs every entry of the schedule
    /// whole, in order, but none after a send that asks the end (`records/briefs/114`,
    /// decided 2): that send's outcome is the last. For tests and the console; the fault
    /// runs drive entries one by one.
    pub fn clean_period(&mut self) -> Result<Vec<Outcome>, Fault> {
        self.clean_scopes().map(|scopes| scopes.kernel)
    }

    /// One clean period of both scopes: moves the clock on by one and runs every entry
    /// whole, in order, but none after a send that asks the end. For a system alone, the
    /// kernel's schedule as built; for one with a program, `period`'s period with a
    /// program, the program's step calling in the first half of its slice.
    pub fn clean_scopes(&mut self) -> Result<Scopes, Fault> {
        self.tick()?;
        let mut scopes = Scopes::default();
        if self.program.is_none() {
            for entry in schedule() {
                let outcome = self.run(entry, Limit::Whole);
                let asks = outcome.asks_the_end();
                scopes.kernel.push(outcome);
                if asks {
                    break;
                }
            }
            return Ok(scopes);
        }
        for entry in with_a_program() {
            match entry {
                Scoped::Kernel(entry) => {
                    let outcome = self.run(entry, Limit::Whole);
                    let asks = outcome.asks_the_end();
                    scopes.kernel.push(outcome);
                    if asks {
                        break;
                    }
                }
                Scoped::Program(entry) => {
                    let ends = StepEnds::Calls(Call::InFirstHalf);
                    scopes.program.push(self.run_program(entry, ends));
                }
            }
        }
        Ok(scopes)
    }

    /// Runs the program's entry `entry` whole against memory and the clock, its step ending
    /// as `ends` says, and gives back what it did. The kernel's scope's memory is lent to it
    /// to be read alone. A system with no program has no program's entry: `NoProgram`, and
    /// nothing run; in period 0, boot, no piece is begun.
    pub fn run_program(&mut self, entry: ProgramEntry, ends: StepEnds) -> ProgramOutcome {
        self.run_program_how(
            entry,
            ProgramHow {
                ends,
                ..ProgramHow::WHOLE
            },
        )
    }

    /// Runs the program's entry `entry` against memory and the clock as `how` says: at most
    /// its limit of writes, a hand landing after its count of them, a landing in a user piece
    /// just after the comparison lets it in, told what `how` tells, its step ending as `how`
    /// says (`records/briefs/132`, item 1). The kernel's scope's memory is lent to each piece
    /// to be read alone; a landing in an OS member's entry for the program changes the
    /// member's own code or page table, put by the machine between the comparison and the
    /// piece. `NoProgram` for a system with none; in period 0, boot, no piece is begun.
    pub fn run_program_how(&mut self, entry: ProgramEntry, how: ProgramHow) -> ProgramOutcome {
        let Some(program) = self.program.as_mut() else {
            return ProgramOutcome::refused(entry, Fault::NoProgram);
        };
        let Some(now) = Period::new(self.now) else {
            return ProgramOutcome::refused(entry, Fault::Boot);
        };
        crate::program::run(&mut self.memory, program, now, entry, how)
    }

    /// Every stored byte of the kernel's scope, in the order of its map: what the judge of a
    /// system with a program compares between two runs (`records/briefs/132`, decided 3).
    pub fn kernel_bytes(&self) -> Vec<u8> {
        Name::all()
            .flat_map(|name| {
                self.memory
                    .read(name)
                    .map_or(&[][..], |bytes| bytes)
                    .to_vec()
            })
            .collect()
    }

    /// Every stored byte of the program's scope, in the order of its map, or none for a
    /// system with no program.
    pub fn program_bytes(&self) -> Vec<u8> {
        self.program
            .as_ref()
            .map_or_else(Vec::new, |program| program.bytes().to_vec())
    }

    /// The bytes at a program's name's place, as they are, or `None` for a system with no
    /// program.
    pub fn read_program(&self, name: ProgramName) -> Option<&[u8]> {
        self.program.as_ref()?.read(name).ok()
    }

    /// Puts `bytes` at a program's name's place with no check of who writes: the way a
    /// fault, or a person's hand, gets into a program's memory. `NoProgram` for a system
    /// with none.
    pub fn put_by_hand_program(&mut self, name: ProgramName, bytes: &[u8]) -> Result<(), Fault> {
        let program = self.program.as_mut().ok_or(Fault::NoProgram)?;
        program.put(name, bytes).map(|_| ())
    }

    /// Whether the machine's system has a program beside the kernel's scope.
    pub const fn has_a_program(&self) -> bool {
        self.program.is_some()
    }

    /// Puts `bytes` at `name`'s place with no check of who writes. This is the way a fault,
    /// or a person's hand, gets into memory, and the machine itself never uses it. Bytes not
    /// of the place's length are refused and change nothing.
    pub fn put_by_hand(&mut self, name: Name, bytes: &[u8]) -> Result<(), Fault> {
        self.memory.put(name, bytes).map(|_| ())
    }
}

/// What is run: an entry by the rules, or a look or a doing as told.
#[derive(Clone, Copy, Debug)]
enum What<'t> {
    /// An entry, by the rules.
    Entry(Entry),
    /// A look or a doing, as told.
    Told(&'t Told),
}

impl<'t> What<'t> {
    /// The entry this runs.
    const fn entry(&self) -> Entry {
        match *self {
            What::Entry(entry) => entry,
            What::Told(told) => told.entry(),
        }
    }

    /// What the store puts in place of the pieces' writes, in period `now`.
    fn telling(&self, now: Tick) -> Telling<'t> {
        match *self {
            What::Entry(_)
            | What::Told(Told::Doing {
                leaves: Leaves::NotDone,
                ..
            }) => Telling::Nothing,
            What::Told(Told::FirstLook { seat, answers }) => Telling::Answers {
                seat: *seat,
                second: false,
                now,
                answers: *answers,
            },
            What::Told(Told::SecondLook { seat, answers }) => Telling::Answers {
                seat: *seat,
                second: true,
                now,
                answers: *answers,
            },
            What::Told(Told::Doing {
                leaves: Leaves::Stage(bytes),
                ..
            }) => Telling::Stage(bytes),
        }
    }

    /// Whether `piece` is run: every piece but the step of a doing told that its step never
    /// says it is done.
    fn runs(&self, piece: Piece) -> bool {
        let not_done = matches!(
            self,
            What::Told(Told::Doing {
                leaves: Leaves::NotDone,
                ..
            })
        );
        !(not_done && matches!(piece, Piece::Step(_)))
    }
}

/// Runs the pieces of `what`'s entry one after another over `writes`, from the first, each
/// the `Piece::next` of the one before while that one says its entry goes on, gathering
/// what each did, until the entry ends, a user piece is not entered, the step is not run,
/// or a piece is stopped.
///
/// Just before each piece it asks `period::begins` how the piece is begun, of memory as it
/// is then, anew each time, as the kernel asks before it enters a user piece: so a hand
/// landing after the kernel's pieces of an entry is met by the comparison, as a change is
/// on the machine. A user piece not entered is not run, and nothing after it in its entry:
/// the entry ends as the machine ends it, with its hart waiting for the edge. A user piece
/// that is entered has the landing that waits on it land first, before it does anything:
/// a change the comparison let in, as a change landing while the piece runs is on the
/// machine. A step told never to say it is done is entered and not run.
fn pieces(
    writes: &mut Writes<'_>,
    program: Option<&Program>,
    now: Period,
    what: What<'_>,
    gathered: &mut Gathered,
) -> Result<(), Stop> {
    let mut next = Some(what.entry().first_piece());
    while let Some(piece) = next {
        let begun = sos_period::begins(writes, piece)?;
        gathered.begun(piece, begun);
        if begun == Begins::NotEntered {
            return Ok(());
        }
        if begun == Begins::Entered {
            writes.entered(piece)?;
        }
        if !what.runs(piece) {
            return Ok(());
        }
        // The send is run as the kernel runs it, by `run_send`, or in a system with a
        // program `run_send_with` over the program's memory lent to be read: what it gives
        // back is handed to the simulator's keeping in `period`'s one order, each row
        // counted against the entry's limit, and the end asked or not is gathered, read
        // from the end as it comes back (`records/briefs/141`).
        if piece == Piece::Send {
            let sent = run_send(writes, program, now, gathered);
            gathered.piece(PieceDid::Send(sent.is_ok()));
            gathered.sending.end = Some(sent?.send(writes)?.asked());
            return Ok(());
        }
        let ran = run_piece(writes, now, piece, gathered);
        gathered.piece(ran.did);
        next = match ran.end {
            End::GoesOn => piece.next(),
            End::Ends => None,
            End::Stopped(stop) => return Err(stop),
        };
    }
    Ok(())
}

/// Runs `piece` over `writes` in period `now`, by `period`.
#[cfg(not(test))]
fn run_piece(writes: &mut Writes<'_>, now: Period, piece: Piece, _: &mut Gathered) -> Ran<Stop> {
    sos_period::run_piece(writes, now, piece)
}

/// Runs H0's send over `writes` in period `now`, by `period`: the system alone's, or with
/// `program`'s memory beside it to read.
#[cfg(not(test))]
fn run_send(
    writes: &mut Writes<'_>,
    program: Option<&Program>,
    now: Period,
    _: &mut Gathered,
) -> Result<Sent, Stop> {
    send_over(writes, program, now)
}

/// Runs H0's send over `store` in period `now`, by `period`: the system alone's, or with
/// `program`'s memory beside it to read.
fn send_over<S: sos_period::Store<Stop = Stop>>(
    store: &S,
    program: Option<&Program>,
    now: Period,
) -> Result<Sent, Stop> {
    match program {
        None => sos_period::run_send(store, now),
        Some(program) => {
            let reading = crate::program::reading::Reading::new(store, program);
            sos_period::program::run_send_with(&reading, now, program.row())
        }
    }
}

/// Runs H0's send as [`run_send`] does, through a store that notes every name of the
/// kernel's it touches, and gathers what it touched.
#[cfg(test)]
fn run_send(
    writes: &mut Writes<'_>,
    program: Option<&Program>,
    now: Period,
    gathered: &mut Gathered,
) -> Result<Sent, Stop> {
    let noting = crate::touched::Noting::new(writes, Piece::Send);
    let sent = send_over(&noting, program, now);
    gathered.touched.push(noting.touched());
    sent
}

/// Runs `piece` over `writes` in period `now`, by `period`, through a store that notes every
/// name the piece touches, and gathers what it touched: the simulator's tests hold it to
/// the piece's domain's row. The store hands everything on to `writes` as it is.
#[cfg(test)]
fn run_piece(
    writes: &mut Writes<'_>,
    now: Period,
    piece: Piece,
    gathered: &mut Gathered,
) -> Ran<Stop> {
    let mut noting = crate::touched::Noting::new(writes, piece);
    let ran = sos_period::run_piece(&mut noting, now, piece);
    gathered.touched.push(noting.touched());
    ran
}

/// What the pieces of one entry gave back, gathered, and the simulator's own notes.
#[derive(Clone, Debug, Default)]
struct Gathered {
    /// What a drain read of the third copy and what the way in answered.
    drained: Drained,
    /// A look's verdict.
    looked: Looked,
    /// A doing's check and fill.
    filled: Filled,
    /// Whether the doing's step was entered: its check and fill ran to its end saying its
    /// entry goes on, and the comparison just before the step let it in.
    entered: bool,
    /// The user piece not entered, if one was not.
    not_entered: Option<Piece>,
    /// A doing's step.
    stepped: Stepped,
    /// A doing's copy.
    copied: Copied,
    /// A vote, and the eight answers the simulator read for it.
    voted: Voted,
    /// A record's round, and the four votes the simulator read for it.
    recorded: Recorded,
    /// Whether a repair slice's observer may be entered, as its kernel's piece found it.
    repaired: Repaired,
    /// What the send read, as the simulator read it.
    send_read: Option<SendRead>,
    /// What the send gave back to be sent.
    sending: Sending,
    /// What each piece touched, in the order they ran: in the simulator's tests alone.
    #[cfg(test)]
    touched: Vec<crate::touched::Touched>,
}

impl Gathered {
    /// The simulator's own notes, read from memory before the entry's first piece: no part
    /// of the system, and nothing can come between them and the piece. A vote's eight
    /// answers and a record's four votes, each the hart's own copies.
    fn notes(&mut self, memory: &Memory, program: Option<&Program>, entry: Entry) {
        match entry {
            Entry::Vote(hart) => {
                self.voted.first =
                    copies(Seat::ALL.map(|by| memory.read(Name::First { by, copy: hart })));
                self.voted.second =
                    copies(Seat::ALL.map(|by| memory.read(Name::Second { by, copy: hart })));
            }
            Entry::Record(hart) => {
                self.recorded.votes =
                    copies(Hart::ALL.map(|by| memory.read(Name::Vote { by, copy: hart })));
            }
            Entry::Send => self.send_read = send_read(memory, program),
            Entry::Drain
            | Entry::FirstLook(_)
            | Entry::Doing(_)
            | Entry::SecondLook(_)
            | Entry::Repair(_) => {}
        }
    }

    /// Gathers how a piece was begun, before it runs: a step entered, or a user piece not
    /// entered.
    fn begun(&mut self, piece: Piece, begun: Begins) {
        match (piece, begun) {
            (Piece::Step(_), Begins::Entered) => self.entered = true,
            (_, Begins::NotEntered) => self.not_entered = Some(piece),
            (_, Begins::Runs | Begins::Entered) => {}
        }
    }

    /// Gathers what one piece did.
    fn piece(&mut self, did: PieceDid) {
        match did {
            PieceDid::Drain(drained) => self.drained = drained,
            PieceDid::Look(looked) => self.looked = looked,
            PieceDid::CheckAndFill(filled) => self.filled = filled,
            PieceDid::Step(stepped) => self.stepped = stepped,
            PieceDid::Copy(copied) => self.copied = copied,
            PieceDid::Vote(voted) => self.voted.vote = voted.vote,
            PieceDid::Record(recorded) => self.recorded.set = recorded.set,
            PieceDid::Repair(repaired) => self.repaired.entered = repaired.may_enter,
            PieceDid::Send(read) => self.sending.read = read,
            PieceDid::MemberRepair => {}
        }
    }

    /// What the entry `what` ran did, from what its pieces gave back. A look as told that
    /// was not entered answered nothing, and is a look that gave no verdict.
    fn did(&self, what: What<'_>) -> Did {
        match what {
            What::Told(Told::FirstLook { answers, .. } | Told::SecondLook { answers, .. })
                if self.not_entered.is_none() =>
            {
                Did::LookAsTold(LookedAsTold { answers: *answers })
            }
            What::Told(Told::FirstLook { .. } | Told::SecondLook { .. })
            | What::Entry(Entry::FirstLook(_) | Entry::SecondLook(_)) => Did::Look(self.looked),
            What::Entry(Entry::Doing(_)) | What::Told(Told::Doing { .. }) => Did::Doing(Done {
                permit_at_step: self.filled.permit,
                labelled: self.filled.enters,
                entered: self.entered,
                said_done: self.stepped.wrote,
                permit_at_copy: self.copied.permit,
            }),
            What::Entry(Entry::Vote(_)) => Did::Vote(self.voted),
            What::Entry(Entry::Record(_)) => Did::Record(self.recorded),
            What::Entry(Entry::Repair(_)) => Did::Repair(self.repaired),
            What::Entry(Entry::Send) => Did::Send(self.sending),
            What::Entry(Entry::Drain) => Did::Drain(self.drained),
        }
    }
}

/// What H0's send reads, read by the simulator for its own note before the send runs: H0's
/// own copies of the votes, the second answers and the first answers, its round number,
/// and side A's and side B's slot for the round it holds, every part; the menu's names; and
/// what it reads of the system's program, where it has one. `None` where a place cannot be
/// read whole.
fn send_read(memory: &Memory, program: Option<&Program>) -> Option<SendRead> {
    let held: [u8; 8] = memory.read(Name::Round(OUT)).ok()?.try_into().ok()?;
    let slot = Round::decode(&held).slot();
    let side = |side: Side| -> Option<[SlotRead; PARTS]> {
        let instance = Instance::Side(side);
        let mut all = [SlotRead {
            label: [0; LABEL_LEN],
            bytes: [0; KERNEL_PART_LEN],
        }; PARTS];
        let mut rows = Row::all();
        for to in &mut all {
            let row = rows.next()?;
            let label = memory.read(Name::Label {
                row,
                instance,
                slot,
            });
            let bytes = memory.read(Name::Bytes {
                row,
                instance,
                slot,
            });
            *to = SlotRead {
                label: label.ok()?.try_into().ok()?,
                bytes: bytes.ok()?.try_into().ok()?,
            };
        }
        Some(all)
    };
    Some(SendRead {
        votes: copies(Hart::ALL.map(|by| memory.read(Name::Vote { by, copy: OUT })))?,
        seconds: copies(Seat::ALL.map(|by| memory.read(Name::Second { by, copy: OUT })))?,
        held,
        first: copies(Seat::ALL.map(|by| memory.read(Name::First { by, copy: OUT })))?,
        sides: [side(Side::A)?, side(Side::B)?],
        names: program
            .map_or(ALONE, |program| System::with(program.row()))
            .names(),
        program: match program {
            None => None,
            Some(program) => Some(program_send_read(program)?),
        },
    })
}

/// What H0's send reads of `program`, read by the simulator for its own note: H0's round
/// number for it, its copies of the ring's first answers and of the OS members' answers
/// about it, and the slot for that round. `None` where a place cannot be read whole.
fn program_send_read(program: &Program) -> Option<ProgramSendRead> {
    let read = |name| program.read(name).ok();
    let held: [u8; 8] = read(ProgramName::Round(OUT))?.try_into().ok()?;
    let slot = sos_types::program::Round::decode(&held).slot();
    Some(ProgramSendRead {
        held,
        first: copies(Seat::ALL.map(|by| program.read(ProgramName::First { by, copy: OUT })))?,
        about: copies(Third::ALL.map(|by| program.read(ProgramName::About { by, copy: OUT })))?,
        label: read(ProgramName::Label(slot))?.try_into().ok()?,
        bytes: read(ProgramName::Bytes(slot))?.try_into().ok()?,
        changed: read(ProgramName::Changed(slot))?.try_into().ok()?,
    })
}

/// Copies of fixed length read by name, as an array, or `None` if any is not its length.
fn copies<const L: usize, const N: usize>(read: [Result<&[u8], Fault>; N]) -> Option<[[u8; L]; N]> {
    let mut all = [[0; L]; N];
    for (to, from) in all.iter_mut().zip(read) {
        *to = from.ok()?.try_into().ok()?;
    }
    Some(all)
}

/// How an entry ended, from where it stopped.
fn ended(end: Result<(), Stop>) -> Ended {
    match end {
        Ok(()) => Ended::Whole,
        Err(Stop::Limit) => Ended::AtLimit,
        Err(Stop::Fault(fault)) => Ended::Fault(fault),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_moves_on_by_one_period_at_a_time() {
        let mut machine = Machine::boot().unwrap();
        for period in 1..=5 {
            assert_eq!(machine.tick(), Ok(Tick::new(period)));
            assert_eq!(machine.now(), Tick::new(period));
        }
    }

    #[test]
    fn the_clock_at_its_largest_count_does_not_move() {
        let mut machine = Machine::boot().unwrap();
        machine.now = Tick::new(u64::MAX);
        assert_eq!(machine.tick(), Err(Fault::ClockAtEnd));
        assert_eq!(machine.now(), Tick::new(u64::MAX));
    }

    /// `records/briefs/114`, decided 2: the end key typed before period 1 is taken into round
    /// 1, and period 2's send asks the end; a clean period runs no entry after it.
    #[test]
    fn a_clean_period_runs_no_entry_after_a_send_that_asks_the_end() {
        let mut machine = Machine::boot().unwrap();
        machine.type_in(&[sos_parts::input::END_KEY]);
        let first = machine.clean_period().unwrap();
        assert_eq!(first.len(), schedule().len());
        let second = machine.clean_period().unwrap();
        let last = second.last().unwrap();
        assert_eq!(last.entry, Entry::Send);
        assert!(matches!(
            last.did,
            Did::Send(sending) if sending.end == Some(true)
        ));
        let send = schedule().iter().position(|entry| *entry == Entry::Send);
        assert_eq!(Some(second.len() - 1), send);
    }

    #[test]
    fn no_entry_run_in_period_0_begins_a_piece() {
        let mut machine = Machine::boot().unwrap();
        let before = machine.clone();
        for entry in schedule() {
            let outcome = machine.run(entry, Limit::Whole);
            assert_eq!(outcome.ended, Ended::Fault(Fault::Boot), "{entry:?}");
            assert!(outcome.writes.is_empty(), "{entry:?}");
            assert_eq!(machine, before, "{entry:?}");
        }
    }
}
