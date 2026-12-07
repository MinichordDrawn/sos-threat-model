//! Every single fault of a system with a program, kind by kind, as a list that gives its
//! fault at any index without walking the list and says how many it holds without running
//! any. `records/briefs/132`, decided 5 and 6, and item 4.
//!
//! The kernel's scope's kinds are the lists as built, `kinds::List`, each fault landing where
//! it lands now, with the program beside it: `stored`, `wrong-step`, `wrong-coordinator`,
//! `wrong-member`, `ends-early` and `kernel`. The kinds of the program's things are the
//! brief's: `program-stored`, a byte between entries; `program-label`, a label between
//! entries, and `program-stage`, a byte of the stage at a place inside the doing, each of
//! them a kind of its own so that it is run whole and not met only now and then among the
//! stored bytes (`records/briefs/136`, item 2); `program-step-code`, a byte of the step's
//! code or page table between the fill and the step's entry, held to claim 5; and
//! `program-wrong-step`, `program-wrong-observer`, `program-wrong-about`,
//! `program-ends-early`; and `slow` and `stops`, a hart slow for a
//! period and a hart that stops in a period with a program, with the program's entries among
//! the hart's entries, which take the place of the kernel's two. As the kernel's lists, a
//! list is a run of segments, each a product of choices read from the index as digits, or a
//! short table.
//!
//! The lists are worked out from the clean run the counter's runs make, a choosing key
//! typed first in period 1: the counter is shown from round 1, so in the fault's period
//! after no clean period it is not shown, and its doing neither fills nor steps
//! (`records/briefs/138`, decided 5 and 8). A fault that lands in the step, or in the
//! doing past its fill, is made only after one clean period or two, [`SHOWN_CLEANS`].

use super::one::{AboutBefore, ProgramWhat, ScopedCode, ScopedFault, ScopedStopAt, StepLeave};
use super::place::{hart_of, phase_of, ScopedBetween, ScopedPlace, ScopedWithin};
use super::trial::{clean_writes, state_at};
use crate::kinds::{FaultKind, List};
use crate::one::{Before, Clean, Cut, Lie, Look};
use crate::program::{ProgramByte, ProgramChange, ProgramEntry, ProgramLabel, Scoped};
use crate::{Entry, Fault, Machine, Phase};
use core::num::NonZeroU8;
use sos_parts::fixed::Kind;
use sos_parts::map::FIXED_LEN;
use sos_parts::program::{Fixed, Name, Piece};
use sos_types::program::{Label, Round};
use sos_types::{Hart, Seat, SlotId, Third, Tick, HARTS, ROUND_LEN};
use std::collections::HashMap;
use std::sync::Arc;

/// A kind of single fault of a system with a program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopedKind {
    /// A kind of the kernel's scope's, as built.
    Kernel(FaultKind),
    /// A byte of a stored thing of the program's changed, between entries: any but a label.
    ProgramStored,
    /// A label of the program's value set to another label, between entries.
    ProgramLabel,
    /// A byte of the program's stage or of its period changed at a place inside its doing.
    ProgramStage,
    /// A byte of the step's code or page table changed inside the doing, between the fill
    /// and the step's entry.
    ProgramStepCode,
    /// The program's step doing wrong.
    ProgramWrongStep,
    /// An observer of the program's ring doing wrong.
    ProgramWrongObserver,
    /// An OS member doing wrong in its entry for the program.
    ProgramWrongAbout,
    /// An entry of the program's that ends early.
    ProgramEndsEarly,
    /// A hart slow for a period with a program.
    Slow,
    /// A hart that stops in a period with a program.
    Stops,
}

