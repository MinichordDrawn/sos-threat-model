//! How a program's piece reads a program's things for the rules, through its store: the
//! round numbers for the program, a hart's own copies of the answers and votes about it,
//! the labels and bytes of its value's slots, the stage, and its fixed things compared with
//! the references. As the kernel's `read`: a word read once, any other small thing copied
//! out twice and, where the two differ, not there; a fixed thing never copied out.
//!
//! A thing not there is handed to the rules as the pattern throughout, which no kind of
//! either scope decodes: an answer or a vote that is absent, a label that names no round.

use super::store::{ProgramFault, ProgramStore};
use crate::read::Out;
use crate::Seen;
use sos_parts::paged::WORD_LEN;
use sos_parts::program::{Fixed, Name};
use sos_rules::view::{Compare, FixedView};
use sos_types::program::{Round, FIXED};
use sos_types::{
    FixedId, Hart, Seat, SlotId, Third, ANSWER_LEN, HARTS, LABEL_LEN, MEMBERS, OBSERVERS, PATTERN,
    SLOTS, VOTE_LEN,
};

/// `WrongLength` unless `name`'s place is `length` bytes.
fn of_length<S: ProgramStore>(name: Name, length: usize) -> Result<(), S::Stop> {
    let place = name.place().length();
    if place == length {
        Ok(())
    } else {
        Err(S::stop(ProgramFault::WrongLength {
            name,
            length: place,
        }))
    }
}

/// The thing of one word at `name`, read once.
pub(super) fn word<S: ProgramStore>(store: &S, name: Name) -> Result<[u8; WORD_LEN], S::Stop> {
    of_length::<S>(name, WORD_LEN)?;
    store.program_word(name)
}

/// The small thing at `name`, of `N` bytes, copied out twice.
pub(super) fn small<S: ProgramStore, const N: usize>(
    store: &S,
    name: Name,
) -> Result<Out<[u8; N]>, S::Stop> {
    const { assert!(N != WORD_LEN, "a thing of one word is read once") };
    of_length::<S>(name, N)?;
    let mut into = [0; N];
    Ok(match store.program_twice(name, &mut into)? {
        Seen::There => Out::There(into),
        Seen::NotThere => Out::NotThere,
    })
}

/// The bytes of a small thing copied out, or the pattern throughout where it is not there.
pub(super) const fn or_pattern<const N: usize>(out: Out<[u8; N]>) -> [u8; N] {
    match out {
        Out::There(bytes) => bytes,
        Out::NotThere => [PATTERN; N],
    }
}

/// The four harts' round numbers for the program, in hart order.
pub(super) fn rounds<S: ProgramStore>(store: &S) -> Result<[Round; HARTS], S::Stop> {
    let mut rounds = [Round::ZERO; HARTS];
    for (hart, round) in Hart::ALL.into_iter().zip(&mut rounds) {
        *round = self::round(store, hart)?;
    }
    Ok(rounds)
}

/// `hart`'s round number for the program.
pub(super) fn round<S: ProgramStore>(store: &S, hart: Hart) -> Result<Round, S::Stop> {
    Ok(Round::decode(&word(store, Name::Round(hart))?))
}

/// `hart`'s own copies of the four first answers of the program's ring, in seat order.
pub(super) fn firsts<S: ProgramStore>(
    store: &S,
    hart: Hart,
) -> Result<[[u8; ANSWER_LEN]; OBSERVERS], S::Stop> {
    let mut all = [[0; ANSWER_LEN]; OBSERVERS];
    for (by, to) in Seat::ALL.into_iter().zip(&mut all) {
        *to = or_pattern(small(store, Name::First { by, copy: hart })?);
    }
    Ok(all)
}

/// `hart`'s own copies of the four second answers of the program's ring, in seat order.
pub(super) fn seconds<S: ProgramStore>(
    store: &S,
    hart: Hart,
) -> Result<[[u8; ANSWER_LEN]; OBSERVERS], S::Stop> {
    let mut all = [[0; ANSWER_LEN]; OBSERVERS];
    for (by, to) in Seat::ALL.into_iter().zip(&mut all) {
        *to = or_pattern(small(store, Name::Second { by, copy: hart })?);
    }
    Ok(all)
}

