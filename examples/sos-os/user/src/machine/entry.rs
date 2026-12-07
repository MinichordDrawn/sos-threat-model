//! A program's first instructions. `spaces.md`, "A piece runs in one domain, to its end,
//! and nothing is kept": a piece begins with an empty stack and no register that means
//! anything; "Entering user mode": the kernel begins every user piece at the one address
//! every user domain's code begins at.
//!
//! `_start` is placed first by `user.ld`, so its first instruction is the image's first
//! byte, at that address, and the link fails if it is anywhere else. It takes nothing from
//! the registers: it sets the stack to the top of the domain's stack itself, from the
//! number `parts` gives, and calls [`begin`](super::begin), which never returns. If it ever
//! did, the next instruction is one that is not one, and the piece ends as a fault.

/// The first instructions a program runs.
///
/// SAFETY: the function is naked, so it has no prologue and needs no stack, and its only
/// body is the assembly below. It sets the stack pointer before any Rust code runs, to
/// `user_stack_top`, which the build gives the script from `parts`: just past the domain's
/// stack's pages, which its page table maps for it to write and which nothing else of the
/// program uses. It reads no register first. Its name is not mangled, so that `user.ld` can
/// check it is at the first address of the image; no other item has that name. Its section
/// is `.text.entry`, which the script places first. `begin` takes no argument, by the C
/// convention, and never returns; were it to, `c.unimp` is an instruction that is not one.
#[unsafe(naked)]
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.entry")]
extern "C" fn _start() -> ! {
    core::arch::naked_asm!(
        "la sp, user_stack_top",
        "call {begin}",
        // The target has the C extension. A build of more than one unit reads this
        // text again with no extension on and refuses `c.unimp`: naming C here, for
        // this one instruction, removes that, and the instruction is the same.
        ".option push",
        ".option arch, +c",
        "c.unimp",
        ".option pop",
        begin = sym super::begin,
    )
}