impl ScopedKind {
    /// Every kind: the kernel's six that keep their lists, then the program's ten.
    pub const ALL: [ScopedKind; 16] = [
        ScopedKind::Kernel(FaultKind::Stored),
        ScopedKind::Kernel(FaultKind::WrongStep),
        ScopedKind::Kernel(FaultKind::WrongCoordinator),
        ScopedKind::Kernel(FaultKind::WrongMember),
        ScopedKind::Kernel(FaultKind::EndsEarly),
        ScopedKind::Kernel(FaultKind::Kernel),
        ScopedKind::ProgramStored,
        ScopedKind::ProgramLabel,
        ScopedKind::ProgramStage,
        ScopedKind::ProgramStepCode,
        ScopedKind::ProgramWrongStep,
        ScopedKind::ProgramWrongObserver,
        ScopedKind::ProgramWrongAbout,
        ScopedKind::ProgramEndsEarly,
        ScopedKind::Slow,
        ScopedKind::Stops,
    ];

    /// Its name, as the program takes it.
    pub const fn name(self) -> &'static str {
        match self {
            ScopedKind::Kernel(kind) => kind.name(),
            ScopedKind::ProgramStored => "program-stored",
            ScopedKind::ProgramLabel => "program-label",
            ScopedKind::ProgramStage => "program-stage",
            ScopedKind::ProgramStepCode => "program-step-code",
            ScopedKind::ProgramWrongStep => "program-wrong-step",
            ScopedKind::ProgramWrongObserver => "program-wrong-observer",
            ScopedKind::ProgramWrongAbout => "program-wrong-about",
            ScopedKind::ProgramEndsEarly => "program-ends-early",
            ScopedKind::Slow => "slow",
            ScopedKind::Stops => "stops",
        }
    }

    /// Whether the kind is run whole however long it takes: a label of the program's value,
    /// its stage inside the doing and the step's code there, each so few among the stored
    /// changes that a draw met a handful (`records/briefs/136`, item 2). Every other kind is
    /// run whole where it fits the time a kind is given, and drawn from where it does not.
    pub const fn always_whole(self) -> bool {
        matches!(
            self,
            ScopedKind::ProgramLabel | ScopedKind::ProgramStage | ScopedKind::ProgramStepCode
        )
    }

    /// The kind of this name, if any.
    pub fn named(name: &str) -> Option<ScopedKind> {
        ScopedKind::ALL.into_iter().find(|kind| kind.name() == name)
    }
}

/// How many other values a byte has.
const OTHER_VALUES: u64 = 255;

/// The clean counts after which the counter is shown in the fault's period: chosen in
/// period 1, it is shown from round 1, and so from period 2.
pub const SHOWN_CLEANS: [Clean; 2] = [Clean::One, Clean::Two];

/// How many of them.
const SHOWN: u64 = 2;

/// How many ways a piece doing wrong answers: four lies to each of four harts.
const ANSWERS: u64 = 256;

/// How many ways the step does wrong, looks an observer does wrong in, sets of the ring's
/// other looks run before its own, and sets of the other two members' entries.
const LEAVES: u64 = 4;
const LOOKS: u64 = 2;
const BEFORES: u64 = 8;
const ABOUT_BEFORES: u64 = 4;

/// How many observers of the program's ring, and OS members.
const SEATS: u64 = 4;
const MEMBERS: u64 = 3;

/// How a segment's faults are read from an index below its count.
#[derive(Debug)]
enum Reader {
    /// Each byte of `bytes`, set to each other value, landing at `at`.
    Bytes {
        clean: Clean,
        at: ScopedPlace,
        bytes: Arc<Vec<(Name, usize)>>,
    },
    /// The faults themselves.
    Table(Vec<ScopedFault>),
    /// The step doing wrong: clean, code, what it leaves.
    WrongStep,
    /// An observer doing wrong: clean, seat, code, look, answers, the other looks before.
    WrongObserver,
    /// An OS member doing wrong: clean, member, code, answers, the other entries before.
    WrongAbout,
    /// A slow hart after `clean` clean periods: for each of its entries, every way it may
    /// run; all whole, the last index of the product, is no fault and left out.
    Slow {
        clean: Clean,
        hart: Hart,
        entries: Vec<(Scoped, Vec<Cut>)>,
    },
}

