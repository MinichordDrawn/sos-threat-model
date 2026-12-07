//! Every single fault the page names, kind by kind, as a list that gives its fault at any
//! index without walking the list and says how many it holds without running any.
//! `simulator.md`, "The faults", the faults and where they land, and "What is run".
//!
//! A list is a run of segments. Each segment is a product of choices, read from the index
//! as the digits of a number whose places have those choices' counts, or a short table
//! where the choices are not a product: the labels, whose choices depend on the round the
//! harts hold where the fault lands, and the few faults of an entry's writes.

use crate::change::{ByteChange, Change, LabelChange};
use crate::one::{
    Answers, Before, Clean, Code, Cut, Leave, Lie, Look, MemberEntry, OneFault, Spoils, StopAt,
    What, WrongLook,
};
use crate::place::{Between, Place, Within};
use crate::trial::{clean_writes, state_at};
use crate::{Entry, Fault, Machine, Phase};
use core::num::NonZeroU8;
use sos_parts::fixed::{Kind, Owner};
use sos_parts::map::{Name, FIXED_LEN};
use sos_parts::tables::Doing;
use sos_types::{Hart, Label, Round, Third, Tick, LABEL_LEN, ROUND_LEN};
use std::sync::Arc;

/// A kind of single fault.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaultKind {
    /// A stored thing changed: a byte set to each other value, a label to each label the
    /// page names.
    Stored,
    /// A byte of a step's code or page table changed, and the step doing wrong.
    WrongStep,
    /// A byte of the coordinator's code or page table changed, and it doing wrong.
    WrongCoordinator,
    /// A byte of a member's code or page table changed, and it doing wrong and spoiling.
    WrongMember,
    /// An entry that ends early, for every count of its writes.
    EndsEarly,
    /// A hart slow for a period.
    Slow,
    /// A hart that stops.
    Stops,
    /// A byte of a hart's own kernel code or page table changed.
    Kernel,
}

impl FaultKind {
    /// Every kind, in the order the page lists them.
    pub const ALL: [FaultKind; 8] = [
        FaultKind::Stored,
        FaultKind::WrongStep,
        FaultKind::WrongCoordinator,
        FaultKind::WrongMember,
        FaultKind::EndsEarly,
        FaultKind::Slow,
        FaultKind::Stops,
        FaultKind::Kernel,
    ];

    /// Its name, as the program takes it.
    pub const fn name(self) -> &'static str {
        match self {
            FaultKind::Stored => "stored",
            FaultKind::WrongStep => "wrong-step",
            FaultKind::WrongCoordinator => "wrong-coordinator",
            FaultKind::WrongMember => "wrong-member",
            FaultKind::EndsEarly => "ends-early",
            FaultKind::Slow => "slow",
            FaultKind::Stops => "stops",
            FaultKind::Kernel => "kernel",
        }
    }

    /// The kind of this name, if any.
    pub fn named(name: &str) -> Option<FaultKind> {
        FaultKind::ALL.into_iter().find(|kind| kind.name() == name)
    }
}

/// How many other values a byte has.
const OTHER_VALUES: u64 = 255;

/// How many ways an observer doing wrong answers at the look it does wrong in: four lies to
/// each of four harts.
const ANSWERS: u64 = 256;

/// How many ways a step does wrong, a member spoils, looks an observer may do wrong in, and
/// sets of the other looks of its phase run before its own.
const LEAVES: u64 = 4;
const SPOILS: u64 = 7;
const LOOKS: u64 = 2;
const BEFORES: u64 = 8;

/// How many doings and members there are to do wrong.
const DOINGS: u64 = 2;
const MEMBERS: u64 = 3;

/// How a segment's faults are read from an index below its count.
#[derive(Debug)]
enum Reader {
    /// Each byte of `bytes`, set to each other value, landing at `at`.
    Bytes {
        clean: Clean,
        at: Place,
        bytes: Arc<Vec<(Name, usize)>>,
    },
    /// The faults themselves.
    Table(Vec<OneFault>),
    /// A step doing wrong in its step: clean, doing, kind, byte, other value, what it
    /// leaves.
    WrongStep,
    /// The coordinator doing wrong in a look: clean, kind, byte, other value, the look,
    /// its answers, the other looks before its own.
    WrongCoordinator,
    /// A member doing wrong in a look: clean, member, kind, byte, other value, the look,
    /// its answers, what it spoils, the other looks before its own.
    WrongMemberLook,
    /// A member doing wrong in its step 4 of repair: clean, member, kind, byte, other
    /// value, what it spoils.
    WrongMemberStepFour,
    /// A hart's kernel: clean, place, hart, kind, byte, other value.
    Kernel { places: Arc<Vec<Between>> },
    /// A slow hart after `clean` clean periods: for each of its entries, every way it may
    /// run. The last way of each is whole, and all whole is no fault, so it is left out as
    /// the last index of the product.
    Slow {
        clean: Clean,
        hart: Hart,
        entries: Vec<(Entry, Vec<Cut>)>,
    },
}

/// A part of a list: how many it holds and how to read them.
#[derive(Debug)]
struct Segment {
    count: u64,
    reader: Reader,
}

/// The list of every fault of one kind.
#[derive(Debug)]
pub struct List {
    kind: FaultKind,
    /// Each segment's first index, in order, and the segment.
    segments: Vec<(u64, Segment)>,
    count: u64,
}

