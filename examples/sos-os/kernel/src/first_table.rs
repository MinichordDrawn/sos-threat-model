//! The first table compared before a user piece is entered, every entry of it: the second
//! and last of the two comparisons. `spaces.md`, "Entering user mode"; `harts.md`, "Before
//! any user piece is entered": once the domain's code and page table are found to equal two
//! or more of the references, the kernel compares the whole of its first table with what
//! the build gives for it, and if any entry differs, or the table cannot be read, the piece
//! is not entered and the hart waits for the edge.
//!
//! The entry for the kernel's region, which keeps the trap's way back into the kernel, is
//! one entry of the whole, compared with the rest in the one comparison.
//!
//! What the table is compared with is [`Expected`], made by [`Expected::of`] from the
//! domain's `Agreed` alone, which only the first comparison makes, and only of an
//! [`Enters`]: a user domain the kernel's own hart enters, of the kernel's scope or a piece
//! of the program's (`records/briefs/135`, decided 4), which only [`Enters::of`]
//! makes, from the kernel's own, `routine::Own`, and only for such a domain (`harts.md`,
//! "Before any user piece is entered": a kernel by a type can make an expected table for no
//! other). An `Enters` holds the three entries the table must hold that are not zero: the
//! entry for the kernel's region, made by [`fixed`] from where the kernel's own middle table
//! lies, a number of its own, read from no memory; and the entries for the table's region
//! and the domain's own from `parts`, worked out by the build, [`FROM_PARTS`]. Every other
//! entry is zero. `Expected::of` is handed no memory, so it cannot take a value from the
//! table it is compared with, nor from anything boot wrote. [`compared`] holds the domain's
//! first table, where it lies, through the kernel's own page table, which maps every user
//! domain's page table to it, to the expected bytes, the whole page in one comparison of
//! fixed length; `compare`, built for the tests alone, does the same for bytes a test's
//! double holds. Where they are the same, each gives an [`Admitted`], what the way in takes,
//! which nothing else makes: so a user piece is entered only on both comparisons, in their
//! order.
//!
//! The words from `parts` are worked out when the kernel is built and not at each entry:
//! working out a domain's page table from `parts` reads the leave of every page, and on the
//! machine, in the unoptimised build, that took up to nine tenths of a slice before every
//! user piece. Spending a few words of the image on them removes that. Which of them a
//! kernel holds is worked out as it is compiled, from which hart it is, by
//! [`entered_by`]: the words of the domains its hart does not enter are read by nothing it
//! runs, so the compiler leaves them out of its image.
//!
//! The way into user mode takes from an [`Admitted`] seven words, each a type of its own,
//! [`leaving`]'s, laid in the register the first code page reads it from.

pub mod leaving;

use crate::agreed::Agreed;
use crate::mode::User;
use crate::routine::Own;
use crate::satp::PAGE_SHIFT;
use crate::way_in::Registers;
use sos_pages::pages::{equal_to, Pages};
use sos_pages::place::Place;
use sos_parts::address::{Region, ENTRY_LEN};
use sos_parts::domain::{PROGRAM_DOMAINS, USER_DOMAINS};
use sos_parts::page::PAGE_LEN;
use sos_parts::page_table::ROOT;
use sos_parts::program::Piece;
use sos_parts::tables::{StepRow, STEP_TABLE};
use sos_types::{Hart, Seat, Side};

/// How many low bits of an entry are its flags: its page number lies above them. The
/// privileged specification's Sv39 page-table entry.
const FLAGS_LEN: u32 = 10;

/// An entry's bit that says it is valid. An entry that points at a lower table has no
/// other flag: not readable, not writable, not runnable, and so not a leaf.
const VALID: u64 = 1 << 0;

/// The entry for the kernel's region in every first table: valid, and pointing at the
/// kernel's middle table, which lies at `middle` in the machine's memory. A `middle` too
/// large for an entry gives a word that no first table holds, so nothing is entered.
pub const fn fixed(middle: u64) -> u64 {
    middle.wrapping_shr(PAGE_SHIFT).wrapping_shl(FLAGS_LEN) | VALID
}

