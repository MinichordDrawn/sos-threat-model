//! The pages as the machine reaches them, in one view: at the machine's own addresses, by
//! boot, which runs with translation off from its first instruction to its last; and through
//! a kernel's own page table, by a hart's kernel. `spaces.md`, "Pages" and "What each
//! domain can touch"; `protocol.md`, "Everything that is stored"; `harts.md`, "No reference
//! into the pages" and "A stray write, on four harts".
//!
//! A [`Reach`] is a program's one way to its pages, in one view: `write`'s `Shared` for each
//! of the view's stretches, one for each block that holds places, block 0's, block 1's,
//! each hart's and the machine's program's two, each made from its stretch, where it begins,
//! by `pages`' `Stretches::of`, and the view, which says which places it gives to read and
//! which to write. Only [`Reach::of`] makes one. Each program lends it to work that never
//! returns, in the one view it runs in: boot, by its own `memory::lend`, the machine's
//! view; a hart's kernel, by its own `memory::with`, the table's view, at a trap, where the
//! routine between two pieces enters Rust, and once its routine has ended.
//!
//! A reach lends no memory. What it gives for a place is where the place lies, made only by
//! `Stretches::lying`: in its own stretch, at its page's number past its stretch's first and
//! its offset. So every offset any `Shared` is asked for is a place's, on a page of the
//! order, and never a stack or the page below one, which the stretch of each hart's kernel's
//! block holds too. Every load and store of it is `write`'s, by the machine's atomic word
//! and byte. The place to read is one the view gives an address; to write, one the view
//! gives an address to write, which no kernel's code has in either view, and no hart's
//! kernel's page table through the table's view. A copy is
//! handed both at once, and only as an `Apart`, which `pages` makes only for two places that
//! do not meet. This module holds one `unsafe` block, which says where the pages lie, and
//! no other.

use sos_pages::apart::Apart;
use sos_pages::pages::{Key, Lying, Pages, Stretches};
use sos_pages::place::{Place, Stretch, View};
use sos_pages::Shared;

/// The pages in one view. Made only by [`Reach::of`].
pub struct Reach {
    /// Which addresses it reaches them at.
    view: View,
    /// Its stretches.
    pages: Stretches<'static>,
}