impl List {
    /// The list of `kind`. Its tables are worked out from the map and the clean run, and
    /// no fault is run.
    pub fn new(kind: FaultKind) -> Result<List, Fault> {
        let places = Arc::new(Between::all());
        let between = u64::try_from(places.len()).map_err(|_| Fault::Count)?;
        let cleans = 3;
        let code = code_ways().ok_or(Fault::Count)?;
        let product = |radix: &[u64]| {
            radix
                .iter()
                .try_fold(1_u64, |all, one| all.checked_mul(*one))
        };
        let one = |count: Option<u64>, reader: Reader| -> Result<Vec<Segment>, Fault> {
            Ok(vec![Segment {
                count: count.ok_or(Fault::Count)?,
                reader,
            }])
        };
        let segments = match kind {
            FaultKind::Stored => stored(&places)?,
            FaultKind::WrongStep => {
                one(product(&[cleans, DOINGS, code, LEAVES]), Reader::WrongStep)?
            }
            FaultKind::WrongCoordinator => one(
                product(&[cleans, code, LOOKS, ANSWERS, BEFORES]),
                Reader::WrongCoordinator,
            )?,
            FaultKind::WrongMember => {
                let mut segments = one(
                    product(&[cleans, MEMBERS, code, LOOKS, ANSWERS, SPOILS, BEFORES]),
                    Reader::WrongMemberLook,
                )?;
                segments.extend(one(
                    product(&[cleans, MEMBERS, code, SPOILS]),
                    Reader::WrongMemberStepFour,
                )?);
                segments
            }
            FaultKind::Kernel => one(
                product(&[cleans, between, 4, code]),
                Reader::Kernel { places },
            )?,
            FaultKind::EndsEarly => table(ends_early()?),
            FaultKind::Slow => slow()?,
            FaultKind::Stops => table(stops()?),
        };
        let mut starts = Vec::new();
        let mut count: u64 = 0;
        for segment in segments {
            let next = count.checked_add(segment.count).ok_or(Fault::Count)?;
            starts.push((count, segment));
            count = next;
        }
        Ok(List {
            kind,
            segments: starts,
            count,
        })
    }

    /// Its kind.
    pub const fn kind(&self) -> FaultKind {
        self.kind
    }

    /// How many faults it holds.
    pub const fn count(&self) -> u64 {
        self.count
    }

    /// The fault at `index`, or `None` at or past the count.
    pub fn get(&self, index: u64) -> Option<OneFault> {
        let at = self
            .segments
            .partition_point(|(start, _)| *start <= index)
            .checked_sub(1)?;
        let (start, segment) = self.segments.get(at)?;
        let within = index.checked_sub(*start)?;
        (within < segment.count)
            .then(|| read(&segment.reader, within))
            .flatten()
    }
}

/// The segments of one table each.
fn table(faults: Vec<OneFault>) -> Vec<Segment> {
    let count = u64::try_from(faults.len()).unwrap_or(0);
    vec![Segment {
        count,
        reader: Reader::Table(faults),
    }]
}

/// Every byte of every stored thing the page names, as a place's name and a byte of it:
/// slots' bytes, round numbers, answers, votes, references, the observers' and steps'
/// code and page tables, the stages. A hart's own kernel code and page table are a kind of
/// their own, and a label is changed as a label.
fn stored_bytes() -> Vec<(Name, usize)> {
    Name::all()
        .filter(|name| match name {
            Name::Label { .. } => false,
            Name::Fixed(fixed) => !matches!(fixed.owner(), Owner::Kernel(_)),
            _ => true,
        })
        .flat_map(|name| (0..name.place().length()).map(move |at| (name, at)))
        .collect()
}

/// The stored kind's segments: every byte at every place between entries; every label;
/// the bytes and labels changed at the places inside an entry.
fn stored(places: &Arc<Vec<Between>>) -> Result<Vec<Segment>, Fault> {
    let bytes = Arc::new(stored_bytes());
    let per_place = u64::try_from(bytes.len())
        .ok()
        .and_then(|count| count.checked_mul(OTHER_VALUES))
        .ok_or(Fault::Count)?;
    let mut segments = Vec::new();
    let mut labels = Vec::new();
    for clean in Clean::ALL {
        for at in places.iter().copied() {
            segments.push(Segment {
                count: per_place,
                reader: Reader::Bytes {
                    clean,
                    at: Place::Between(at),
                    bytes: Arc::clone(&bytes),
                },
            });
            let machine = state_at(clean, Place::Between(at))?;
            for name in Name::all() {
                if let Name::Label {
                    row,
                    instance,
                    slot,
                } = name
                {
                    for label in labels_at(&machine, clean, name)? {
                        labels.push(OneFault {
                            clean,
                            what: What::Stored {
                                change: Change::Label(LabelChange::new(row, instance, slot, label)),
                                at: Place::Between(at),
                            },
                        });
                    }
                }
            }
        }
        for within in Within::all() {
            let machine = state_at(clean, Place::Within(within))?;
            let (bytes_names, label_name) = within_names(&machine, within)?;
            let bytes: Vec<(Name, usize)> = bytes_names
                .into_iter()
                .flat_map(|name| (0..name.place().length()).map(move |at| (name, at)))
                .collect();
            segments.push(Segment {
                count: u64::try_from(bytes.len())
                    .ok()
                    .and_then(|count| count.checked_mul(OTHER_VALUES))
                    .ok_or(Fault::Count)?,
                reader: Reader::Bytes {
                    clean,
                    at: Place::Within(within),
                    bytes: Arc::new(bytes),
                },
            });
            if let Some(Name::Label {
                row,
                instance,
                slot,
            }) = label_name
            {
                for label in labels_at(
                    &machine,
                    clean,
                    Name::Label {
                        row,
                        instance,
                        slot,
                    },
                )? {
                    labels.push(OneFault {
                        clean,
                        what: What::Stored {
                            change: Change::Label(LabelChange::new(row, instance, slot, label)),
                            at: Place::Within(within),
                        },
                    });
                }
            }
        }
    }
    segments.extend(table(labels));
    Ok(segments)
}

