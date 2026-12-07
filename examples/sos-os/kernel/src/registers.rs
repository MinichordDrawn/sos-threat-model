//! The bits of the supervisor's registers that the kernel writes or reads, and of the
//! hypervisor's that it writes, by the names the RISC-V privileged specification gives
//! them. `spaces.md`, "Entering user mode" and "At a trap". Each bit is written here once;
//! the values made of them are worked out in `way_in` and `at_entry`, and the timer's bit,
//! which `sie` and `sip` share, is `cause`'s.

/// `stvec`: what the address traps come to is a multiple of, in the direct mode the kernel
/// writes. The register's two low bits are its mode, zero for direct, so the address is a
/// multiple of four. Boot's code carries it to its link, which holds each trap
/// entry to it.
pub const TRAP_ADDRESS_MULTIPLE: u64 = 1 << 2;

/// `sstatus`: interrupts taken in supervisor mode.
pub const SIE: u64 = 1 << 1;
/// `sstatus`: what `SIE` becomes at `sret`.
pub const SPIE: u64 = 1 << 5;
/// `sstatus`: user mode's accesses are big-endian.
pub const UBE: u64 = 1 << 6;
/// `sstatus`: the mode the hart was in before the trap, or goes to at `sret`: set for
/// supervisor mode, clear for user mode.
pub const SPP: u64 = 1 << 8;
/// `sstatus`: the state of the vector unit, two bits. Zero is off.
pub const VS: u64 = 0b11 << 9;
/// `sstatus`: the state of the floating-point unit, two bits. Zero is off.
pub const FS: u64 = 0b11 << 13;
/// `sstatus`: the state of other extensions' units, two bits, which the machine sets.
pub const XS: u64 = 0b11 << 15;
/// `sstatus`: supervisor mode may touch user mode's pages.
pub const SUM: u64 = 1 << 18;
/// `sstatus`: a load may read a page that may only be run.
pub const MXR: u64 = 1 << 19;
/// `sstatus`: the landing pad expected before the trap, for user mode.
pub const SPELP: u64 = 1 << 23;
/// `sstatus`: a trap in supervisor mode is a double trap.
pub const SDT: u64 = 1 << 24;
/// `sstatus`: how wide user mode's registers are, two bits.
pub const UXL: u64 = 0b11 << 32;
/// The value of [`UXL`] for 64 bits.
pub const UXL_64: u64 = 0b10 << 32;
/// `sstatus`: some unit's state is dirty. Read only.
pub const SD: u64 = 1 << 63;

/// `sip`: the supervisor software interrupt's flag, which the supervisor may take down.
pub const SSIP: u64 = 1 << 1;
/// `sip`: the counter overflow interrupt's flag, which the supervisor may take down where
/// the machine has that interrupt.
pub const LCOFIP: u64 = 1 << 13;

/// `scounteren`: user mode may read the cycle count.
pub const CY: u64 = 1 << 0;
/// `scounteren`: user mode may read the counter, `time`.
pub const TM: u64 = 1 << 1;
/// `scounteren`: user mode may read the count of instructions retired.
pub const IR: u64 = 1 << 2;
/// `scounteren`: user mode may read the machine's other counts, bits 3 to 31.
pub const HPM: u64 = 0xFFFF_FFF8;

/// `hstatus`: a guest's accesses are big-endian.
pub const VSBE: u64 = 1 << 5;
/// `hstatus`: the trap wrote a guest's virtual address to `stval`.
pub const GVA: u64 = 1 << 6;
/// `hstatus`: whether the hart was in a guest before the trap, or goes to one at `sret`:
/// set for a guest, clear for the supervisor's own user mode.
pub const SPV: u64 = 1 << 7;
/// `hstatus`: the guest's privilege the hypervisor's loads and stores take from supervisor
/// mode.
pub const SPVP: u64 = 1 << 8;
/// `hstatus`: user mode may run the hypervisor's loads and stores, which reach memory
/// through a guest's translation and not through user mode's own page table.
pub const HU: u64 = 1 << 9;
/// `hstatus`: which guest external interrupt a guest takes, six bits.
pub const VGEIN: u64 = 0b11_1111 << 12;
/// `hstatus`: a guest's `sfence.vma` and its reach of `satp` trap.
pub const VTVM: u64 = 1 << 20;
/// `hstatus`: a guest's `wfi` traps.
pub const VTW: u64 = 1 << 21;
/// `hstatus`: a guest's `sret` traps.
pub const VTSR: u64 = 1 << 22;
/// `hstatus`: how wide a guest's registers are, two bits.
pub const VSXL: u64 = 0b11 << 32;
/// The value of [`VSXL`] for 64 bits.
pub const VSXL_64: u64 = 0b10 << 32;

