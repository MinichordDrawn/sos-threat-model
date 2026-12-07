//! What the machine's register for the page table, `satp`, is written with: the mode that
//! walks Sv39 tables and the page number of a first table. `spaces.md`, "At a trap", step
//! 1, and "Entering user mode": the kernel's own table at every trap, and a user domain's
//! as the kernel enters it.
//!
//! The bits are written here once, for both: the trap entry's value is worked out from
//! them in its assembly, from the kernel's first table's address as linked, and a user
//! domain's by [`of`], from where its first table lies. No address space number is set:
//! every remembered translation is forgotten at each write instead.

/// The mode of `satp` that walks Sv39 tables, in its top four bits.
pub const SV39: u64 = 8 << 60;

pub use sos_parts::page::PAGE_SHIFT;

/// How many low bits of `satp` hold the page number of the first table: forty-four.
const PAGE_NUMBER_LEN: u32 = 44;

/// `satp` for the first table at `root` in the machine's memory: Sv39, address space 0,
/// and the table's page number. `None` if `root` is not on a page or its page number does
/// not fit the register.
///
/// It is a `const fn`, so a hart's kernel works out its own table's word as it is compiled.
pub const fn of(root: u64) -> Option<u64> {
    let Some(number) = root.checked_shr(PAGE_SHIFT) else {
        return None;
    };
    let (Some(back), Some(above)) = (
        number.checked_shl(PAGE_SHIFT),
        number.checked_shr(PAGE_NUMBER_LEN),
    ) else {
        return None;
    };
    if back == root && above == 0 {
        Some(SV39 | number)
    } else {
        None
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    #[test]
    fn the_mode_is_sv39_in_the_top_four_bits_and_a_page_is_twelve_bits() {
        assert_eq!(SV39 >> 60, 8);
        assert_eq!(SV39 & ((1 << 60) - 1), 0);
        assert_eq!(PAGE_SHIFT, 12);
    }

    #[test]
    fn a_first_table_s_satp_is_sv39_address_space_0_and_its_page_number() {
        assert_eq!(of(0x8020_3000), Some((8 << 60) | 0x8_0203));
        assert_eq!(of(0), Some(8 << 60));
        let last = ((1u64 << 44) - 1) << 12;
        assert_eq!(of(last), Some((8 << 60) | ((1 << 44) - 1)));
        let asid = of(0x8020_3000).unwrap() >> 44 & 0xFFFF;
        assert_eq!(asid, 0, "address space 0");
    }

    #[test]
    fn a_root_off_a_page_or_past_the_register_s_page_number_has_no_satp() {
        assert_eq!(of(0x8020_3001), None);
        assert_eq!(of(0x8020_3800), None);
        assert_eq!(of(1 << 56), None);
        assert_eq!(of(!0xFFF), None);
    }
}
