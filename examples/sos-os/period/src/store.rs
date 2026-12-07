//! The store a piece runs over, and the one write. `protocol.md`, "Everything that is
//! stored", the column "Its one writer"; `design.md`, "What the system controls", who may
//! write; `harts.md`, "No reference into the pages".
//!
//! A store is what a piece needs of memory and no more, and it lends no memory, to read or
//! to write: it hands out copies and answers. A thing of one word, a round number or a
//! stage's period, is read once, by [`Store::word`]. Any other small thing is copied out to
//! memory the reader owns, twice, by [`Store::twice`], and two copies that differ are a
//! thing that is not there, [`Seen::NotThere`]. A piece of code, a page table or a
//! reference of one is never copied out: [`Store::equal`] compares two of them where they
//! lie, and [`Store::copy`] copies one to another where both lie. The layout says how long
//! each name is.
//!
//! A store's write takes a [`Writing`]: the writer, the place and the bytes, as one thing,
//! which only [`write`] here makes, after two checks: that the running piece's writer may
//! write the name in the piece's phase, as `Name::written_by` in `parts` says, and that the
//! bytes are the place's length in the store's layout. The `Writing` borrows the bytes, so a
//! store that kept one could not use it with other bytes, nor past the write it was handed
//! for.
//!
//! A store's copy takes a [`Copying`]: the writer, the place copied from and the place
//! written, which only [`copy`] here makes, after the same one-writer check on the place
//! written and a check that the two places are one length in the store's layout. The store
//! writes the one place from the other where they lie, whole, in one call: no piece holds
//! the bytes between, so a real thing on the machine, a run of pages, is copied back with
//! nothing on a stack. `spaces.md`, "Code and page tables become real", says a copy back is
//! "one write of the whole thing, through the one routine". On the machine's pages it is
//! `write`'s copy, a routine beside the one write that stores as it does, a word at a time
//! in rising order of address, and asks for order once when the thing is whole.
//!
//! The piece a write is made as is the piece that is running: [`write`] takes the
//! [`Running`] that `run` makes for the piece it was asked to run, and nothing else makes
//! one. Who writes is that piece's domain, worked out from the piece. Neither check is
//! public: a caller has a piece run, and the piece writes.
//!
//! A store has a way in, [`Store::way_in`], as it has a way out for the send's rows: the
//! one place typed bytes come into the system, asked once by H0's drain (`edge.md`,
//! "Input"). It writes into bytes the drain owns and answers how many it wrote, a bare
//! number the drain holds to sixteen. In the simulator it is the device, the bytes typed
//! and not yet drained; on the machine, the firmware's read, one call (`records/briefs/113`).
use crate::run::Running;
use crate::{Fault, Piece};
use sos_parts::input::TYPED;
use sos_parts::layout::Layout;
use sos_parts::map::{Name, Writer};
use sos_parts::paged::WORD_LEN;

/// What a piece needs of memory: copies and answers, never a reference into it.
pub trait Store {
    /// What stops a piece: any fault of `period`'s, and whatever the store refuses for
    /// reasons of its own. A piece that meets one makes no further write.
    type Stop: From<Fault>;

    /// How long each name is in this store's memory: the simulator's packed run, or the
    /// machine's pages. Every read and every write is held to it.
    type Layout: Layout;

    /// The thing of one word at `name`, a round number or a stage's period, loaded once,
    /// whole. Its place is one word in the store's layout: the reader held it to that.
    fn word(&self, name: Name) -> Result<[u8; WORD_LEN], Self::Stop>;

    /// Copies the small thing at `name` out into `into`, memory the reader owns and as long
    /// as the place in the store's layout, twice: the second copy begun after the first has
    /// ended, with the machine asked for that order between them, and compared word for
    /// word with the first. [`Seen::There`] if they agree, and then `into` holds the thing;
    /// [`Seen::NotThere`] if they differ, and then `into` holds no thing.
    fn twice(&self, name: Name, into: &mut [u8]) -> Result<Seen, Self::Stop>;

    /// Whether the two pieces of code, page tables or references at `a` and `b`, one
    /// length in the store's layout, are equal, byte for byte, compared where they lie.
    fn equal(&self, a: Name, b: Name) -> Result<bool, Self::Stop>;

