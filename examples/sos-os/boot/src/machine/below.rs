//! The page below boot's stack, as boot reaches it: at the machine's own address, with
//! translation off, a byte at a time. `harts.md`, "The harts": boot runs with translation
//! off throughout, so no page below its stack stops a stack that outgrows its pages; boot
//! lays this page with a pattern as its first act on its stack and holds it to it as its last
//! act before it leaves, by the library's `sos_kernel::below`, through [`BelowStack`]
//! (`records/briefs/95`).
//!
//! Which page, and where each of its bytes lies, is the library's `layout::below_stack_at`,
//! tested on the host: boot's own code names no page and works out no place, and what is left
//! here is one write and one read of a byte where the library says it lies
//! (`records/briefs/99-handback.md`, breaks K8 and K9).

use sos_kernel::below::Below;
use sos_kernel::layout;

// A page below the stack past the machine's numbers does not build, as before the library
// gave each byte's place.
const _: () = assert!(
    layout::below_stack_at(0).is_some(),
    "the page below boot's stack is past the machine's numbers"
);

/// The page below boot's stack, which boot alone reaches.
pub struct BelowStack;

impl Below for BelowStack {
    fn put(&mut self, at: usize, byte: u8) {
        if let Some(place) = layout::below_stack_at(at) {
            let to = core::ptr::with_exposed_provenance_mut::<u8>(place);
            // SAFETY: `write_volatile`'s conditions. `place` is a byte of the page below
            // boot's stack, `parts`' `Boot::Guard`, as the library's `below_stack_at` gives it,
            // in block 0 just below boot's stack and past its code's bound, which boot's link
            // holds: a page of the emulator's memory, at the machine's own address, since boot
            // runs with translation off. It is not null, and a byte needs no alignment. Nothing
            // else reaches it: it is in no domain, no page table maps it, no stretch of
            // `write`'s spans it, and no Rust value lies in it. Only the hart that runs boot
            // writes it, and only here; a store is volatile, so it is made, whatever the
            // compiler knows of the place.
            unsafe { core::ptr::write_volatile(to, byte) }
        }
    }

    fn get(&self, at: usize) -> Option<u8> {
        let place = layout::below_stack_at(at)?;
        let from = core::ptr::with_exposed_provenance::<u8>(place);
        // SAFETY: `read_volatile`'s conditions, for the same byte as `put`'s: a byte of the
        // emulator's memory at the machine's own address, not null, needing no alignment, in
        // no domain and mapped by no table. It is read only by the hart that runs boot, as its
        // last act before it leaves, once the other three are asked for: each of them begins
        // at its own kernel's routine, which reaches nothing until its own table is the
        // machine's, and no table maps this page. A load is volatile, so it is made, and
        // reads what memory holds, whatever wrote it, the stack among them.
        Some(unsafe { core::ptr::read_volatile(from) })
    }
}