/// A part of a list: how many it holds and how to read them.
#[derive(Debug)]
struct Segment {
    count: u64,
    reader: Reader,
}

/// What a list reads its faults from.
#[derive(Debug)]
enum Faults {
    /// A kernel's kind's list, as built.
    Kernel(List),
    /// The program's kinds' segments, each with its first index.
    Segments(Vec<(u64, Segment)>),
}

/// The list of every fault of one kind of a system with a program.
#[derive(Debug)]
pub struct ScopedList {
    kind: ScopedKind,
    faults: Faults,
    count: u64,
}

impl ScopedList {
    /// The list of `kind`. Its tables are worked out from the maps and the clean run of a
    /// system with the counter, and no fault is run.
    pub fn new(kind: ScopedKind) -> Result<ScopedList, Fault> {
        let product = |radix: &[u64]| {
            radix
                .iter()
                .try_fold(1_u64, |all, one| all.checked_mul(*one))
                .ok_or(Fault::Count)
        };
        let one = |count: u64, reader: Reader| vec![Segment { count, reader }];
        let code = code_ways().ok_or(Fault::Count)?;
        let segments = match kind {
            ScopedKind::Kernel(kind) => {
                let list = List::new(kind)?;
                let count = list.count();
                return Ok(ScopedList {
                    kind: ScopedKind::Kernel(kind),
                    faults: Faults::Kernel(list),
                    count,
                });
            }
            ScopedKind::ProgramStored => stored()?,
            ScopedKind::ProgramLabel => table(labels()?),
            // The stage at both places inside the doing, the fill's end and the step's; the
            // step's code and page table at the first alone, between the fill and the step's
            // entry, the one place inside the doing before a piece is entered.
            ScopedKind::ProgramStage => within(stage_bytes(), &ScopedWithin::ALL)?,
            ScopedKind::ProgramStepCode => {
                within(step_code_bytes(), &[ScopedWithin::StageBeforeStep])?
            }
            ScopedKind::ProgramWrongStep => {
                one(product(&[SHOWN, code, LEAVES])?, Reader::WrongStep)
            }
            ScopedKind::ProgramWrongObserver => one(
                product(&[3, SEATS, code, LOOKS, ANSWERS, BEFORES])?,
                Reader::WrongObserver,
            ),
            ScopedKind::ProgramWrongAbout => one(
                product(&[3, MEMBERS, code, ANSWERS, ABOUT_BEFORES])?,
                Reader::WrongAbout,
            ),
            ScopedKind::ProgramEndsEarly => table(ends_early()?),
            ScopedKind::Slow => slow()?,
            ScopedKind::Stops => table(stops()?),
        };
        let mut starts = Vec::new();
        let mut count: u64 = 0;
        for segment in segments {
            let next = count.checked_add(segment.count).ok_or(Fault::Count)?;
            starts.push((count, segment));
            count = next;
        }
        Ok(ScopedList {
            kind,
            faults: Faults::Segments(starts),
            count,
        })
    }

    /// Its kind.
    pub const fn kind(&self) -> ScopedKind {
        self.kind
    }

    /// How many faults it holds.
    pub const fn count(&self) -> u64 {
        self.count
    }

    /// The fault at `index`, or `None` at or past the count.
    pub fn get(&self, index: u64) -> Option<ScopedFault> {
        let segments = match &self.faults {
            Faults::Kernel(list) => return list.get(index).map(ScopedFault::Kernel),
            Faults::Segments(segments) => segments,
        };
        let at = segments
            .partition_point(|(start, _)| *start <= index)
            .checked_sub(1)?;
        let (start, segment) = segments.get(at)?;
        let within = index.checked_sub(*start)?;
        (within < segment.count)
            .then(|| read(&segment.reader, within))
            .flatten()
    }
}

/// The segment of one table.
fn table(faults: Vec<ScopedFault>) -> Vec<Segment> {
    let count = u64::try_from(faults.len()).unwrap_or(0);
    vec![Segment {
        count,
        reader: Reader::Table(faults),
    }]
}