    /// Makes `writing`: its bytes at its place. They are the place's length: the one write
    /// held them to it before the store was reached. A store may refuse a write for
    /// reasons of its own.
    fn write(&mut self, writing: Writing<'_>) -> Result<(), Self::Stop>;

    /// Makes `copying`: the bytes at its source written whole at its place, from where they
    /// lie, as one write. The two are one length in the store's layout: the one copy held
    /// them to it before the store was reached. A store may refuse a copy for reasons of
    /// its own.
    fn copy(&mut self, copying: Copying) -> Result<(), Self::Stop>;

    /// The way in, asked once for up to sixteen typed bytes into `into`, which the asker
    /// owns and has filled with zeros: how many it wrote there, from the first byte. The
    /// answer is the way in's own, and may be more than was asked, which the asker refuses.
    /// What it was not asked for it keeps. A store may refuse for reasons of its own.
    fn way_in(&mut self, into: &mut [u8; TYPED]) -> Result<usize, Self::Stop>;
}

/// What a copy out made twice came to: the two copies agree, and the reader holds the
/// thing; or they differ, and the thing is not there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum Seen {
    /// The two copies agree, word for word.
    There,
    /// The two copies differ: the thing is not there.
    NotThere,
}

/// A write the one write has let through: by this writer, at this place, these bytes.
/// Only the one write makes one, and it borrows the bytes, so it is good for the one
/// write it was made for. A store cannot keep one past the write it is handed for:
///
/// ```compile_fail
/// use sos_parts::layout::Packed;
/// use sos_parts::map::Name;
/// use sos_period::{Copying, Fault, Seen, Store, Writing};
/// struct Keeping<'k> {
///     kept: Option<Writing<'k>>,
/// }
/// impl<'k> Store for Keeping<'k> {
///     type Stop = Fault;
///     type Layout = Packed;
///     fn word(&self, _: Name) -> Result<[u8; 8], Fault> {
///         Ok([0; 8])
///     }
///     fn twice(&self, _: Name, _: &mut [u8]) -> Result<Seen, Fault> {
///         Ok(Seen::NotThere)
///     }
///     fn equal(&self, _: Name, _: Name) -> Result<bool, Fault> {
///         Ok(false)
///     }
///     fn write(&mut self, writing: Writing<'_>) -> Result<(), Fault> {
///         self.kept = Some(writing);
///         Ok(())
///     }
///     fn copy(&mut self, _: Copying) -> Result<(), Fault> {
///         Ok(())
///     }
///     fn way_in(&mut self, _: &mut [u8; 16]) -> Result<usize, Fault> {
///         Ok(0)
///     }
/// }
/// ```
///
/// and its twin, which keeps only the name, builds:
///
/// ```
/// use sos_parts::layout::Packed;
/// use sos_parts::map::Name;
/// use sos_period::{Copying, Fault, Seen, Store, Writing};
/// struct Keeping {
///     kept: Option<Name>,
/// }
/// impl Store for Keeping {
///     type Stop = Fault;
///     type Layout = Packed;
///     fn word(&self, _: Name) -> Result<[u8; 8], Fault> {
///         Ok([0; 8])
///     }
///     fn twice(&self, _: Name, _: &mut [u8]) -> Result<Seen, Fault> {
///         Ok(Seen::NotThere)
///     }
///     fn equal(&self, _: Name, _: Name) -> Result<bool, Fault> {
///         Ok(false)
///     }
///     fn write(&mut self, writing: Writing<'_>) -> Result<(), Fault> {
///         self.kept = Some(writing.name());
///         Ok(())
///     }
///     fn copy(&mut self, _: Copying) -> Result<(), Fault> {
///         Ok(())
///     }
///     fn way_in(&mut self, _: &mut [u8; 16]) -> Result<usize, Fault> {
///         Ok(0)
///     }
/// }
/// ```
#[derive(Debug)]
pub struct Writing<'b> {
    by: Writer,
    name: Name,
    bytes: &'b [u8],
}

impl<'b> Writing<'b> {
    /// Who writes: the writer of the piece that writes.
    pub const fn by(&self) -> Writer {
        self.by
    }

    /// The place written.
    pub const fn name(&self) -> Name {
        self.name
    }

    /// The bytes written: the place's length.
    pub const fn bytes(&self) -> &'b [u8] {
        self.bytes
    }
}

/// A copy the one copy has let through: by this writer, from this place, to that one. Only
/// the one copy makes one, and it is neither `Clone` nor `Copy`, so it is good for the one
/// copy it was made for.
#[derive(Debug)]
pub struct Copying {
    by: Writer,
    from: Name,
    to: Name,
}

impl Copying {
    /// Who writes: the writer of the piece that copies.
    pub const fn by(&self) -> Writer {
        self.by
    }

