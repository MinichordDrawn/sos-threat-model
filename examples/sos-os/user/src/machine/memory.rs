//! A program's pages, as the machine reaches them: through the domain's own page table, at
//! each page's one address in the table's region. `spaces.md`, "Code and page tables become
//! real": a user piece's view is the table's region alone, and what its page table does not
//! give is refused by the machine and ends the piece; "Addresses"; `harts.md`, "No
//! reference into the pages" and "A stray write, on four harts".
//!
//! A [`Reach`] is the program's one way to its pages: `write`'s `Shared` for each of the
//! table's region's stretches, one for each block that holds places, block 0's, block 1's,
//! each hart's and the machine's program's two, each made from its stretch, where it begins,
//! by `pages`' `Stretches::of`. Only this module makes one, and [`with`] lends it, once, to the
//! program's work. It lends no memory: what it gives for a place is where the place lies,
//! made only by `Stretches::lying`, in the place's own stretch; and every load and store of
//! it is `write`'s, by the machine's atomic word and byte. This module holds one `unsafe`
//! block, which says where the pages lie, and no other.

use sos_pages::apart::Apart;
use sos_pages::pages::{Key, Lying, Pages, Stretches};
use sos_pages::place::{Place, Stretch, View};
use sos_pages::Shared;
use sos_user::ending::Ending;

/// The program's pages through the table's region. Made only here.
struct Reach {
    pages: Stretches<'static>,
}

/// `stretch` through the table's region, or `None` where `write` refuses where it begins,
/// which the layout never gives.
fn stretch(stretch: Stretch) -> Option<Shared<'static>> {
    // SAFETY: `Shared::at`'s three conditions, for a program, on one hart or on four.
    // - Places only. `stretch.length()` bytes from `View::Table.first(stretch)` are the
    //   pages of one block of the order that are not boot's in the table's region, from the
    //   first to its last, with nothing between them, each page at its one address there,
    //   which `parts` lays out from the same order; the domain's page table maps those its
    //   row gives. Block 0's stretch spans the four harts' kernels' page tables, past boot's
    //   pages; block 1's every stored thing and reference; each hart's block's that hart's
    //   kernel's code, the code and page table of each user domain and each of the
    //   program's pieces that hart enters, this program's own in its own hart's, the page
    //   below the kernel's stack and that stack; block 12's the machine's program's stored
    //   things and the OS members' references of its fixed things; and block 13's its value
    //   alone. The program's own stack is in a block of its own, outside every stretch. The
    //   `Shared` is kept in this module's `Reach` and handed out only inside a `Lying`, which `pages` makes only from a place: a named thing or a page of a page
    //   table, never a stack or the page below one.
    // - Stores. Every store to a place is `pages`' `put` or `copy`, through `write`. A
    //   program's page table lets it write only places of block 1 and of block 12: in block
    //   1 an observer's own answers, a member's own copy and references too, and a step's
    //   stage's bytes; in block 12 an OS member's own answers about the machine's program
    //   and its references of the program's things, a program's observer's own answers, and
    //   the program's step's stage's body. No program's table maps block 13, the program's
    //   value, to write: the step's hart's kernel alone writes it (`records/briefs/133`,
    //   decided 4). Votes are written by the harts' kernels alone.
    // - Nothing else reads a place while it is stored. Blocks 1, 12 and 13 hold no Rust
    //   value, and nothing reads them but through `write`. What is read otherwise is code and page
    //   tables: this program's own code and read-only data, its instructions and
    //   constants, which are a place too, a real thing, fetched and read by its plain loads
    //   and read through `write` by the members, to compare it; each hart's kernel's code
    //   and page table, real things, fetched and walked by that kernel's hart and read
    //   through `write` by the members, on their own harts, at once; and the tables the
    //   machine walks. No program stores to any of those. A user domain's, and a program's
    //   piece's, are stored only by a kernel: its table by boot, before any program runs, and its code and table in
    //   repair, on the one hart that enters that domain, while it runs nowhere. A hart's
    //   kernel's are stored by nobody once boot is over: its code by the link, its table by
    //   boot, before any hart is started. A member reads them all through `write`, to
    //   compare them, by loads, which race no load.
    // A load or a store the domain's page table does not give, a hart's kernel's stack or
    // the page below it among them, faults, and the piece ends before anything goes on past
    // it.
    unsafe { Shared::at(View::Table.first(stretch), stretch.length()) }
}

/// Lends `work` the program's pages, through the table's region, and gives back how it
/// ends the piece. Pages `write` refuses to make where a stretch begins, which the layout
/// never gives, lend nothing, and the piece ends as a fault does.
pub fn with(work: impl FnOnce(&mut dyn Pages) -> Ending) -> Ending {
    match Stretches::of(stretch) {
        Some(pages) => work(&mut Reach { pages }),
        None => Ending::Fault,
    }
}

impl Pages for Reach {
    fn read(&self, place: Place) -> Option<Lying<'_>> {
        View::Table.address(place)?;
        self.pages.lying(place)
    }

    fn place(&mut self, place: Place, _: Key) -> Option<Lying<'_>> {
        View::Table.write_address(place)?;
        self.pages.lying(place)
    }

    fn pair(&mut self, apart: Apart, _: Key) -> Option<(Lying<'_>, Lying<'_>)> {
        View::Table.address(apart.from())?;
        View::Table.write_address(apart.to())?;
        Some((
            self.pages.lying(apart.from())?,
            self.pages.lying(apart.to())?,
        ))
    }
}