/// `stretch` in `view`, or `None` where `write` refuses where it begins, which the layout
/// never gives.
fn stretch(view: View, stretch: Stretch) -> Option<Shared<'static>> {
    // SAFETY: `Shared::at`'s three conditions, for boot and the kernels, with four harts
    // running.
    // - Places only. `stretch.length()` bytes from `view.first(stretch)` are, in this view,
    //   the pages of one block of the order, from its first page to its last, with nothing
    //   between them: at the machine's own addresses with translation off, as boot runs, and
    //   through a kernel's own page table at each page's one address in the table's region,
    //   which `parts` lays out from the same order and boot's link holds inside the
    //   emulator's memory. Block 0's stretch spans the four harts' kernels' page tables, from
    //   the first page past boot's stack to the last of H3's kernel's table; block 1's every
    //   stored thing and reference; each hart's block's that hart's kernel's code, the
    //   code and page table of each user domain and each of the program's pieces that hart
    //   enters, the page below the kernel's stack and that stack; block 12's the machine's
    //   program's stored things and the OS members' references of its fixed things; and
    //   block 13's the program's value alone. No stretch spans boot's image, the page below
    //   its stack and its stack, which lie in block 0 before its stretch begins, nor a user
    //   domain's or a piece's stack. The `Shared` is kept in a `Reach` and
    //   handed out only inside a `Lying`, which `pages` makes only from a place: a named
    //   thing, a page of a page table, or a hart's kernel's instructions, never a stack or
    //   the page below one.
    // - Stores. Every store to a place is `pages`' `put` or `copy`, through `write`.
    // - Nothing else reads a place while it is stored.
    //   - Blocks 1, 12 and 13 hold no Rust value, and nothing reads them but through
    //     `write`; nor do the harts' kernels' page tables, in block 0.
    //   - Boot's image holds boot's instructions and constants. It is fetched and read by
    //     boot's own plain loads on the hart that runs boot. After boot, a hart can fetch
    //     any place of boot's first code page, every one of which comes to the page's stop
    //     on no stack: a hart that traps in its routine before its table's word is written,
    //     or whose kernel's table's word lost its mode. Boot's pages are in no domain and lie
    //     in block 0 before where its stretch begins, which no stretch spans, so `write`
    //     reaches none of it through any `Shared`, to read or to store, and no page table
    //     maps it.
    //   - A hart's kernel's code is fetched by the hart that carries that kernel's hart and
    //     by no other: boot starts that hart at its own kernel's routine, or goes there
    //     itself, the routine runs there with translation off, and from its act 5 on under
    //     its own table, which maps to run that code alone; a hart that comes to another
    //     kernel's routine, its number not that kernel's, stops at act 3, or at act 6 if it
    //     comes there under a changed table. It is read by boot, with translation off,
    //     before boot starts any hart: every code page of each kernel by boot's own plain
    //     loads, lent whole for one call at a time, to hold it to its build's number and to
    //     read its first run against the kernel as designed; and, every kernel's code being
    //     a real thing, all of it through `write`, a word at a time, to copy it to the
    //     members' references. Each kernel's code is read through `write` by the members
    //     too, on their own harts, through their own tables, to compare it, while that
    //     kernel's hart fetches it, and while the members on the other harts read it at
    //     once: loads, which race no load. No store reaches any kernel's code: neither view
    //     gives it an address to write, nor does any table map it to write. It is whole
    //     pages, so `write` reaches it
    //     only a word at a time, and on the machine a word is loaded by `ld` written out,
    //     which makes no reference and which the compiler does not see into.
    //   - Each hart's kernel's page table is walked by the machine of the hart that
    //     carries that kernel's hart, from its routine's act 5 on, and by no other: only
    //     that kernel's own first code page writes its word, at its routine and at each of
    //     its entries; its lower tables for the kernel's region are walked too under the
    //     table of each user domain that hart enters, whose first table points at them,
    //     which is walked only on that hart. Each is stored only by boot, with translation
    //     off, on the one hart that runs before any other is started, which asks for order
    //     before it starts them. Boot's chain holds that order (`sos_kernel::started`): the
    //     asks that start the other three, `start_others`, take only the link boot's lines
    //     give, which takes only the link its ask for order gives, which takes only what its
    //     look at the kernels and the programs gives, which comes after every table is built
    //     and copied to the references; each link is made only by its step, from the one
    //     before, by value, and none is `Copy` or `Clone`. Each, a real thing, is read
    //     through `write` by boot after it is built, to copy it to the references, and by
    //     the members, on their own harts, to compare it, through their tables, which map it
    //     to read alone, while its own hart's machine walks it: loads, which race no store.
    //     After boot no store reaches any: the table's view gives none an address to write,
    //     nor does any table map one to write.
    //   - A user domain's code and page table, and a program's piece's, are fetched, walked
    //     and read by that domain's own plain loads only while it runs, which is only on the hart that enters it. They
    //     are stored only by boot, as above, and in repair by that same hart's kernel
    //     piece, while the domain runs nowhere. Other harts read them only through `write`,
    //     to compare them, and its own hart's kernel to look at them and to compare them
    //     before it enters, by loads, which race no load. Boot reads a user domain's code, and a
    //     piece's, by its own plain loads too, lent whole for one call, to hold it to its build's number,
    //     before it starts any hart and so before any repair.
    // Through a kernel's table, a page it does not map for a load or a store faults, and
    // the kernel stops its hart alone before anything goes on past it. In boot, with
    // translation off, nothing faults: a hart's kernel's stack and the page below it, which
    // its block's stretch spans, are kept from the `Shared` by the type alone, since only a
    // `Lying` reaches it and only a place makes one.
    unsafe { Shared::at(view.first(stretch), stretch.length()) }
}

impl Reach {
    /// The pages in `view`, or `None` where `write` refuses where a stretch begins, which
    /// the layout never gives. Boot makes the machine's view and a kernel the table's, each
    /// the one it runs in.
    pub fn of(view: View) -> Option<Reach> {
        Some(Reach {
            view,
            pages: Stretches::of(|each| stretch(view, each))?,
        })
    }
}

impl Pages for Reach {
    fn read(&self, place: Place) -> Option<Lying<'_>> {
        self.view.address(place)?;
        self.pages.lying(place)
    }

    fn place(&mut self, place: Place, _: Key) -> Option<Lying<'_>> {
        self.view.write_address(place)?;
        self.pages.lying(place)
    }

    fn pair(&mut self, apart: Apart, _: Key) -> Option<(Lying<'_>, Lying<'_>)> {
        self.view.address(apart.from())?;
        self.view.write_address(apart.to())?;
        Some((
            self.pages.lying(apart.from())?,
            self.pages.lying(apart.to())?,
        ))
    }
}