/// The place of every byte of every stored thing of the program, by name: each name's bytes
/// but a label's, which is changed as a label (`records/briefs/132`, item 1).
pub fn program_bytes() -> Vec<(Name, usize)> {
    Name::all()
        .filter(|name| !matches!(name, Name::Label(_)))
        .flat_map(|name| (0..name.place().length()).map(move |at| (name, at)))
        .collect()
}

/// The bytes of the stage a place inside the program's doing changes: its head, its body
/// and its period.
fn stage_bytes() -> Vec<(Name, usize)> {
    [Name::StagePeriod, Name::Head, Name::Body]
        .into_iter()
        .flat_map(|name| (0..name.place().length()).map(move |at| (name, at)))
        .collect()
}

/// What the program's labels and round numbers at a place between entries of a clean
/// period depend on: whether the program's doing has copied its result, and which harts'
/// records for the program have run. Nothing else of a clean period writes them.
type LabelState = (bool, [bool; HARTS]);

/// The state of the program's labels and round numbers at `place`.
fn label_state(place: ScopedBetween) -> LabelState {
    let doing = Scoped::Program(ProgramEntry::Doing);
    let copied = place.phase() > Phase::Work || place.has_run(doing);
    let records = Hart::ALL.map(|hart| {
        place.phase() > Phase::Record || place.has_run(Scoped::Program(ProgramEntry::Record(hart)))
    });
    (copied, records)
}

/// A place of the state `state`, where the fewest entries have run: it stands for every
/// place of that state.
fn standing_for((copied, records): LabelState) -> Option<ScopedBetween> {
    let ran: Vec<Scoped> = Hart::ALL
        .into_iter()
        .zip(records)
        .filter(|(_, ran)| *ran)
        .map(|(hart, _)| Scoped::Program(ProgramEntry::Record(hart)))
        .collect();
    if !ran.is_empty() {
        ScopedBetween::new(Phase::Record, &ran)
    } else if copied {
        Some(ScopedBetween::edge(Phase::SecondLook))
    } else {
        Some(ScopedBetween::edge(Phase::FirstLook))
    }
}

/// The bytes of the step's code and its page table: what the step-code kind changes between
/// the fill and the step's entry.
fn step_code_bytes() -> Vec<(Name, usize)> {
    Fixed::all()
        .filter(|fixed| fixed.piece() == Piece::Step)
        .map(Name::Fixed)
        .flat_map(|name| (0..name.place().length()).map(move |at| (name, at)))
        .collect()
}

/// How many faults a segment of `bytes`, each set to each other value, holds.
fn per(bytes: &[(Name, usize)]) -> Result<u64, Fault> {
    u64::try_from(bytes.len())
        .ok()
        .and_then(|count| count.checked_mul(OTHER_VALUES))
        .ok_or(Fault::Count)
}

/// The stored kind's segments: every byte but a label's at every place between entries.
fn stored() -> Result<Vec<Segment>, Fault> {
    let bytes = Arc::new(program_bytes());
    let mut segments = Vec::new();
    for clean in Clean::ALL {
        for at in ScopedBetween::all() {
            segments.push(Segment {
                count: per(&bytes)?,
                reader: Reader::Bytes {
                    clean,
                    at: ScopedPlace::Between(at),
                    bytes: Arc::clone(&bytes),
                },
            });
        }
    }
    Ok(segments)
}

/// The label kind's faults: every label of the value's two slots, as the page says of a
/// label, at every place between entries.
fn labels() -> Result<Vec<ScopedFault>, Fault> {
    let mut labels = Vec::new();
    for clean in Clean::ALL {
        let mut held: HashMap<LabelState, Vec<(SlotId, Label)>> = HashMap::new();
        for at in ScopedBetween::all() {
            let state = label_state(at);
            if let std::collections::hash_map::Entry::Vacant(vacant) = held.entry(state) {
                let place = standing_for(state).ok_or(Fault::Count)?;
                let machine = state_at(clean, ScopedPlace::Between(place))?;
                vacant.insert(labels_at(&machine, clean)?);
            }
            for (slot, label) in held.get(&state).into_iter().flatten() {
                labels.push(ScopedFault::Program {
                    clean,
                    what: ProgramWhat::Stored {
                        change: ProgramChange::Label(ProgramLabel::new(*slot, *label)),
                        at: ScopedPlace::Between(at),
                    },
                });
            }
        }
    }
    Ok(labels)
}