    /// The place copied from.
    pub const fn from(&self) -> Name {
        self.from
    }

    /// The place written.
    pub const fn to(&self) -> Name {
        self.to
    }
}

/// The one-writer check: `piece` may write `name` only if its writer may write the name in
/// its phase, and it is not the send, which writes nothing stored. Gives the writer, or
/// `Refused`.
///
/// The send is H0's kernel's in the work phase, whose writer may write side A's stage and
/// its period there; it is run with a store it may only read and no `Running`, so it has no
/// way to write, and it is refused here as well.
fn one_writer(piece: Piece, name: Name) -> Result<Writer, Fault> {
    let by = piece.writer();
    if piece != Piece::Send && name.written_by(piece.phase(), by) {
        Ok(by)
    } else {
        Err(Fault::Refused { by, name })
    }
}

/// Writes `bytes` at `name` as the piece `running` is: the one-writer check, then the
/// length of the bytes against the place's in the store's layout, then the store. The one
/// way a piece writes bytes it holds.
pub(crate) fn write<S: Store>(
    store: &mut S,
    running: &Running,
    name: Name,
    bytes: &[u8],
) -> Result<(), S::Stop> {
    let by = one_writer(running.piece(), name)?;
    if bytes.len() != S::Layout::length(name) {
        return Err(Fault::WrongLength {
            name,
            length: bytes.len(),
        }
        .into());
    }
    store.write(Writing { by, name, bytes })
}