/// The entries of a user domain's first table that `parts` gives it, for the table's region
/// and for its own: each a pointer to a lower table of the domain's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FromParts {
    /// The entry for the table's region.
    pub table: u64,
    /// The entry for the domain's own region.
    pub own: u64,
}

/// How many user domains a hart may enter, of either scope: the kernel's scope's and the
/// program's pieces', in the order of `Domain::entered`.
pub const ENTERED: usize = USER_DOMAINS + PROGRAM_DOMAINS;

/// For every user domain, in the order of `Domain::entered`, the entries `parts` gives its
/// first table, with its own row alone, as boot builds it: written by the build, `build.rs`,
/// from `parts` when the kernel is built, and worked out again by nothing on the machine. A
/// list of any other length does not build. A kernel reads it only as it is compiled, by
/// [`entered_by`], so its image holds the words of its own hart's domains alone, which
/// nothing writes.
pub const FROM_PARTS: [FromParts; ENTERED] = include!(concat!(env!("OUT_DIR"), "/first_tables.rs"));

/// For each user domain, at its place in `Domain::entered`, the entries [`FROM_PARTS`]
/// gives its first table where `hart` enters it, and none where another hart does: what
/// `routine::Own` holds of `hart`'s domains. A `const fn`, so a kernel works it out as it
/// is compiled, from which hart it is, and the words of the other harts' domains are read by
/// nothing it runs.
pub(crate) const fn entered_by(hart: Hart) -> [Option<FromParts>; ENTERED] {
    let mut entered = [None; ENTERED];
    let mut slots: &mut [Option<FromParts>] = &mut entered;
    let mut parts: &[FromParts] = &FROM_PARTS;
    let mut number = 0;
    while let ([slot, slots_after @ ..], [words, parts_after @ ..]) = (slots, parts) {
        if let Some(by) = entering(number) {
            if by.index() == hart.index() {
                *slot = Some(*words);
            }
        }
        slots = slots_after;
        parts = parts_after;
        number = number.saturating_add(1);
    }
    entered
}

/// The hart that enters the user domain at place `number` of `Domain::entered`, or `None`
/// past the last: `Domain::entered_by`, said by the domain's place, so that it can be
/// worked out as a kernel is compiled. The order is `Domain::entered`': the observers in
/// seat order, each entered by the hart that carries it, then each step of the step table,
/// in table order, on each side in the order of `Side::ALL`, each entered by the hart that
/// does it, then each piece of the program in the order of its pieces, each entered by the
/// hart its piece names. A test holds the two to each other for every place.
const fn entering(number: usize) -> Option<Hart> {
    let mut left = number;
    let mut seats: &[Seat] = &Seat::ALL;
    while let [seat, after @ ..] = seats {
        match left.checked_sub(1) {
            None => return Some(seat.hart()),
            Some(less) => left = less,
        }
        seats = after;
    }
    let mut rows: &[StepRow] = &STEP_TABLE;
    while let [row, after @ ..] = rows {
        let mut sides: &[Side] = &Side::ALL;
        while let [side, sides_after @ ..] = sides {
            match left.checked_sub(1) {
                None => return Some(row.hart(*side)),
                Some(less) => left = less,
            }
            sides = sides_after;
        }
        rows = after;
    }
    let mut pieces: &[Piece] = &Piece::ALL;
    while let [piece, after @ ..] = pieces {
        match left.checked_sub(1) {
            None => return Some(piece.hart()),
            Some(less) => left = less,
        }
        pieces = after;
    }
    None
}

