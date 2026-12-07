//! What the kernel writes to enter a user piece. `spaces.md`, "Entering user mode": the
//! kernel writes whole every register of the machine that a user piece or the trap back
//! depends on, each time, and reads none of them back.
//!
//! The values are worked out here, by plain functions of the domain and of `parts`, and
//! the machine's routine only writes them. [`Registers::of`] gives them all at once:
//!
//! - the status, whole: to user mode, interrupts on there, floating point and vectors
//!   off, no leave for the supervisor to touch user pages, and user mode 64 bits wide;
//! - the hypervisor's status, whole, where the machine has it: no hypervisor's load or
//!   store for user mode, so it reaches memory only through its own page table, and `sret`
//!   to the supervisor's own user mode, not to a guest;
//! - what user mode may count: the counter for an observer, which reads the clock
//!   itself, and nothing for a step;
//! - nothing else that user mode may turn on;
//! - the place to begin, the one address every user domain's code begins at, and the top
//!   of the domain's stack, from `parts`;
//! - the domain's page table, in the machine's register for it.
//!
//! The trap address, the timer's interrupt alone open, the scratch register and the
//! interrupts that wait are written by every entry to the kernel already, to `at_entry`'s
//! values, and the routine begins with the same acts. Every other register is made zero
//! there and any reservation given up, and the hart is told to forget every instruction it
//! has read, at every entry, since repair copies code back. Nothing is passed to the
//! piece, and the timer is not set: the one set when the slice began stands.

use crate::mode::User;
use crate::registers::{SPIE, TM, UXL_64, VSXL_64};
use crate::satp;
use sos_parts::address::{CODE_AT, STACK_TOP};
use sos_parts::page::{Holds, Page};
use sos_parts::page_table::ROOT;
use sos_parts::program::Piece;

/// The status a user piece is entered with, whole. Going to user mode, since the bit for
/// the mode before is clear; interrupts on there, by the bit `sret` makes the hart's; and
/// user mode 64 bits wide. Every other bit is clear: interrupts off in supervisor mode
/// until `sret`, floating point and vectors off, no leave for the supervisor to touch user
/// pages or to read what may only be run, little-endian, and no landing pad expected.
pub const fn status() -> u64 {
    SPIE | UXL_64
}

/// The hypervisor's status a user piece is entered with, whole. User mode may not run the
/// hypervisor's loads and stores, which would reach memory past its own page table; `sret`
/// goes to the supervisor's own user mode, not to a guest, so no register of a guest's
/// decides anything there; nothing of a guest's is trapped or taken; and a guest's
/// registers 64 bits wide, as user mode's are. Every other bit is clear. It is written only
/// where `hypervisor::MACHINE` says the machine has the register.
pub const fn hstatus() -> u64 {
    VSXL_64
}

/// What `user` may count: the counter, for an observer, the OS's or the program's ring's,
/// which reads the clock itself; for a step, the program's among them, nothing. No other
/// count, ever. A user domain is never the kernel's, so there is no case for it.
pub const fn counteren(user: User) -> u64 {
    match user {
        User::Observer(_) | User::Program(Piece::Observer(_)) => TM,
        User::Step(_) | User::Program(Piece::Step) => 0,
    }
}

/// What else user mode may turn on: nothing.
pub const fn envcfg() -> u64 {
    0
}

/// Every register the routine writes to enter a user piece, but those every entry to the
/// kernel writes already.
///
/// They are made only by [`Registers::of`], for a user domain: no field can be named from
/// outside this module, so no other values can be written down for the way in. The way in
/// takes them only inside a `first_table::Admitted`, which only both comparisons before an
/// entry make, in their order.
///
/// ```compile_fail,E0451
/// use sos_kernel::way_in::Registers;
///
/// fn by_hand(satp: u64) -> Registers {
///     Registers {
///         satp,
///         status: 0,
///         hstatus: 0,
///         counteren: 0,
///         envcfg: 0,
///         begin_at: 0,
///         stack_top: 0,
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Registers {
    satp: u64,
    status: u64,
    hstatus: u64,
    counteren: u64,
    envcfg: u64,
    begin_at: u64,
    stack_top: u64,
}

