//! Boot's one way to the pages: at the machine's own addresses, with translation off.
//! `spaces.md`, "What each domain can touch": boot fills every place, builds every table and
//! copies every reference with translation off; `harts.md`, "The harts": boot runs with
//! translation off from its first instruction to its last, so it reaches nothing through a
//! table.
//!
//! [`lend`] makes the library's `Reach` in the machine's view, the one view boot runs in,
//! and lends it to boot's work, which never returns. No other view is made here.

use super::stopping::stop;
use core::convert::Infallible;
use sos_kernel::stop::Why;
use sos_machine::memory::Reach;
use sos_pages::place::View;

/// Lends `work` the pages at the machine's own addresses. `work` never returns: it gives
/// back `Infallible`, which has no value. Pages `write` refuses to make there, which the
/// layout never gives, are lent to nothing, and boot stops.
pub fn lend(work: impl FnOnce(Reach) -> Infallible) -> ! {
    match Reach::of(View::Machine) {
        Some(reach) => match work(reach) {},
        None => stop(Why::NoPages),
    }
}
