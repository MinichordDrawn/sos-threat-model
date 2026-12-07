//! Where a user domain's code and stack lie in its own region, and the numbers the programs'
//! linker script is given. `spaces.md`, "Addresses": a user domain's code is at the one
//! address every user domain's code runs from, and its stack at the one address every user
//! domain's stack has; "Pages": a piece of code is a fixed number of pages, a bound written
//! once in `parts`, and the build fails if a piece of code does not fit it.
//!
//! Every number is worked out from `parts`, never written twice. `build.rs` reads this file
//! as well and writes [`Layout::symbols`] into the script's numbers, so the script and the
//! code take them from one place.

use sos_parts::address::{CODE_AT, STACK_TOP};
use sos_parts::page::{PAGE_LEN, USER_CODE_PAGES};

/// The numbers the programs' linker script and code share, each an address in a user
/// domain's own region, the same in every user domain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    /// Where every user domain's code runs from: a program's first byte, and its first
    /// instruction.
    pub code_at: usize,
    /// Just past the last page of a user domain's code: no image may reach past it.
    pub code_end: usize,
    /// Just past a user domain's stack's highest page: where a program's stack begins.
    pub stack_top: usize,
}

impl Layout {
    /// The layout, worked out from `parts`, or `None` if a number of it is past the end of
    /// the machine's numbers.
    pub fn of() -> Option<Layout> {
        let code_at = CODE_AT.get();
        Some(Layout {
            code_at,
            code_end: code_at.checked_add(USER_CODE_PAGES.checked_mul(PAGE_LEN)?)?,
            stack_top: STACK_TOP.get(),
        })
    }

    /// Every number the programs' linker script is given, by the name the script and the
    /// code use for it.
    pub fn symbols(&self) -> [(&'static str, usize); 4] {
        [
            ("user_code_at", self.code_at),
            ("user_code_end", self.code_end),
            ("user_stack_top", self.stack_top),
            ("page_len", PAGE_LEN),
        ]
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    //! The layout's tests: every number is where `parts` puts every user domain's code and
    //! stack pages.

    use super::*;
    use sos_parts::domain::Domain;
    use sos_parts::page::{Holds, Page, USER_STACK_PAGES};

    /// Where `holds`' page lies in a user domain's own region.
    fn own(holds: Holds) -> usize {
        Page::of(holds).unwrap().own_address().unwrap().get()
    }

    #[test]
    fn every_user_domain_s_code_runs_from_the_first_address_and_ends_at_the_code_s_end() {
        let layout = Layout::of().unwrap();
        let mut domains = 0;
        for domain in Domain::users() {
            for nth in 0..USER_CODE_PAGES {
                let at = own(Holds::Code { domain, nth });
                assert_eq!(at, layout.code_at + nth * PAGE_LEN, "{domain:?} {nth}");
                assert!(at + PAGE_LEN <= layout.code_end, "{domain:?} {nth}");
            }
            let last = own(Holds::Code {
                domain,
                nth: USER_CODE_PAGES - 1,
            });
            assert_eq!(last + PAGE_LEN, layout.code_end, "{domain:?}");
            domains += 1;
        }
        assert_eq!(domains, 6);
    }

    #[test]
    fn every_user_domain_s_stack_begins_just_past_its_highest_page() {
        let layout = Layout::of().unwrap();
        for domain in Domain::users() {
            let highest = own(Holds::Stack {
                domain,
                nth: USER_STACK_PAGES - 1,
            });
            assert_eq!(highest + PAGE_LEN, layout.stack_top, "{domain:?}");
        }
    }

    #[test]
    fn the_code_and_the_stack_do_not_meet_and_the_first_page_of_the_region_is_left_empty() {
        let layout = Layout::of().unwrap();
        assert_eq!(layout.code_at, PAGE_LEN);
        assert!(layout.code_end < layout.stack_top - USER_STACK_PAGES * PAGE_LEN);
    }

    #[test]
    fn the_script_is_given_every_number_by_its_name() {
        let layout = Layout::of().unwrap();
        assert_eq!(
            layout.symbols(),
            [
                ("user_code_at", layout.code_at),
                ("user_code_end", layout.code_end),
                ("user_stack_top", layout.stack_top),
                ("page_len", PAGE_LEN),
            ]
        );
    }
}