/// What a place inside an entry changes: the stage's bytes and its period, byte by byte,
/// or a member's own other slot's bytes and its label. The other slot is the one round
/// after the member's hart's round is made in. A stage's period changed inside its doing
/// is `edge.md`'s two rows of a stage's period: after its fill and before its step has
/// read it, and after its step has read it (`records/briefs/105`).
fn within_names(machine: &Machine, within: Within) -> Result<(Vec<Name>, Option<Name>), Fault> {
    match within {
        Within::StageBeforeStep(doing) | Within::StageBeforeCopy(doing) => {
            Ok((vec![Name::Stage(doing), Name::StagePeriod(doing)], None))
        }
        Within::MemberCopied(member) => {
            let held = round_of(machine, Within::MemberCopied(member).entry().hart())?;
            let slot = held.slot().other();
            let row = sos_parts::tables::Row::all().next().ok_or(Fault::Count)?;
            let instance = sos_types::Instance::Member(member);
            Ok((
                vec![Name::Bytes {
                    row,
                    instance,
                    slot,
                }],
                Some(Name::Label {
                    row,
                    instance,
                    slot,
                }),
            ))
        }
    }
}

/// `hart`'s round number in `machine`.
fn round_of(machine: &Machine, hart: Hart) -> Result<Round, Fault> {
    let name = Name::Round(hart);
    let bytes = machine.read(name).ok_or(Fault::Unmapped(name))?;
    let word = <[u8; ROUND_LEN]>::try_from(bytes).map_err(|_| Fault::WrongLength {
        name,
        length: ROUND_LEN,
    })?;
    Ok(Round::decode(&word))
}

/// The labels the page names for the label at `name` when a fault lands on `machine`
/// after `clean` clean periods: `Empty`, and each label made of the round before the
/// harts' round, that round or the one after, with period 0, the period before the
/// fault's or the fault's. The one it holds is left out, and so is a round below 0.
///
/// The harts' round is the one three or more harts hold. Inside the record phase two may
/// hold one round and two the next, and then there is none: each round any hart holds is
/// taken as the harts' round, so that no label either would name is left untried.
fn labels_at(machine: &Machine, clean: Clean, name: Name) -> Result<Vec<Label>, Fault> {
    let held = Hart::ALL
        .into_iter()
        .map(|hart| round_of(machine, hart).map(Round::get))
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
    let bytes = machine.read(name).ok_or(Fault::Unmapped(name))?;
    let holds = <[u8; LABEL_LEN]>::try_from(bytes)
        .ok()
        .and_then(|bytes| Label::decode(&bytes));
    let made = rounds.iter().flat_map(|round| {
        periods.iter().map(|period| Label::For {
            round: Round::new(*round),
            made: Tick::new(*period),
        })
    });
    Ok([Label::Empty]
        .into_iter()
        .chain(made)
        .filter(|label| Some(*label) != holds)
        .collect())
}

/// Every entry of the fault's period ended early, after every count of its writes below
/// the count it makes when nothing is wrong.
fn ends_early() -> Result<Vec<OneFault>, Fault> {
    let mut faults = Vec::new();
    for clean in Clean::ALL {
        for (entry, writes) in clean_writes(clean)? {
            for after in 0..writes {
                faults.push(OneFault {
                    clean,
                    what: What::EndsEarly { entry, after },
                });
            }
        }
    }
    Ok(faults)
}

