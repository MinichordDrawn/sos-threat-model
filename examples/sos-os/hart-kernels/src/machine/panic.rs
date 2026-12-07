//! What a panic does in a hart's kernel: it stops this hart alone, silent, with where the
//! panic was in the silent stop's four registers, and sends nothing. `harts.md`, "A hart
//! that stops"; `edge.md`, "The device, and its hart": a hart that stops sends nothing, and
//! of a panic its message is lost; `standards.md`, "Never past a fault".
//!
//! The workspace's lints forbid the panics a writer of the code can see; the language still
//! panics on its own, in the checks of the build, and the handler is where those come. Its
//! first act closes interrupts, by the closing in the first code page, before it reads the
//! place: the stop takes interrupts closed, a value made only of an entry's, of an open one
//! or, here, of the panic's information, which only the language hands the handler
//! (`records/briefs/71`, decided 1), so a panic that did not close them first does not
//! compile.

use super::interrupts;
use super::stopping::stop;
use core::panic::PanicInfo;
use sos_kernel::stop::Why;

/// Stops this hart alone, silent: the place of the panic, its file, line and column, goes
/// into the silent stop's registers, and its message is lost.
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let closed = interrupts::panicked(info);
    let message = info.message();
    stop(
        closed,
        Why::Panic {
            at: info.location(),
            message: &message,
        },
    )
}