/// `hie`: a guest's software interrupt is taken.
pub const VSSIE: u64 = 1 << 2;
/// `hie`: a guest's timer interrupt is taken.
pub const VSTIE: u64 = 1 << 6;
/// `hie`: a guest's external interrupt is taken.
pub const VSEIE: u64 = 1 << 10;
/// `hie`: the guest external interrupt is taken.
pub const SGEIE: u64 = 1 << 12;

/// `senvcfg`: fences on input and output order memory too.
pub const FIOM: u64 = 1 << 0;
/// `senvcfg`: user mode's landing pads are checked.
pub const LPE: u64 = 1 << 2;
/// `senvcfg`: user mode has a shadow stack.
pub const SSE: u64 = 1 << 3;
/// `senvcfg`: user mode may invalidate cache blocks, two bits.
pub const CBIE: u64 = 0b11 << 4;
/// `senvcfg`: user mode may clean and flush cache blocks.
pub const CBCFE: u64 = 1 << 6;
/// `senvcfg`: user mode may zero cache blocks.
pub const CBZE: u64 = 1 << 7;
/// `senvcfg`: user mode's pointers are masked, two bits.
pub const PMM: u64 = 0b11 << 32;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    #[test]
    fn each_bit_of_sstatus_is_where_the_specification_puts_it() {
        let named = [
            (SIE, 0x2),
            (SPIE, 0x20),
            (UBE, 0x40),
            (SPP, 0x100),
            (VS, 0x600),
            (FS, 0x6000),
            (XS, 0x1_8000),
            (SUM, 0x4_0000),
            (MXR, 0x8_0000),
            (SPELP, 0x80_0000),
            (SDT, 0x100_0000),
            (UXL, 0x3_0000_0000),
            (SD, 0x8000_0000_0000_0000),
        ];
        let mut seen = 0;
        for (bits, want) in named {
            assert_eq!(bits, want, "{want:#x}");
            assert_eq!(seen & bits, 0, "{want:#x} shares a bit");
            seen |= bits;
        }
        assert_eq!(UXL_64 & !UXL, 0);
        assert_eq!(UXL_64 >> 32, 2, "the code for 64 bits");
    }

    /// `stvec`'s two low bits are its mode, and the kernel writes direct, zero: so the
    /// address traps come to is a multiple of four.
    #[test]
    fn a_trap_address_in_direct_mode_is_a_multiple_of_four() {
        assert_eq!(TRAP_ADDRESS_MULTIPLE, 4);
        assert_eq!((TRAP_ADDRESS_MULTIPLE - 1) & 0x8020_0200, 0);
    }

    #[test]
    fn each_flag_of_sip_the_supervisor_may_take_down_is_where_the_specification_puts_it() {
        assert_eq!((SSIP, LCOFIP), (0x2, 0x2000));
    }

    #[test]
    fn each_bit_of_scounteren_is_where_the_specification_puts_it() {
        assert_eq!((CY, TM, IR), (1, 2, 4));
        assert_eq!(CY | TM | IR | HPM, 0xFFFF_FFFF);
        assert_eq!((CY | TM | IR) & HPM, 0);
    }

    #[test]
    fn each_field_of_hstatus_is_where_the_specification_puts_it() {
        let named = [
            (VSBE, 0x20),
            (GVA, 0x40),
            (SPV, 0x80),
            (SPVP, 0x100),
            (HU, 0x200),
            (VGEIN, 0x3_F000),
            (VTVM, 0x10_0000),
            (VTW, 0x20_0000),
            (VTSR, 0x40_0000),
            (VSXL, 0x3_0000_0000),
        ];
        let mut seen = 0;
        for (bits, want) in named {
            assert_eq!(bits, want, "{want:#x}");
            assert_eq!(seen & bits, 0, "{want:#x} shares a bit");
            seen |= bits;
        }
        assert_eq!(VSXL_64 & !VSXL, 0);
        assert_eq!(VSXL_64 >> 32, 2, "the code for 64 bits");
    }

    #[test]
    fn each_bit_of_hie_is_where_the_specification_puts_it() {
        assert_eq!((VSSIE, VSTIE, VSEIE, SGEIE), (0x4, 0x40, 0x400, 0x1000));
    }

    #[test]
    fn each_field_of_senvcfg_is_where_the_specification_puts_it() {
        let named = [
            (FIOM, 0x1),
            (LPE, 0x4),
            (SSE, 0x8),
            (CBIE, 0x30),
            (CBCFE, 0x40),
            (CBZE, 0x80),
            (PMM, 0x3_0000_0000),
        ];
        let mut seen = 0;
        for (bits, want) in named {
            assert_eq!(bits, want, "{want:#x}");
            assert_eq!(seen & bits, 0, "{want:#x} shares a bit");
            seen |= bits;
        }
    }
}
