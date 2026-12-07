//! What a panic in boot does: it stops, by the one way boot stops, with a line that says
//! where the panic was and what it said. `standards.md`, "Never past a fault"; `spaces.md`,
//! "Once in a period": every way to a stop closes interrupts as its first act.
//!
//! The workspace's lints forbid the panics a writer of the code can see: `unwrap`,
//! `expect`, `panic!`, indexing and arithmetic that can overflow. The language still
//! panics on its own, in the checks of the build boot runs as, and the handler is where
//! those come. Only the hart that boots runs boot's code, so a panic here stops the
//! machine; a hart's kernel has a handler of its own, which stops its hart alone.

use super::interrupt;
use super::stopping::stop;
use core::panic::PanicInfo;
use sos_kernel::stop::Why;

/// Stops the machine with one line, where the panic was and what it said. Its first act
/// closes interrupts, before it reads the message or the place; boot never opens them, so
/// that is for a stop's sake alone, as `stop` closes them again as its own first act.
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    interrupt::off();
    let message = info.message();
    stop(Why::Panic {
        at: info.location(),
        message: &message,
    })
}