/// Copies `from` to `to` as the piece `running` is: the one-writer check on `to`, then the
/// two places held to one length in the store's layout, then the store. The one way a
/// piece writes a place from another without holding the bytes.
pub(crate) fn copy<S: Store>(
    store: &mut S,
    running: &Running,
    from: Name,
    to: Name,
) -> Result<(), S::Stop> {
    let by = one_writer(running.piece(), to)?;
    let length = S::Layout::length(from);
    if length != S::Layout::length(to) {
        return Err(Fault::WrongLength { name: to, length }.into());
    }
    store.copy(Copying { by, from, to })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::piece::pieces_of;
    use crate::plain::{Plain, Stop};
    use crate::run::running;
    use crate::schedule;
    use sos_parts::layout::Packed;
    use sos_parts::tables::Doing;
    use sos_types::{Hart, Phase};

    /// Every piece of every entry.
    fn pieces() -> impl Iterator<Item = Piece> {
        schedule().flat_map(pieces_of)
    }

    #[test]
    fn the_one_writer_lets_through_exactly_what_the_map_gives_the_piece_s_writer_but_the_send() {
        for piece in pieces() {
            for name in Name::all() {
                let by = piece.writer();
                let got = one_writer(piece, name);
                if piece != Piece::Send && name.written_by(piece.phase(), by) {
                    assert_eq!(got, Ok(by));
                } else {
                    assert_eq!(got, Err(Fault::Refused { by, name }), "{piece:?} {name:?}");
                }
            }
        }
    }

    #[test]
    fn every_name_is_written_by_its_one_writer_s_pieces_alone_but_the_stage_s_bytes_by_two() {
        for piece in pieces() {
            for name in Name::all() {
                let allowed = one_writer(piece, name).is_ok();
                let phase = piece.phase();
                let want = piece != Piece::Send
                    && match name {
                        Name::Stage(doing) => {
                            phase == Phase::Work
                                && (piece == Piece::CheckAndFill(doing)
                                    || piece == Piece::Copy(doing)
                                    || piece == Piece::Step(doing))
                        }
                        Name::StagePeriod(doing) => {
                            phase == Phase::Work
                                && (piece == Piece::CheckAndFill(doing)
                                    || piece == Piece::Copy(doing))
                        }
                        // `edge.md`, "Input": H0's kernel, in the in slice, whose phase is
                        // the first look's.
                        Name::Input(_) => {
                            phase == Phase::FirstLook && piece.writer() == Writer::Kernel(Hart::H0)
                        }
                        _ => {
                            name.writer(phase) != Writer::Nobody
                                && name.writer(phase) == piece.writer()
                        }
                    };
                assert_eq!(allowed, want, "{piece:?} {name:?}");
            }
        }
    }

    #[test]
    fn every_phase_and_every_domain_is_met_by_the_one_writer_test() {
        for phase in Phase::ALL {
            assert!(pieces().any(|piece| piece.phase() == phase), "{phase:?}");
        }
        assert!(pieces().any(|piece| matches!(piece.writer(), Writer::Step(_))));
        assert!(pieces().any(|piece| matches!(piece.writer(), Writer::Observer(_))));
        assert!(pieces().any(|piece| matches!(piece.writer(), Writer::Kernel(_))));
    }

    #[test]
    fn a_write_refused_by_the_one_writer_never_reaches_the_store() {
        let this = running(Piece::Record(Hart::H1));
        let name = Name::Round(Hart::H2);
        let mut store = Plain::zero();
        let before = store.clone();
        assert_eq!(
            write(&mut store, &this, name, &[1; 8]),
            Err(Stop::Fault(Fault::Refused {
                by: Writer::Kernel(Hart::H1),
                name
            }))
        );
        assert_eq!(store, before);
        assert_eq!(store.tried(), 0);
    }

    #[test]
    fn a_write_of_the_wrong_length_never_reaches_the_store() {
        for piece in pieces() {
            let this = running(piece);
            for name in Name::all().filter(|name| one_writer(piece, *name).is_ok()) {
                let length = name.place().length();
                for wrong in [0, length - 1, length + 1] {
                    let mut store = Plain::zero();
                    assert_eq!(
                        write(&mut store, &this, name, &[7; 128][..wrong]),
                        Err(Stop::Fault(Fault::WrongLength {
                            name,
                            length: wrong
                        })),
                        "{piece:?} {name:?}"
                    );
                    assert_eq!(store.tried(), 0, "{piece:?} {name:?}");
                    assert_eq!(store, Plain::zero());
                }
            }
        }
    }

    #[test]
    fn a_write_reaches_the_store_with_its_writer_place_and_bytes_together() {
        let this = running(Piece::Record(Hart::H2));
        let name = Name::Round(Hart::H2);
        let mut store = Plain::zero();
        assert_eq!(write(&mut store, &this, name, &[3; 8]), Ok(()));
        assert!(store.writes().eq([(Writer::Kernel(Hart::H2), name)]));
        assert_eq!(store.read(name).unwrap(), [3; 8]);
    }

    /// A name of the same length as `to` in the packed layout, another if there is one: a
    /// copy from it to `to` is of one length, so the one-writer check alone can refuse it.
    fn of_its_length(to: Name) -> Name {
        Name::all()
            .find(|from| *from != to && Packed::length(*from) == Packed::length(to))
            .unwrap_or(to)
    }

    #[test]
    fn a_copy_by_any_piece_but_its_target_s_one_writer_is_refused_and_never_reaches_the_store() {
        let mut refused = 0;
        for piece in pieces() {
            let this = running(piece);
            for to in Name::all().filter(|name| one_writer(piece, *name).is_err()) {
                let from = of_its_length(to);
                let mut store = Plain::zero();
                assert_eq!(
                    copy(&mut store, &this, from, to),
                    Err(Stop::Fault(Fault::Refused {
                        by: piece.writer(),
                        name: to
                    })),
                    "{piece:?} {from:?} {to:?}"
                );
                assert_eq!(store.tried(), 0, "{piece:?} {to:?}");
                assert_eq!(store, Plain::zero(), "{piece:?} {to:?}");
                refused += 1;
            }
        }
        assert!(refused > 0);
    }

    #[test]
    fn a_copy_of_two_lengths_is_refused_at_period_s_own_check_and_never_reaches_the_store() {
        let mut refused = 0;
        for piece in pieces() {
            let this = running(piece);
            for to in Name::all().filter(|name| one_writer(piece, *name).is_ok()) {
                let others = Name::all().filter(|from| Packed::length(*from) != Packed::length(to));
                for from in others {
                    let mut store = Plain::zero();
                    assert_eq!(
                        copy(&mut store, &this, from, to),
                        Err(Stop::Fault(Fault::WrongLength {
                            name: to,
                            length: Packed::length(from)
                        })),
                        "{piece:?} {from:?} {to:?}"
                    );
                    assert_eq!(store.tried(), 0, "{piece:?} {from:?} {to:?}");
                    assert_eq!(store, Plain::zero(), "{piece:?} {from:?} {to:?}");
                    refused += 1;
                }
            }
        }
        assert!(refused > 0);
    }

    #[test]
    fn a_step_writes_its_own_stage_and_no_other() {
        for doing in Doing::all() {
            for other in Doing::all() {
                let allowed = one_writer(Piece::Step(doing), Name::Stage(other)).is_ok();
                assert_eq!(allowed, doing == other, "{doing:?} {other:?}");
            }
        }
    }
}
