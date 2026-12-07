//! A hart's kernel's one way to the pages: through its own page table. `spaces.md`, "What
//! each domain can touch": a kernel touches nothing but through its table; `harts.md`,
//! "The harts": each kernel runs only through its own page table.
//!
//! [`with`] makes the library's `Reach` in the table's view, the one view a kernel runs in,
//! and lends it to a try, at a trap, where the routine between two pieces enters Rust, or
//! once the routine has ended, none of which returns. No other view is made here.

use super::interrupts::Closed;
use super::stopping::stop;
use core::convert::Infallible;
use sos_kernel::stop::Why;
use sos_machine::memory::Reach;
use sos_pages::place::View;

/// Lends `work`, a try, the pages through this kernel's own page table, with interrupts
/// `closed`, which it hands on. It never returns: it can only end by beginning a piece
/// afresh, by entering one in user mode, by waiting, or by stopping. Pages `write` refuses
/// to make there, which the layout never gives, are lent to nothing, and this hart stops
/// alone.
pub fn with(closed: Closed, work: impl FnOnce(&mut Reach, Closed) -> Infallible) -> ! {
    match Reach::of(View::Table) {
        Some(mut reach) => match work(&mut reach, closed) {},
        None => stop(closed, Why::NoPages),
    }
}