/// `hart`'s own copies of the OS members' three answers about the program, in member order.
pub(super) fn abouts<S: ProgramStore>(
    store: &S,
    hart: Hart,
) -> Result<[[u8; ANSWER_LEN]; MEMBERS], S::Stop> {
    let mut all = [[0; ANSWER_LEN]; MEMBERS];
    for (by, to) in Third::ALL.into_iter().zip(&mut all) {
        *to = or_pattern(small(store, Name::About { by, copy: hart })?);
    }
    Ok(all)
}

/// `hart`'s own copies of the four votes for the program, in hart order.
pub(super) fn votes<S: ProgramStore>(
    store: &S,
    hart: Hart,
) -> Result<[[u8; VOTE_LEN]; HARTS], S::Stop> {
    let mut all = [[0; VOTE_LEN]; HARTS];
    for (by, to) in Hart::ALL.into_iter().zip(&mut all) {
        *to = or_pattern(small(store, Name::Vote { by, copy: hart })?);
    }
    Ok(all)
}

/// The labels of the value's two slots, in slot order, each `None` where it is not there.
pub(super) fn labels<S: ProgramStore>(
    store: &S,
) -> Result<[Option<[u8; LABEL_LEN]>; SLOTS], S::Stop> {
    let mut all = [None; SLOTS];
    for (slot, to) in SlotId::ALL.into_iter().zip(&mut all) {
        *to = match small(store, Name::Label(slot))? {
            Out::There(bytes) => Some(bytes),
            Out::NotThere => None,
        };
    }
    Ok(all)
}

/// Every comparison a rule of repair or of entering asks of one of a program's fixed
/// things, made where they lie before the rule is asked: the thing with each member's
/// reference, and each two references. A store that stops in one is given back.
#[derive(Clone, Copy, Debug)]
pub(super) struct Compared {
    thing: [bool; MEMBERS],
    references: [[bool; MEMBERS]; MEMBERS],
}

impl Compared {
    /// The comparisons of `fixed`, made by `store`.
    pub(super) fn of<S: ProgramStore>(store: &S, fixed: Fixed) -> Result<Compared, S::Stop> {
        let reference = |member| Name::Reference { member, of: fixed };
        let mut compared = Compared {
            thing: [false; MEMBERS],
            references: [[false; MEMBERS]; MEMBERS],
        };
        for (member, thing) in Third::ALL.into_iter().zip(&mut compared.thing) {
            *thing = store.program_equal(Name::Fixed(fixed), reference(member))?;
        }
        for (a, row) in Third::ALL.into_iter().zip(&mut compared.references) {
            for (b, equal) in Third::ALL.into_iter().zip(row) {
                // A reference is itself, and the store is not asked: on the machine a place is
                // never compared with itself (`records/briefs/133`).
                *equal = a == b || store.program_equal(reference(a), reference(b))?;
            }
        }
        Ok(compared)
    }

    /// The view the kernel's rules of repair and of entering ask, which are the program's
    /// too. The rules read no id: the one a view carries is for its `Debug` alone, and is
    /// the kernel's id of the program's thing's index.
    pub(super) fn view(&self, fixed: Fixed) -> FixedView<'_> {
        let id = FixedId::new(fixed.id().index()).unwrap_or(KERNEL_ID_0);
        FixedView::new(id, self)
    }
}

/// The kernel's id 0, which the kernel's count of ids has: a view's id is read by nothing
/// but its `Debug`.
const KERNEL_ID_0: FixedId = FixedId::of::<0>();

// A program's fixed things have kernel's ids of their index, for a view's `Debug`.
const _: () = assert!(FIXED <= sos_types::FIXED_IDS);

impl Compare for Compared {
    fn thing_equals(&self, member: Third) -> bool {
        *member.pick(&self.thing)
    }

    fn references_equal(&self, a: Third, b: Third) -> bool {
        *b.pick(a.pick(&self.references))
    }
}