/// The segments of `bytes` changed at each of `places` inside the doing, past its fill, for
/// each clean count after which the counter is shown in the fault's period.
fn within(bytes: Vec<(Name, usize)>, places: &[ScopedWithin]) -> Result<Vec<Segment>, Fault> {
    let bytes = Arc::new(bytes);
    let mut segments = Vec::new();
    for clean in SHOWN_CLEANS {
        for within in places {
            segments.push(Segment {
                count: per(&bytes)?,
                reader: Reader::Bytes {
                    clean,
                    at: ScopedPlace::Within(*within),
                    bytes: Arc::clone(&bytes),
                },
            });
        }
    }
    Ok(segments)
}

/// The labels a label of the program's value is set to where a fault lands on `machine`
/// after `clean` clean periods, as the page says of a label: `Empty`, and each label made of
/// the round before the harts' round for the program, that round or the one after, with
/// period 0, the period before the fault's or the fault's; the one it holds left out, and a
/// round below 0. The harts' round is the one three or more hold; where two hold one and two
/// the next, each round any hart holds is taken.
fn labels_at(machine: &Machine, clean: Clean) -> Result<Vec<(SlotId, Label)>, Fault> {
    let held = Hart::ALL
        .into_iter()
        .map(|hart| {
            let bytes = machine
                .read_program(Name::Round(hart))
                .ok_or(Fault::NoProgram)?;
            let word = <[u8; ROUND_LEN]>::try_from(bytes).map_err(|_| Fault::Count)?;
            Ok(Round::decode(&word).get())
        })
        .collect::<Result<Vec<u64>, Fault>>()?;
    let most: Vec<u64> = held
        .iter()
        .copied()
        .filter(|round| held.iter().filter(|other| *other == round).count() >= 3)
        .collect();
    let bases = if most.is_empty() { held } else { most };
    let mut rounds: Vec<u64> = bases
        .iter()
        .flat_map(|base| [base.checked_sub(1), Some(*base), base.checked_add(1)])
        .flatten()
        .collect();
    rounds.sort_unstable();
    rounds.dedup();
    let fault_period = clean.periods().checked_add(1).ok_or(Fault::Count)?;
    let mut periods = vec![0, clean.periods(), fault_period];
    periods.sort_unstable();
    periods.dedup();
    let mut all = Vec::new();
    for slot in SlotId::ALL {
        let bytes = machine
            .read_program(Name::Label(slot))
            .ok_or(Fault::NoProgram)?;
        let holds = <[u8; sos_types::LABEL_LEN]>::try_from(bytes)
            .ok()
            .and_then(|bytes| Label::decode(&bytes));
        let made = rounds.iter().flat_map(|round| {
            periods.iter().map(|period| Label::For {
                round: Round::new(*round),
                made: Tick::new(*period),
            })
        });
        all.extend(
            [Label::Empty]
                .into_iter()
                .chain(made)
                .filter(|label| Some(*label) != holds)
                .map(|label| (slot, label)),
        );
    }
    Ok(all)
}

/// Every entry of the program's of the fault's period ended early, after every count of
/// its writes below the count it makes when nothing is wrong.
fn ends_early() -> Result<Vec<ScopedFault>, Fault> {
    let mut faults = Vec::new();
    for clean in Clean::ALL {
        for (entry, writes) in clean_writes(clean)? {
            let Scoped::Program(entry) = entry else {
                continue;
            };
            for after in 0..writes {
                faults.push(ScopedFault::Program {
                    clean,
                    what: ProgramWhat::EndsEarly { entry, after },
                });
            }
        }
    }
    Ok(faults)
}