impl Registers {
    /// The registers to enter `user` with, or `None` if `parts` gives its first table no
    /// page the machine's register can name.
    pub fn of(user: User) -> Option<Registers> {
        let root = Page::of(Holds::PageTable {
            domain: user.domain(),
            nth: ROOT,
        })?;
        Some(Registers {
            satp: satp::of(u64::try_from(root.machine_address()).ok()?)?,
            status: status(),
            hstatus: hstatus(),
            counteren: counteren(user),
            envcfg: envcfg(),
            begin_at: u64::try_from(CODE_AT.get()).ok()?,
            stack_top: u64::try_from(STACK_TOP.get()).ok()?,
        })
    }

    /// The machine's register for the page table: the domain's first table, Sv39.
    pub const fn satp(self) -> u64 {
        self.satp
    }

    /// The status, whole: [`status`].
    pub const fn status(self) -> u64 {
        self.status
    }

    /// The hypervisor's status, whole: [`hstatus`]. Written only where the machine has it.
    pub const fn hstatus(self) -> u64 {
        self.hstatus
    }

    /// What user mode may count: [`counteren`].
    pub const fn counteren(self) -> u64 {
        self.counteren
    }

    /// What else user mode may turn on: [`envcfg`].
    pub const fn envcfg(self) -> u64 {
        self.envcfg
    }

    /// Where the piece begins: the one address every user domain's code begins at.
    pub const fn begin_at(self) -> u64 {
        self.begin_at
    }

