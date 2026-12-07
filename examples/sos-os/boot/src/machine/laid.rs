//! The fifteen images boot was laid with, as they lie in the machine's memory, and the
//! fifteen numbers its build worked out from the files it laid. `records/briefs/69`, decided 1 and
//! 4: boot holds every laid image whole to a number its build worked out from the built file,
//! reading its bytes in bulk.
//!
//! [`Images`] lends the library's hold, `sos_kernel::held::hold`, and its reading of the four
//! kernels, `sos_kernel::as_laid::read`, each image's code pages whole, at the machine's own
//! addresses, with translation off, as boot runs: every byte of them as one slice, for the
//! length of one call. [`numbers`] gives the fifteen numbers: the build writes each as a symbol
//! of the link, `image_N_held`, in `layout.ld`, and the words below lay the fifteen in boot's
//! read-only data, in the order of `sos_kernel::images::LAID`, which the link fills in from
//! those symbols. A symbol the build did not write does not link.

use sos_kernel::held::Lent;
use sos_kernel::images::{Image, IMAGES};

/// The images as they lie in the machine's memory, which boot alone reads, before it starts
/// any hart.
pub struct Images;

impl Lent for Images {
    fn with<R>(&self, image: &Image, work: impl FnOnce(&[u8]) -> R) -> Option<R> {
        let length = image.end.checked_sub(image.at)?;
        let first = core::ptr::with_exposed_provenance::<u8>(image.at);
        // SAFETY: `from_raw_parts`' conditions, for the length of this call, true with four
        // harts running.
        // - The bytes are there. `image.at` to `image.end` are the image's domain's code
        //   pages, whole pages of the order, which `sos_kernel::images` works out from
        //   `parts` and to which boot's link held the image's section, the image and then
        //   zeros. Boot runs with translation off, so these are addresses of the machine's
        //   memory, inside the emulator's, as boot's link holds every page to be. The first
        //   is not null, a byte needs no alignment, and no image is near `isize::MAX` bytes.
        // - Nothing writes them while the slice lives, on any hart. The slice is handed to
        //   `work`, which cannot keep it past this call. Boot's first function hands
        //   `Images` only to its hold and its reading of the kernels, which come before its
        //   asks for the other harts in its chain of types, so no other hart has begun while
        //   a slice lives, and none is lent once one has. Of what boot runs, nothing stores to
        //   a code page: neither view of the pages gives a hart's kernel's code an address to
        //   write; a user domain's code is written only by repair, which boot never runs; and
        //   `work` is the library's, which holds no `unsafe` and only reads the bytes.
        // - Boot's `write::Shared` over each image's block, the block of the hart that enters
        //   the user domain or the hart's own, reaches these pages only through `pages`'
        //   places, and only to load: loads beside loads.
        let bytes = unsafe { core::slice::from_raw_parts(first, length) };
        Some(work(bytes))
    }
}

/// The fifteen numbers boot's build worked out from the files it laid, in the order of
/// `sos_kernel::images::LAID`, as the link laid them in boot's read-only data.
pub fn numbers() -> [u64; IMAGES] {
    // SAFETY: `LAID_NUMBERS` is the fifteen words of the assembly below, in boot's read-only data
    // section, which `boot.ld` places in boot's image, and which the link filled in from the
    // symbols the build wrote: fifteen numbers of eight bytes, on a multiple of eight, as an array
    // of `u64` is laid. Nothing writes boot's image: the link refuses writable data, no page
    // table maps it, and neither view of the pages gives it an address. So reading it, a
    // copy, races nothing.
    unsafe { LAID_NUMBERS }
}

unsafe extern "C" {
    /// The fifteen numbers, as the assembly below lays them.
    static LAID_NUMBERS: [u64; IMAGES];
}

// The fifteen numbers, each a word the link fills in from the symbol the build wrote for it:
// `image_N_held`, for the image of number N in `sos_kernel::images::LAID`. It names no file
// and holds no instruction.
core::arch::global_asm!(
    ".pushsection .rodata.laid_numbers, \"a\"",
    ".balign 8",
    ".globl LAID_NUMBERS",
    "LAID_NUMBERS:",
    ".dword image_0_held",
    ".dword image_1_held",
    ".dword image_2_held",
    ".dword image_3_held",
    ".dword image_4_held",
    ".dword image_5_held",
    ".dword image_6_held",
    ".dword image_7_held",
    ".dword image_8_held",
    ".dword image_9_held",
    ".dword image_10_held",
    ".dword image_11_held",
    ".dword image_12_held",
    ".dword image_13_held",
    ".dword image_14_held",
    ".popsection",
);

// The assembly lays fifteen words: as many as there are images, the program's five pieces'
// among them (`records/briefs/133`, decided 6).
const _: () = assert!(
    IMAGES == 15,
    "boot lays a number for each of fifteen images"
);
