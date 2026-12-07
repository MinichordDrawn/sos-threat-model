//! What a panic does in a program: it ends the piece as a fault of the machine.
//! `spaces.md`, "Code and page tables become real": a panic in a user program is one
//! instruction that is not one, so it ends the piece as any fault of the machine does.
//!
//! The workspace's lints forbid the panics a writer of the code can see. The language still
//! panics on its own, in the checks of arithmetic the programs are built with and in its
//! other checks, and the handler is where those come. It reads nothing of the panic: the
//! piece has nowhere to say it, and a message would only make the image longer.

use super::end;
use core::panic::PanicInfo;

/// Ends the piece as a fault.
#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    end::fault()
}