/// Every hart stopping at every edge of the fault's period, and inside each of its entries
/// of both scopes after every count of its writes below the count it makes when nothing is
/// wrong.
fn stops() -> Result<Vec<ScopedFault>, Fault> {
    let mut faults = Vec::new();
    for clean in Clean::ALL {
        let writes = clean_writes(clean)?;
        for hart in Hart::ALL {
            for phase in Phase::ALL {
                faults.push(ScopedFault::Program {
                    clean,
                    what: ProgramWhat::Stops {
                        hart,
                        at: ScopedStopAt::Edge(phase),
                    },
                });
            }
            for (entry, count) in writes.iter().filter(|(entry, _)| hart_of(*entry) == hart) {
                for after in 0..*count {
                    faults.push(ScopedFault::Program {
                        clean,
                        what: ProgramWhat::Stops {
                            hart,
                            at: ScopedStopAt::Inside {
                                entry: *entry,
                                after,
                            },
                        },
                    });
                }
            }
        }
    }
    Ok(faults)
}

/// A slow hart's segments, one for each clean count and hart, its entries of both scopes:
/// each runs whole or ends after each count of its writes below the count it makes when
/// nothing is wrong; a repair slice of either scope, which makes none then, runs whole or
/// ends after none; H0's drain runs whole or is not begun, as the kernel's list has it.
fn slow() -> Result<Vec<Segment>, Fault> {
    let mut segments = Vec::new();
    for clean in Clean::ALL {
        let writes = clean_writes(clean)?;
        for hart in Hart::ALL {
            let entries: Vec<(Scoped, Vec<Cut>)> = writes
                .iter()
                .filter(|(entry, _)| hart_of(*entry) == hart)
                .map(|(entry, count)| {
                    let cuts: Vec<Cut> = if *entry == Scoped::Kernel(Entry::Drain) {
                        vec![Cut::NotBegun]
                    } else if phase_of(*entry) == Phase::Repair {
                        (0..(*count).max(1)).map(Cut::After).collect()
                    } else {
                        (0..*count).map(Cut::After).collect()
                    };
                    (*entry, cuts.into_iter().chain([Cut::Whole]).collect())
                })
                .collect();
            let all = entries
                .iter()
                .try_fold(1_u64, |all, (_, cuts)| {
                    all.checked_mul(u64::try_from(cuts.len()).ok()?)
                })
                .ok_or(Fault::Count)?;
            segments.push(Segment {
                count: all.checked_sub(1).ok_or(Fault::Count)?,
                reader: Reader::Slow {
                    clean,
                    hart,
                    entries,
                },
            });
        }
    }
    Ok(segments)
}

/// The digits of `index` in places of the counts `radix`, the last place moving fastest,
/// or `None` if `index` is not below their product.
fn digits<const N: usize>(index: u64, radix: [u64; N]) -> Option<[u64; N]> {
    let mut rest = index;
    let mut out = [0; N];
    for (digit, base) in out.iter_mut().zip(radix).rev() {
        *digit = rest.checked_rem(base)?;
        rest = rest.checked_div(base)?;
    }
    (rest == 0).then_some(out)
}

/// The item at `digit` of `items`.
fn pick<T: Copy>(items: &[T], digit: u64) -> Option<T> {
    items.get(usize::try_from(digit).ok()?).copied()
}

/// The other value a byte takes at `digit`, from 0 to 254: the bits turned over are
/// `digit + 1`, which are never none.
fn turn(digit: u64) -> Option<NonZeroU8> {
    NonZeroU8::new(u8::try_from(digit.checked_add(1)?).ok()?)
}

/// How many ways one piece's code or page table is changed: either of the two, each of its
/// bytes, each other value. A program's and an OS member's are both of `FIXED_LEN`.
fn code_ways() -> Option<u64> {
    2_u64
        .checked_mul(u64::try_from(FIXED_LEN).ok()?)?
        .checked_mul(OTHER_VALUES)
}