    /// The top of the domain's stack, where its stack pointer begins.
    pub const fn stack_top(self) -> u64 {
        self.stack_top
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
    use crate::registers::*;
    use crate::satp::SV39;
    use sos_parts::address::Region;
    use sos_parts::domain::Domain;
    use sos_parts::page::{PAGE_LEN, USER_STACK_PAGES};
    use sos_parts::page_table::{mappings, Access, Mode};

    fn users() -> impl Iterator<Item = User> {
        Domain::users().map(|domain| User::of(domain).unwrap())
    }

    #[test]
    fn the_status_goes_to_user_mode_with_interrupts_on_there() {
        let status = status();
        assert_eq!(status & SPP, 0, "to user mode");
        assert_eq!(status & SPIE, SPIE, "interrupts on there");
        assert_eq!(status & SIE, 0, "none taken before sret");
    }

    #[test]
    fn the_status_has_floating_point_and_vectors_off_and_no_leave_for_the_supervisor() {
        let status = status();
        assert_eq!(status & FS, 0, "floating point off");
        assert_eq!(status & VS, 0, "vectors off");
        assert_eq!(status & XS, 0, "no other unit");
        assert_eq!(status & SUM, 0, "no leave to touch user pages");
        assert_eq!(status & MXR, 0, "no leave to read what may only be run");
    }

    #[test]
    fn the_status_keeps_user_mode_64_bits_wide_little_endian_and_has_no_other_bit() {
        let status = status();
        assert_eq!(status & UXL, UXL_64, "64 bits");
        assert_eq!(status & UBE, 0, "little-endian");
        assert_eq!(status & (SPELP | SDT | SD), 0);
        assert_eq!(status, SPIE | UXL_64, "no other bit");
        assert_eq!(
            status, 0x2_0000_0020,
            "as the emulator showed it at a trap from user"
        );
    }

    #[test]
    fn the_hypervisor_s_status_gives_user_mode_no_way_past_its_own_page_table() {
        let hstatus = hstatus();
        assert_eq!(
            hstatus & HU,
            0,
            "no hypervisor's load or store in user mode"
        );
        assert_eq!(hstatus & SPV, 0, "sret goes to user mode, not to a guest");
        assert_eq!(
            hstatus & SPVP,
            0,
            "no guest's privilege for those loads and stores"
        );
    }

    #[test]
    fn the_hypervisor_s_status_traps_nothing_for_a_guest_and_has_no_other_bit() {
        let hstatus = hstatus();
        assert_eq!(
            hstatus & (VTSR | VTW | VTVM),
            0,
            "nothing of a guest's trapped"
        );
        assert_eq!(hstatus & VGEIN, 0, "no guest external interrupt");
        assert_eq!(hstatus & (GVA | VSBE), 0);
        assert_eq!(hstatus & VSXL, VSXL_64, "a guest 64 bits wide");
        assert_eq!(hstatus, VSXL_64, "no other bit");
        assert_eq!(hstatus, 0x2_0000_0000, "as the firmware left it at boot");
    }

    #[test]
    fn an_observer_may_count_the_counter_alone_and_a_step_nothing() {
        for user in User::all() {
            let want = match user {
                User::Observer(_) | User::Program(Piece::Observer(_)) => TM,
                User::Step(_) | User::Program(Piece::Step) => 0,
            };
            assert_eq!(counteren(user), want, "{user:?}");
            assert_eq!(counteren(user) & (CY | IR | HPM), 0, "{user:?}");
        }
    }

    #[test]
    fn nothing_else_is_turned_on_for_user_mode() {
        assert_eq!(envcfg(), 0);
        for field in [FIOM, LPE, SSE, CBIE, CBCFE, CBZE, PMM] {
            assert_eq!(envcfg() & field, 0, "{field:#x}");
        }
    }

    #[test]
    fn every_user_domain_is_entered_on_its_own_page_table_from_parts() {
        for user in users() {
            let root = Page::of(Holds::PageTable {
                domain: user.domain(),
                nth: ROOT,
            })
            .unwrap()
            .machine_address();
            let registers = Registers::of(user).unwrap();
            assert_eq!(registers.satp() >> 60, SV39 >> 60, "{user:?}");
            assert_eq!(registers.satp() << 4 >> 48, 0, "{user:?}: address space 0");
            assert_eq!(
                registers.satp() & ((1 << 44) - 1),
                u64::try_from(root / PAGE_LEN).unwrap(),
                "{user:?}"
            );
        }
        let satp = |user| Registers::of(user).unwrap().satp();
        for (k, one) in users().enumerate() {
            let others = users().skip(k + 1);
            assert!(
                others.map(satp).all(|other| other != satp(one)),
                "two share one"
            );
        }
    }

    #[test]
    fn every_user_domain_begins_at_its_code_with_its_stack_s_top_as_its_table_maps_them() {
        for user in users() {
            let registers = Registers::of(user).unwrap();
            let domain = user.domain();
            assert_eq!(registers.begin_at(), u64::try_from(CODE_AT.get()).unwrap());
            assert_eq!(
                registers.stack_top(),
                u64::try_from(STACK_TOP.get()).unwrap()
            );
            let code = Page::of(Holds::Code { domain, nth: 0 }).unwrap();
            let top = Page::of(Holds::Stack {
                domain,
                nth: USER_STACK_PAGES - 1,
            })
            .unwrap();
            let own = |page| {
                mappings(domain, page)
                    .find(|mapping| mapping.region() == Region::Own)
                    .unwrap()
            };
            let (code, top) = (own(code), own(top));
            assert_eq!(code.address(), CODE_AT.get(), "{user:?}");
            assert_eq!((code.access(), code.mode()), (Access::Run, Mode::User));
            assert_eq!(top.address() + PAGE_LEN, STACK_TOP.get(), "{user:?}");
            assert_eq!((top.access(), top.mode()), (Access::ReadWrite, Mode::User));
        }
    }

    #[test]
    fn every_register_of_every_user_domain_is_the_function_that_names_it() {
        for user in users() {
            let registers = Registers::of(user).unwrap();
            assert_eq!(registers.status(), status(), "{user:?}");
            assert_eq!(registers.hstatus(), hstatus(), "{user:?}");
            assert_eq!(registers.counteren(), counteren(user), "{user:?}");
            assert_eq!(registers.envcfg(), envcfg(), "{user:?}");
        }
    }
}