/// A user domain this kernel's hart enters, with the three entries its first table must
/// hold that are not zero: what an [`Expected`] is made from, through the domain's
/// `Agreed`, and from nothing else. Made only by [`Enters::of`], and only for a domain the
/// hart of the kernel's own `Own` enters, so a kernel can make an expected table for no
/// other:
///
/// ```compile_fail,E0451
/// use sos_kernel::first_table::Enters;
/// use sos_kernel::mode::User;
///
/// fn by_hand(user: User) -> Enters {
///     Enters { user, kernel: 0, table: 0, own: 0 }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Enters {
    user: User,
    /// The entry for the kernel's region: the kernel's own middle table's, by [`fixed`].
    kernel: u64,
    /// The entry for the table's region, `parts`'.
    table: u64,
    /// The entry for the domain's own region, `parts`'.
    own: u64,
}

impl Enters {
    /// `user`, if the hart whose kernel `own` is enters it: with the entry for the kernel's
    /// region made from where that kernel's own middle table lies, and the entries `own`
    /// holds from `parts` for the other two. `None` for a domain another hart enters, of
    /// which `own` holds no words.
    pub fn of(own: &Own, user: User) -> Option<Enters> {
        let number = user.number()?;
        let words = (*own.entered().get(number)?)?;
        Some(Enters {
            user,
            kernel: fixed(own.handed().middle),
            table: words.table,
            own: words.own,
        })
    }

    /// The user domain.
    pub const fn user(&self) -> User {
        self.user
    }

    /// The word entry `index` of the domain's first table must hold: one of the three, or
    /// zero.
    fn word(&self, index: usize) -> u64 {
        match Region::ALL
            .into_iter()
            .find(|region| region.entry() == index)
        {
            Some(Region::Kernel) => self.kernel,
            Some(Region::Table) => self.table,
            Some(Region::Own) => self.own,
            None => 0,
        }
    }
}

/// The bytes a user domain's first table must hold, every entry low byte first, as the
/// machine reads them, with the domain and the registers to enter it, all taken from its
/// `Agreed`, which `of` uses up. The registers are kept here, and not reached through a
/// call when the comparison finds the same: that keeps the stretch from that answer to the
/// leaving as short as it was. Made only by [`Expected::of`], from that agreement, so the
/// first table cannot be compared before the references:
///
/// ```compile_fail,E0308
/// use sos_kernel::first_table::Expected;
/// use sos_kernel::mode::User;
///
/// fn before_the_references(user: User) -> Expected {
///     Expected::of(user)
/// }
/// ```
///
/// and it is handed no number, so the entry for the kernel's region is the one the
/// agreement's [`Enters`] holds, made from the kernel's own numbers, and no other:
///
/// ```compile_fail,E0061
/// use sos_kernel::agreed::Agreed;
/// use sos_kernel::first_table::Expected;
///
/// fn another_middle_table(agreed: Agreed, middle: u64) -> Expected {
///     Expected::of(agreed, middle)
/// }
/// ```
///
/// What the second comparison makes, which the way in takes, is not made by hand:
///
/// ```compile_fail,E0451
/// use sos_kernel::first_table::Admitted;
/// use sos_kernel::way_in::Registers;
///
/// fn by_hand(registers: Registers) -> Admitted {
///     Admitted { registers }
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Expected {
    user: User,
    registers: Registers,
    bytes: [u8; PAGE_LEN],
}

impl Expected {
    /// What the first table of the domain `agreed` is for must hold, every entry, as the
    /// [`Enters`] it was agreed of says:
    ///
    /// - The entry for the kernel's region: [`fixed`] from where the kernel's own middle
    ///   table lies.
    /// - The entries for the table's region and the domain's own: [`FROM_PARTS`], `parts`'.
    /// - Every other entry: zero.
    ///
    /// Every entry of the page is written, from its place, so there is no case of an entry
    /// left out.
    pub fn of(agreed: Agreed) -> Expected {
        let (enters, registers) = (agreed.enters(), agreed.registers());
        let mut bytes = [0; PAGE_LEN];
        let (entries, _) = bytes.as_chunks_mut::<ENTRY_LEN>();
        for (index, entry) in entries.iter_mut().enumerate() {
            *entry = enters.word(index).to_le_bytes();
        }
        Expected {
            user: enters.user(),
            registers,
            bytes,
        }
    }