/// A byte of a piece's code or page table: `code` read as the kind, the byte and the other
/// value, in that order.
fn code(code: u64) -> Option<ScopedCode> {
    let fixed = u64::try_from(FIXED_LEN).ok()?;
    let [kind, at, value] = digits(code, [2, fixed, OTHER_VALUES])?;
    Some(ScopedCode::new(
        pick(&Kind::ALL, kind)?,
        usize::try_from(at).ok()?,
        turn(value)?,
    ))
}

/// The answers at `digit`: four lies to each hart, in hart order.
fn answers(digit: u64) -> Option<[Lie; HARTS]> {
    let lies = digits(digit, [4; 4])?;
    let lie = |at: usize| pick(&Lie::ALL, *lies.get(at)?);
    Some([lie(0)?, lie(1)?, lie(2)?, lie(3)?])
}

/// The fault at `index` of a segment read by `reader`.
fn read(reader: &Reader, index: u64) -> Option<ScopedFault> {
    let code_ways = code_ways()?;
    let program = |clean: u64, what: ProgramWhat| {
        Some(ScopedFault::Program {
            clean: pick(&Clean::ALL, clean)?,
            what,
        })
    };
    match reader {
        Reader::Bytes { clean, at, bytes } => {
            let count = u64::try_from(bytes.len()).ok()?;
            let [byte, value] = digits(index, [count, OTHER_VALUES])?;
            let (name, offset) = pick(bytes, byte)?;
            Some(ScopedFault::Program {
                clean: *clean,
                what: ProgramWhat::Stored {
                    change: ProgramChange::Byte(ProgramByte::new(name, offset, turn(value)?)?),
                    at: *at,
                },
            })
        }
        Reader::Table(faults) => faults.get(usize::try_from(index).ok()?).cloned(),
        Reader::WrongStep => {
            let [clean, code_at, leave] = digits(index, [SHOWN, code_ways, LEAVES])?;
            Some(ScopedFault::Program {
                clean: pick(&SHOWN_CLEANS, clean)?,
                what: ProgramWhat::WrongStep {
                    code: code(code_at)?,
                    leave: pick(&StepLeave::ALL, leave)?,
                },
            })
        }
        Reader::WrongObserver => {
            let [clean, seat, code_at, look, told, before] =
                digits(index, [3, SEATS, code_ways, LOOKS, ANSWERS, BEFORES])?;
            let befores: Vec<Before> = Before::all().collect();
            program(
                clean,
                ProgramWhat::WrongObserver {
                    seat: pick(&Seat::ALL, seat)?,
                    code: code(code_at)?,
                    look: pick(&Look::ALL, look)?,
                    answers: answers(told)?,
                    before: pick(&befores, before)?,
                },
            )
        }
        Reader::WrongAbout => {
            let [clean, member, code_at, told, before] =
                digits(index, [3, MEMBERS, code_ways, ANSWERS, ABOUT_BEFORES])?;
            let befores: Vec<AboutBefore> = AboutBefore::all().collect();
            program(
                clean,
                ProgramWhat::WrongAbout {
                    member: pick(&Third::ALL, member)?,
                    code: code(code_at)?,
                    answers: answers(told)?,
                    before: pick(&befores, before)?,
                },
            )
        }
        Reader::Slow {
            clean,
            hart,
            entries,
        } => {
            let mut rest = index;
            let mut cuts = Vec::new();
            for (entry, ways) in entries.iter().rev() {
                let count = u64::try_from(ways.len()).ok()?;
                let digit = rest.checked_rem(count)?;
                rest = rest.checked_div(count)?;
                cuts.push((*entry, pick(ways, digit)?));
            }
            cuts.reverse();
            (rest == 0).then_some(ScopedFault::Program {
                clean: *clean,
                what: ProgramWhat::Slow { hart: *hart, cuts },
            })
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
