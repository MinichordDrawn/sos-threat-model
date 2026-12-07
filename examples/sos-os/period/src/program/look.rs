//! The looks about a program, as pieces: the OS member's entry for it, and its ring's first
//! and second. `programs.md`, "The bare ring".
//!
//! Each is made once in a period, held by the last copy of its own answer, as a kernel's
//! look is; the rule of `rules::program::looks` gives the answer from what the piece reads;
//! and the piece writes it four times, once for each hart, H0 to H3. The OS member's entry
//! reads the round its own hart holds for the program, and compares each of the program's
//! fixed things with its own reference, and each of its references with that of the member
//! it checks, where they lie.

use super::read::{self, Compared};
use super::store::{write, ProgramStore, Running};
use crate::writes::LAST;
use crate::Period;
use sos_parts::program::{Fixed, Name};
use sos_rules::once::Once;
use sos_rules::program::{looks, once};
use sos_types::program::{Verdict, FIXED};
use sos_types::{Hart, Seat, Shape, Third, ANSWER_LEN};

/// Writes `bytes` to each hart's copy, `copy` naming each, H0 to H3.
fn to_each_hart<S: ProgramStore>(
    store: &mut S,
    running: &Running,
    copy: impl Fn(Hart) -> Name,
    bytes: &[u8],
) -> Result<(), S::Stop> {
    for hart in Hart::ALL {
        write(store, running, copy(hart), bytes)?;
    }
    Ok(())
}

/// The OS member `me`'s entry for the program in `now`, unless made whole already: its
/// verdict, or `None`.
pub(super) fn about<S: ProgramStore>(
    store: &mut S,
    running: &Running,
    now: Period,
    me: Third,
) -> Result<Option<Verdict>, S::Stop> {
    let now = now.tick();
    let last = read::or_pattern(read::small::<S, ANSWER_LEN>(
        store,
        Name::About { by: me, copy: LAST },
    )?);
    if once::about(now, &last) == Once::Made {
        return Ok(None);
    }
    let held = read::round(store, Seat::Member(me).hart())?;
    let mut things = [false; FIXED];
    let mut references = [false; FIXED];
    for ((fixed, thing), reference) in Fixed::all().zip(&mut things).zip(&mut references) {
        let mine = Name::Reference {
            member: me,
            of: fixed,
        };
        let checked = Name::Reference {
            member: me.checks(),
            of: fixed,
        };
        *thing = store.program_equal(Name::Fixed(fixed), mine)?;
        *reference = store.program_equal(mine, checked)?;
    }
    let given = looks::about(now, held, &things, &references);
    let copy = |hart| Name::About { by: me, copy: hart };
    to_each_hart(store, running, copy, &given.encode())?;
    Ok(Some(given.verdict()))
}

/// The first look of the program's ring's observer in `seat`, of shape `shape`, in `now`,
/// unless made whole already.
pub(super) fn first<S: ProgramStore>(
    store: &mut S,
    running: &Running,
    now: Period,
    shape: Shape,
    seat: Seat,
) -> Result<Option<Verdict>, S::Stop> {
    let now = now.tick();
    let last = read::or_pattern(read::small::<S, ANSWER_LEN>(
        store,
        Name::First {
            by: seat,
            copy: LAST,
        },
    )?);
    if once::first(now, &last) == Once::Made {
        return Ok(None);
    }
    let given = looks::first(shape, now, &read::rounds(store)?, &read::labels(store)?);
    let copy = |hart| Name::First {
        by: seat,
        copy: hart,
    };
    to_each_hart(store, running, copy, &given.encode())?;
    Ok(Some(given.verdict()))
}

/// The second look of the program's ring's observer in `seat`, of shape `shape`, in `now`,
/// unless made whole already.
pub(super) fn second<S: ProgramStore>(
    store: &mut S,
    running: &Running,
    now: Period,
    shape: Shape,
    seat: Seat,
) -> Result<Option<Verdict>, S::Stop> {
    let now = now.tick();
    let last = read::or_pattern(read::small::<S, ANSWER_LEN>(
        store,
        Name::Second {
            by: seat,
            copy: LAST,
        },
    )?);
    if once::second(now, &last) == Once::Made {
        return Ok(None);
    }
    let given = looks::second(shape, now, &read::rounds(store)?, &read::labels(store)?);
    let copy = |hart| Name::Second {
        by: seat,
        copy: hart,
    };
    to_each_hart(store, running, copy, &given.encode())?;
    Ok(Some(given.verdict()))
}

/// Whether the program's piece `piece`'s code and its page table each equal two or more of
/// the OS members' references of them: the kernel's rule of entering, `may_enter`, which a
/// program's piece is entered by too.
pub(super) fn may_enter<S: ProgramStore>(
    store: &S,
    piece: sos_parts::program::Piece,
) -> Result<bool, S::Stop> {
    let mut views = piece.fixed();
    let (Some(code), Some(table)) = (views.next(), views.next()) else {
        return Ok(false);
    };
    let (code_held, table_held) = (Compared::of(store, code)?, Compared::of(store, table)?);
    let may = sos_rules::repair::may_enter(&code_held.view(code), &table_held.view(table));
    Ok(may == sos_rules::repair::MayEnter::Yes)
}