/// Every hart stopping at every edge of the fault's period, and inside each of its entries
/// after every count of its writes below the count it makes when nothing is wrong.
fn stops() -> Result<Vec<OneFault>, Fault> {
    let mut faults = Vec::new();
    for clean in Clean::ALL {
        let writes = clean_writes(clean)?;
        for hart in Hart::ALL {
            for phase in Phase::ALL {
                faults.push(OneFault {
                    clean,
                    what: What::Stops {
                        hart,
                        at: StopAt::Edge(phase),
                    },
                });
            }
            for (entry, count) in writes.iter().filter(|(entry, _)| entry.hart() == hart) {
                for after in 0..*count {
                    faults.push(OneFault {
                        clean,
                        what: What::Stops {
                            hart,
                            at: StopAt::Inside {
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

/// A slow hart's segments, one for each clean count and hart. Each of its entries runs
/// whole or ends after each count of its writes below the count it makes when nothing is
/// wrong. A repair slice makes none then, but a slow hart's own entries can leave it one
/// to make, its round number, so it runs whole or ends after none. H0's drain runs whole or
/// is not begun (`edge.md`, the row "H0 is slow"): it is never cut after its ask of the
/// way in, which the kind `ends-early` tries.
fn slow() -> Result<Vec<Segment>, Fault> {
    let mut segments = Vec::new();
    for clean in Clean::ALL {
        let writes = clean_writes(clean)?;
        for hart in Hart::ALL {
            let entries: Vec<(Entry, Vec<Cut>)> = writes
                .iter()
                .filter(|(entry, _)| entry.hart() == hart)
                .map(|(entry, count)| {
                    let cuts: Vec<Cut> = if *entry == Entry::Drain {
                        vec![Cut::NotBegun]
                    } else if entry.phase() == Phase::Repair {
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

/// How many ways one owner's code or page table is changed: either of the two, each of
/// its bytes, each other value.
fn code_ways() -> Option<u64> {
    2_u64
        .checked_mul(u64::try_from(FIXED_LEN).ok()?)?
        .checked_mul(OTHER_VALUES)
}

/// A byte of an owner's code or page table: `code` reads as the kind, the byte and the
/// other value, in that order.
fn code(code: u64) -> Option<Code> {
    let fixed = u64::try_from(FIXED_LEN).ok()?;
    let [kind, at, value] = digits(code, [2, fixed, OTHER_VALUES])?;
    Code::new(
        pick(&Kind::ALL, kind)?,
        usize::try_from(at).ok()?,
        turn(value)?,
    )
}

/// The answers at `digit`: four lies to each hart, in hart order.
fn answers(digit: u64) -> Option<Answers> {
    let lies = digits(digit, [4; 4])?;
    let lie = |at: usize| pick(&Lie::ALL, *lies.get(at)?);
    Some(Answers {
        each: [lie(0)?, lie(1)?, lie(2)?, lie(3)?],
    })
}

/// The look a wrong observer does wrong in, from its digits: which look, its answers, and
/// the other looks before its own.
fn wrong_look(look: u64, told: u64, before: u64) -> Option<WrongLook> {
    let befores: Vec<Before> = Before::all().collect();
    Some(WrongLook {
        look: pick(&Look::ALL, look)?,
        answers: answers(told)?,
        before: pick(&befores, before)?,
    })
}

/// The fault at `index` of a segment read by `reader`.
fn read(reader: &Reader, index: u64) -> Option<OneFault> {
    let code_ways = code_ways()?;
    match reader {
        Reader::Bytes { clean, at, bytes } => {
            let count = u64::try_from(bytes.len()).ok()?;
            let [byte, value] = digits(index, [count, OTHER_VALUES])?;
            let (name, offset) = pick(bytes, byte)?;
            Some(OneFault {
                clean: *clean,
                what: What::Stored {
                    change: Change::Byte(ByteChange::new(name, offset, turn(value)?)?),
                    at: *at,
                },
            })
        }
        Reader::Table(faults) => faults.get(usize::try_from(index).ok()?).cloned(),
        Reader::WrongStep => {
            let [clean, doing, code_at, leave] = digits(index, [3, DOINGS, code_ways, LEAVES])?;
            let doings: Vec<Doing> = Doing::all().collect();
            Some(OneFault {
                clean: pick(&Clean::ALL, clean)?,
                what: What::WrongStep {
                    doing: pick(&doings, doing)?,
                    code: code(code_at)?,
                    leave: pick(&Leave::ALL, leave)?,
                },
            })
        }
        Reader::WrongCoordinator => {
            let [clean, code_at, look, told, before] =
                digits(index, [3, code_ways, LOOKS, ANSWERS, BEFORES])?;
            Some(OneFault {
                clean: pick(&Clean::ALL, clean)?,
                what: What::WrongCoordinator {
                    code: code(code_at)?,
                    look: wrong_look(look, told, before)?,
                },
            })
        }
        Reader::WrongMemberLook => {
            let [clean, member, code_at, look, told, spoil, before] = digits(
                index,
                [3, MEMBERS, code_ways, LOOKS, ANSWERS, SPOILS, BEFORES],
            )?;
            let spoils: Vec<Spoils> = Spoils::all().collect();
            Some(OneFault {
                clean: pick(&Clean::ALL, clean)?,
                what: What::WrongMember {
                    member: pick(&Third::ALL, member)?,
                    code: code(code_at)?,
                    spoils: pick(&spoils, spoil)?,
                    wrong_in: MemberEntry::Look(wrong_look(look, told, before)?),
                },
            })
        }
        Reader::WrongMemberStepFour => {
            let [clean, member, code_at, spoil] = digits(index, [3, MEMBERS, code_ways, SPOILS])?;
            let spoils: Vec<Spoils> = Spoils::all().collect();
            Some(OneFault {
                clean: pick(&Clean::ALL, clean)?,
                what: What::WrongMember {
                    member: pick(&Third::ALL, member)?,
                    code: code(code_at)?,
                    spoils: pick(&spoils, spoil)?,
                    wrong_in: MemberEntry::StepFour,
                },
            })
        }
        Reader::Kernel { places } => {
            let between = u64::try_from(places.len()).ok()?;
            let [clean, at, hart, code_at] = digits(index, [3, between, 4, code_ways])?;
            Some(OneFault {
                clean: pick(&Clean::ALL, clean)?,
                what: What::Kernel {
                    hart: pick(&Hart::ALL, hart)?,
                    code: code(code_at)?,
                    at: pick(places, at)?,
                },
            })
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
            (rest == 0).then_some(OneFault {
                clean: *clean,
                what: What::Slow { hart: *hart, cuts },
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
mod tests {
    use super::*;
    use crate::one::{Clean, What};
    use crate::place::{Between, Place, Within};
    use crate::trial::state_at;
    use sos_parts::fixed::FIXED;
    use sos_parts::kernel_part::KERNEL_PART_LEN;
    use sos_parts::map::{Name, FIXED_LEN};
    use sos_parts::tables::{PARTS, STEPS};
    use sos_types::{
        Hart, Label, Round, ANSWER_LEN, HARTS, INSTANCES, MEMBERS, OBSERVERS, ROUND_LEN, SIDES,
        SLOTS, TICK_LEN, VOTE_LEN,
    };
    use std::collections::HashSet;

    /// Clean counts, places between entries, other values of a byte.
    const CLEANS: u64 = 3;
    // 71 before the drain; 87 while a look could run before it; with the drain run first
    // in the first look's phase, that phase's sets of entries run but all are 16, the empty
    // set and the drain with each set of the looks but all (`records/briefs/114`). 72 while
    // the send could run before a doing; with the send run last in the work's phase, that
    // phase's sets are 4, the empty set and each doing or both (`records/briefs/120`, item 4).
    const BETWEEN: u64 = 69;
    const OTHER_VALUES: u64 = 255;

    /// The rows H0's send hands out in the fault's period after each clean count, the menu
    /// shown: the status's four, the value's two, the menu's four, its title's, a blank one
    /// and its two choices' (`records/briefs/150`, decided 6), and the period's group of the
    /// scan, each row once. In period 1 the group is the lower rows 3 to 5, the first the
    /// menu's last, so two; in periods 2 and 3 it is 6 to 8 and 9 to 11, three.
    const SENT: [u64; 3] = [4 + 2 + 4 + 2, 4 + 2 + 4 + 3, 4 + 2 + 4 + 3];

    /// Every byte the page names as a stored thing, by hand: slots' bytes, round numbers,
    /// every copy of every answer and vote, references, the observers' and steps' code and
    /// page tables, the stages, each its period and its bytes, and the three input copies
    /// of `edge.md`, each its count, its sixteen bytes and its period.
    fn stored_bytes() -> u64 {
        let slots = PARTS * INSTANCES * SLOTS * KERNEL_PART_LEN;
        let rounds = HARTS * ROUND_LEN;
        let answers = 2 * OBSERVERS * HARTS * ANSWER_LEN;
        let votes = HARTS * HARTS * VOTE_LEN;
        let references = MEMBERS * FIXED * FIXED_LEN;
        let fixed = (FIXED - 2 * HARTS) * FIXED_LEN;
        let stages = STEPS * SIDES * (TICK_LEN + KERNEL_PART_LEN);
        let inputs = 3 * (8 + 16 + TICK_LEN);
        u64::try_from(slots + rounds + answers + votes + references + fixed + stages + inputs)
            .unwrap()
    }

    /// The labels the page names at a place, by hand: `Empty`, and each round from the
    /// one before the harts' round to the one after, not below 0, with period 0, the
    /// period before the fault's or the fault's, each once; less one for each label name
    /// whose label is already one of them. Where no round is held by three, each held
    /// round's rounds are taken.
    fn labels_at(clean: Clean, place: Place) -> u64 {
        let machine = state_at(clean, place).unwrap();
        let fault_period = clean.periods() + 1;
        let held: Vec<u64> = Hart::ALL
            .map(|hart| {
                Round::decode(&machine.read(Name::Round(hart)).unwrap().try_into().unwrap()).get()
            })
            .to_vec();
        let most: Vec<u64> = held
            .iter()
            .copied()
            .filter(|round| held.iter().filter(|other| *other == round).count() >= 3)
            .collect();
        let bases = if most.is_empty() { held } else { most };
        let mut rounds: Vec<u64> = bases
            .iter()
            .flat_map(|base| [base.checked_sub(1), Some(*base), Some(base + 1)])
            .flatten()
            .collect();
        rounds.sort_unstable();
        rounds.dedup();
        let mut periods = vec![0, fault_period - 1, fault_period];
        periods.dedup();
        let each = 1 + rounds.len() * periods.len();
        let names: Vec<Name> = match place {
            Place::Between(_) => Name::all()
                .filter(|name| matches!(name, Name::Label { .. }))
                .collect(),
            Place::Within(Within::MemberCopied(member)) => {
                let next = Round::new(bases[0] + 1).slot();
                vec![Name::Label {
                    row: sos_parts::tables::Row::all().next().unwrap(),
                    instance: sos_types::Instance::Member(member),
                    slot: next,
                }]
            }
            Place::Within(_) => vec![],
        };
        let already = names
            .iter()
            .filter(|name| {
                match Label::decode(&machine.read(**name).unwrap().try_into().unwrap()) {
                    Some(Label::Empty) => true,
                    Some(Label::For { round, made }) => {
                        rounds.contains(&round.get()) && periods.contains(&made.get())
                    }
                    None => false,
                }
            })
            .count();
        u64::try_from(names.len() * each - already).unwrap()
    }

    /// The count of each kind, worked out by hand from the counts in `types`, the map and
    /// the clean run's labels.
    fn by_hand(kind: FaultKind) -> u64 {
        // An observer doing wrong in one look: four answers to each of four harts.
        let answers = 4_u64.pow(4);
        // Which of the other three looks of its phase have run before its own.
        let befores = 2_u64.pow(3);
        // A member's spoiling: every set of its three things but none.
        let spoils = 2_u64.pow(3) - 1;
        let fixed_bytes = 2 * u64::try_from(FIXED_LEN).unwrap() * OTHER_VALUES;
        let between = CLEANS * BETWEEN;
        match kind {
            FaultKind::Stored => {
                let bytes = between * stored_bytes() * OTHER_VALUES;
                // Inside each doing, at each of its two places, its stage's bytes and its
                // period; inside each member's second look, its own other slot's bytes.
                let part = u64::try_from(KERNEL_PART_LEN).unwrap();
                let period = u64::try_from(TICK_LEN).unwrap();
                let within_bytes = CLEANS * (2 * 2 * (part + period) + 3 * part) * OTHER_VALUES;
                let mut labels = 0;
                for clean in Clean::ALL {
                    for at in Between::all() {
                        labels += labels_at(clean, Place::Between(at));
                    }
                    for member in sos_types::Third::ALL {
                        labels += labels_at(clean, Place::Within(Within::MemberCopied(member)));
                    }
                }
                bytes + within_bytes + labels
            }
            // The change lands in its owner's own entry of the fault's period, so no place
            // between entries is chosen: the entry is. A step: in its doing's step, of
            // either doing, leaving each of four things.
            FaultKind::WrongStep => CLEANS * 2 * fixed_bytes * 4,
            // The coordinator: in its first look or its second, with each answer to each
            // hart and each set of the members' looks run before its own.
            FaultKind::WrongCoordinator => CLEANS * fixed_bytes * 2 * answers * befores,
            // A member: in its first look or its second, as the coordinator, spoiling each
            // set; or in its step 4 of repair, where it answers nothing and the harts go in
            // turn, spoiling each set.
            FaultKind::WrongMember => {
                CLEANS * 3 * fixed_bytes * (2 * answers * befores * spoils + spoils)
            }
            // Each entry's writes in a clean period: the drain's three copies, four
            // answers from each first look, the doings' five (the fill's bytes and period,
            // the step's, the copy's two), the send's rows (`SENT`), the coordinator's four
            // second answers and each member's copy of bytes and label and four answers, four
            // votes from each hart, one round number from each record, and no repair write.
            FaultKind::EndsEarly => {
                CLEANS * (3 + 4 * 4 + 2 * 5 + 4 + 3 * 6 + 4 * 4 + 4) + SENT.iter().sum::<u64>()
            }
            // Each entry ends after each count of its writes or runs whole; a repair
            // slice, which writes nothing when nothing is wrong, ends after none or runs
            // whole. Every combination but all whole.
            FaultKind::Slow => {
                // H0's drain is not begun or runs whole (`records/briefs/114`); it ended
                // after none, one or two of its copies, or ran whole, when its first factor
                // was 4. Its send ends after each count of its rows or runs whole: one more
                // than `SENT`, where it was 7 before the lower screen (`records/briefs/141`).
                let h0: u64 = SENT
                    .iter()
                    .map(|sent| 2 * 5 * 6 * (sent + 1) * 5 * 5 * 2 * 2 - 1)
                    .sum();
                let h1 = 5 * 7 * 5 * 2 * 2 - 1;
                let h2 = 5 * 6 * 7 * 5 * 2 * 2 - 1;
                let h3 = h1;
                h0 + CLEANS * (h1 + h2 + h3)
            }
            // Six edges for each hart, and inside each of its entries after each count, the
            // send's rows and the drain's three copies among them: seventy-one writes and
            // the send's.
            FaultKind::Stops => CLEANS * (4 * 6 + 68 + 3) + SENT.iter().sum::<u64>(),
            FaultKind::Kernel => between * 4 * fixed_bytes,
        }
    }

    #[test]
    fn the_count_of_every_kind_is_the_one_worked_out_by_hand() {
        for kind in FaultKind::ALL {
            let list = List::new(kind).unwrap();
            assert_eq!(list.count(), by_hand(kind), "{kind:?}");
        }
    }

    #[test]
    fn every_index_below_the_count_gives_a_fault_and_none_past_it() {
        for kind in FaultKind::ALL {
            let list = List::new(kind).unwrap();
            let count = list.count();
            assert!(list.get(0).is_some(), "{kind:?}");
            assert!(list.get(count - 1).is_some(), "{kind:?}");
            assert_eq!(list.get(count), None, "{kind:?}");
        }
    }

    #[test]
    fn no_fault_of_a_small_kind_is_in_its_list_twice() {
        for kind in [FaultKind::EndsEarly, FaultKind::Slow, FaultKind::Stops] {
            let list = List::new(kind).unwrap();
            let mut seen = HashSet::new();
            for index in 0..list.count() {
                let fault = list.get(index).unwrap();
                assert!(seen.insert(format!("{fault:?}")), "{kind:?} {index}");
            }
        }
    }

    /// Every index of a list that differs from `base` in one place of its product, for
    /// each place: enough to see that each choice moves the fault.
    #[test]
    fn no_fault_of_a_large_kind_is_in_its_list_twice_at_any_step_of_any_choice() {
        for kind in [
            FaultKind::Stored,
            FaultKind::WrongStep,
            FaultKind::WrongCoordinator,
            FaultKind::WrongMember,
            FaultKind::Kernel,
        ] {
            let list = List::new(kind).unwrap();
            let count = list.count();
            let mut seen = HashSet::new();
            let mut step = 1_u64;
            while step < count {
                for index in [step - 1, step, count - step] {
                    let fault = list.get(index).unwrap();
                    seen.insert((index, format!("{fault:?}")));
                }
                step *= 2;
            }
            let faults: HashSet<&String> = seen.iter().map(|(_, fault)| fault).collect();
            let indexes: HashSet<u64> = seen.iter().map(|(index, _)| *index).collect();
            assert_eq!(faults.len(), indexes.len(), "{kind:?}");
        }
    }

    // Every digit of a reader's index moves the fault (`records/briefs/95`): for each reader
    // that reads an index as the digits of a product of choices, the index of every choice
    // of every place, from a base of every other place at its first and at its last, is read
    // as the fault written out here from those digits, apart from the reader. So no place's
    // choice is lost: the member that does wrong, the look, the hart, the result.

    /// The index of `digits`, each in its place of the counts `radix`, the last place moving
    /// fastest: written out here, apart from the reader's `digits`.
    fn index_of(radix: &[u64], digits: &[u64]) -> u64 {
        radix
            .iter()
            .zip(digits)
            .fold(0, |index, (count, digit)| index * count + digit)
    }

    /// Some values of a choice of `count`: every one up to 16, and otherwise the first
    /// three, three about the middle and the last three.
    fn values(count: u64) -> Vec<u64> {
        if count <= 16 {
            return (0..count).collect();
        }
        let half = count / 2;
        vec![
            0,
            1,
            2,
            half - 1,
            half,
            half + 1,
            count - 3,
            count - 2,
            count - 1,
        ]
    }

    /// The digits of every value of every place of `radix`, the others each at its first,
    /// and again the others each at its last.
    fn each_choice(radix: &[u64]) -> Vec<Vec<u64>> {
        let mut all = Vec::new();
        for last in [false, true] {
            let base: Vec<u64> = radix
                .iter()
                .map(|count| if last { count - 1 } else { 0 })
                .collect();
            for (place, count) in radix.iter().enumerate() {
                for value in values(*count) {
                    let mut digits = base.clone();
                    digits[place] = value;
                    all.push(digits);
                }
            }
        }
        all
    }

    /// Byte `digit`'s choice of an owner's code or page table, written out: its kind, the
    /// slowest, then the byte, then the bits turned over, one more than the place's value.
    fn code_of(digit: u64) -> crate::one::Code {
        let other = 255;
        let fixed = u64::try_from(FIXED_LEN).unwrap();
        let kind = [Kind::Code, Kind::PageTable][usize::try_from(digit / (fixed * other)).unwrap()];
        let at = usize::try_from(digit / other % fixed).unwrap();
        let turn = NonZeroU8::new(u8::try_from(digit % other + 1).unwrap()).unwrap();
        crate::one::Code::new(kind, at, turn).unwrap()
    }

    /// The answers of `digit`, written out: a lie to each hart, H0's the slowest.
    fn answers_of(digit: u64) -> Answers {
        let lie = |hart: u32| {
            let place = (digit / 4_u64.pow(3 - hart)) % 4;
            [Lie::Clear, Lie::ClearNext, Lie::Finding, Lie::Nothing]
                [usize::try_from(place).unwrap()]
        };
        Answers {
            each: [lie(0), lie(1), lie(2), lie(3)],
        }
    }

    fn nth<T>(all: impl Iterator<Item = T>, digit: u64) -> T {
        let mut all = all;
        all.nth(usize::try_from(digit).unwrap()).unwrap()
    }

    fn clean_of(digit: u64) -> Clean {
        nth([Clean::None, Clean::One, Clean::Two].into_iter(), digit)
    }

    fn look_of(look: u64, told: u64, before: u64) -> WrongLook {
        WrongLook {
            look: nth([Look::First, Look::Second].into_iter(), look),
            answers: answers_of(told),
            before: nth(Before::all(), before),
        }
    }

    /// Holds `reader` over a product of `radix` to `want`, the fault written out from the
    /// digits, for every choice of every place.
    fn every_digit_moves_the_fault(
        reader: &Reader,
        radix: &[u64],
        want: impl Fn(&[u64]) -> OneFault,
    ) {
        let mut seen = 0;
        for digits in each_choice(radix) {
            let index = index_of(radix, &digits);
            assert_eq!(read(reader, index), Some(want(&digits)), "{digits:?}");
            seen += 1;
        }
        assert!(seen > radix.len());
    }

    #[test]
    fn every_digit_of_a_stored_byte_s_index_moves_the_fault() {
        let bytes = Arc::new(super::stored_bytes());
        let at = Place::Between(Between::all()[5]);
        let reader = Reader::Bytes {
            clean: Clean::Two,
            at,
            bytes: Arc::clone(&bytes),
        };
        let count = u64::try_from(bytes.len()).unwrap();
        every_digit_moves_the_fault(&reader, &[count, OTHER_VALUES], |d| {
            let (name, offset) = bytes[usize::try_from(d[0]).unwrap()];
            let turn = NonZeroU8::new(u8::try_from(d[1] + 1).unwrap()).unwrap();
            OneFault {
                clean: Clean::Two,
                what: What::Stored {
                    change: Change::Byte(ByteChange::new(name, offset, turn).unwrap()),
                    at,
                },
            }
        });
    }

    #[test]
    fn every_digit_of_a_wrong_step_s_index_moves_the_fault() {
        let code = code_ways().unwrap();
        every_digit_moves_the_fault(&Reader::WrongStep, &[3, 2, code, 4], |d| OneFault {
            clean: clean_of(d[0]),
            what: What::WrongStep {
                doing: nth(Doing::all(), d[1]),
                code: code_of(d[2]),
                leave: nth(
                    [
                        Leave::Nothing,
                        Leave::Pattern,
                        Leave::OneMore,
                        Leave::NotAValue,
                    ]
                    .into_iter(),
                    d[3],
                ),
            },
        });
    }

    #[test]
    fn every_digit_of_a_wrong_coordinator_s_index_moves_the_fault() {
        let code = code_ways().unwrap();
        let radix = [3, code, 2, 256, 8];
        every_digit_moves_the_fault(&Reader::WrongCoordinator, &radix, |d| OneFault {
            clean: clean_of(d[0]),
            what: What::WrongCoordinator {
                code: code_of(d[1]),
                look: look_of(d[2], d[3], d[4]),
            },
        });
    }

    #[test]
    fn every_digit_of_a_member_s_index_doing_wrong_in_a_look_moves_the_fault() {
        let code = code_ways().unwrap();
        let radix = [3, 3, code, 2, 256, 7, 8];
        every_digit_moves_the_fault(&Reader::WrongMemberLook, &radix, |d| OneFault {
            clean: clean_of(d[0]),
            what: What::WrongMember {
                member: nth(Third::ALL.into_iter(), d[1]),
                code: code_of(d[2]),
                spoils: nth(Spoils::all(), d[5]),
                wrong_in: MemberEntry::Look(look_of(d[3], d[4], d[6])),
            },
        });
    }

    #[test]
    fn every_digit_of_a_member_s_index_doing_wrong_in_its_step_4_moves_the_fault() {
        let code = code_ways().unwrap();
        let radix = [3, 3, code, 7];
        every_digit_moves_the_fault(&Reader::WrongMemberStepFour, &radix, |d| OneFault {
            clean: clean_of(d[0]),
            what: What::WrongMember {
                member: nth(Third::ALL.into_iter(), d[1]),
                code: code_of(d[2]),
                spoils: nth(Spoils::all(), d[3]),
                wrong_in: MemberEntry::StepFour,
            },
        });
    }

    #[test]
    fn every_digit_of_a_hart_s_kernel_s_index_moves_the_fault() {
        let places = Arc::new(Between::all());
        let between = u64::try_from(places.len()).unwrap();
        let reader = Reader::Kernel {
            places: Arc::clone(&places),
        };
        let code = code_ways().unwrap();
        every_digit_moves_the_fault(&reader, &[3, between, 4, code], |d| OneFault {
            clean: clean_of(d[0]),
            what: What::Kernel {
                hart: nth(Hart::ALL.into_iter(), d[2]),
                code: code_of(d[3]),
                at: places[usize::try_from(d[1]).unwrap()],
            },
        });
    }

    #[test]
    fn every_digit_of_a_slow_hart_s_index_moves_the_fault() {
        for segment in super::slow().unwrap() {
            let (clean, hart, entries) = match &segment.reader {
                Reader::Slow {
                    clean,
                    hart,
                    entries,
                } => Some((clean, hart, entries)),
                _ => None,
            }
            .unwrap();
            let radix: Vec<u64> = entries
                .iter()
                .map(|(_, ways)| u64::try_from(ways.len()).unwrap())
                .collect();
            // H0's drain runs whole or is not begun, and no other way.
            for (entry, ways) in entries.iter() {
                if *entry == Entry::Drain {
                    assert_eq!(*ways, [Cut::NotBegun, Cut::Whole]);
                }
            }
            let all_whole: Vec<u64> = radix.iter().map(|ways| ways - 1).collect();
            for digits in each_choice(&radix) {
                if digits == all_whole {
                    continue;
                }
                let index = index_of(&radix, &digits);
                let cuts = entries
                    .iter()
                    .zip(&digits)
                    .map(|((entry, ways), digit)| {
                        let cut = if *digit == u64::try_from(ways.len()).unwrap() - 1 {
                            Cut::Whole
                        } else if *entry == Entry::Drain {
                            Cut::NotBegun
                        } else {
                            Cut::After(usize::try_from(*digit).unwrap())
                        };
                        (*entry, cut)
                    })
                    .collect();
                let want = OneFault {
                    clean: *clean,
                    what: What::Slow { hart: *hart, cuts },
                };
                assert_eq!(
                    read(&segment.reader, index),
                    Some(want),
                    "{hart:?} {digits:?}"
                );
            }
        }
    }

    #[test]
    fn no_label_change_of_the_stored_kind_is_in_its_list_twice() {
        let list = List::new(FaultKind::Stored).unwrap();
        let mut seen = HashSet::new();
        let mut labels = 0;
        for index in (0..list.count()).rev() {
            let fault = list.get(index).unwrap();
            match fault.what {
                What::Stored {
                    change: crate::change::Change::Label(_),
                    ..
                } => {
                    labels += 1;
                    assert!(seen.insert(format!("{fault:?}")), "{index}");
                }
                _ => break,
            }
        }
        assert!(labels > 0);
    }
}