    /// The user domain whose first table this is: the one that agreed.
    pub const fn user(&self) -> User {
        self.user
    }

    /// Its bytes: every entry, low byte first.
    pub const fn bytes(&self) -> &[u8; PAGE_LEN] {
        &self.bytes
    }
}

/// What the way into user mode takes: the registers to enter a user domain whose code and
/// page table each equal two or more of the references, by the first comparison, and whose
/// first table, compared after, is the one the build gives, by the second. Made only by
/// [`compared`], and in the tests by `compare`, from an [`Expected`], which is made only
/// from an `Agreed`.
///
/// It is neither `Copy` nor `Clone`, so the way in uses it up and nothing keeps one for a
/// second entry: every entry is made with one made anew, by both comparisons, before it.
///
/// ```compile_fail,E0382
/// use sos_kernel::first_table::Admitted;
///
/// fn twice(admitted: Admitted) -> (Admitted, Admitted) {
///     (admitted, admitted)
/// }
/// ```
///
/// ```compile_fail,E0599
/// use sos_kernel::first_table::Admitted;
///
/// fn kept(admitted: &Admitted) -> Admitted {
///     admitted.clone()
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Admitted {
    registers: Registers,
}

impl Admitted {
    /// The registers to enter the domain with.
    pub const fn registers(&self) -> &Registers {
        &self.registers
    }
}

/// Compares the first table of the domain `expected` is for, every entry, with `expected`,
/// where the table lies in `pages`, through the kernel's own page table: one comparison of
/// the whole page, with bytes the kernel owns. A table that cannot be read differs.
///
/// Offered for inlining into the machine's half, a crate of its own: there the registers
/// an `Admitted` holds are written once, straight into what the way in is handed, where a
/// call writes them into the answer and then again; that second copy made the stretch
/// between this comparison and the leaving longer than it was before the comparison with
/// the references came first.
#[inline]
pub fn compared(pages: &dyn Pages, expected: &Expected) -> Compared {
    let same = Place::of_table(expected.user().domain(), ROOT)
        .and_then(|place| equal_to(pages, place, expected.bytes()).ok());
    match same {
        Some(true) => Compared::Same(Admitted {
            registers: expected.registers,
        }),
        Some(false) | None => Compared::Differs,
    }
}

/// What the comparison found.
///
/// Outside the tests, an answer with an [`Admitted`] in it comes only from the table where
/// it lies: there is no way to hold the expected bytes up to themselves.
///
/// ```compile_fail,E0425
/// use sos_kernel::first_table::{compare, Compared, Expected};
///
/// fn without_reading_the_table(expected: &Expected) -> Compared {
///     compare(Some(expected.bytes()), expected)
/// }
/// ```
///
/// It carries an [`Admitted`] to the order of acts, so it is not copied either:
///
/// ```compile_fail,E0382
/// use sos_kernel::first_table::Compared;
///
/// fn twice(compared: Compared) -> (Compared, Compared) {
///     (compared, compared)
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub enum Compared {
    /// The table is the one expected, every entry: the piece may be entered, with this.
    Same(Admitted),
    /// An entry differs, or the table could not be read: the piece is not entered.
    Differs,
}

/// Compares the bytes of a first table `held`, which the caller owns, if they could be
/// read, with the `expected`: what a test's double of the machine compares. Built for the
/// tests alone, so that no build for the machine can make an [`Admitted`] from bytes that
/// were not read from the table where it lies.
#[cfg(test)]
pub(crate) fn compare(held: Option<&[u8]>, expected: &Expected) -> Compared {
    if held == Some(expected.bytes()) {
        Compared::Same(Admitted {
            registers: expected.registers,
        })
    } else {
        Compared::Differs
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
