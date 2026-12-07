//! A name that lies inside one page on the machine: every name but a real thing's and a
//! member's reference of one. `spaces.md`, "Code and page tables become real": a real thing
//! is its whole run of pages, which the link and boot's building of the tables make and
//! boot's copy copies to its references. Every fixed thing is real (`harts.md`, step 8), so
//! no fixed thing and no reference is one of these.
//!
//! On the machine boot fills these names, and only these, with what `period`'s `at_boot`
//! gives. A [`OnePage`] is made only by [`OnePage::of`], which refuses a real name, so
//! whatever takes one cannot be handed a real thing:
//!
//! ```compile_fail,E0423
//! let _ = sos_parts::one_page::OnePage(sos_parts::map::Name::Round(sos_types::Hart::H0));
//! ```

use crate::map::Name;

/// A name that lies inside one page on the machine, as long there as in the simulator's
/// packed run: never a real thing's, nor a member's reference of one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OnePage(Name);

impl OnePage {
    /// `name`, if it is not a real thing's nor a member's reference of one.
    pub fn of(name: Name) -> Option<OnePage> {
        name.real().is_none().then_some(OnePage(name))
    }

    /// Every such name, in the order of [`Name::all`].
    pub fn all() -> impl Iterator<Item = OnePage> {
        Name::all().filter_map(OnePage::of)
    }

    /// The name it is.
    pub const fn name(self) -> Name {
        self.0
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
    use crate::layout::{Layout, Packed, Paged};
    use crate::page::PAGE_LEN;
    use crate::real::REAL;
    use sos_types::MEMBERS;

    #[test]
    fn every_name_but_a_real_thing_s_and_its_references_lies_in_one_page_as_long_as_packed() {
        for name in Name::all() {
            match OnePage::of(name) {
                Some(one) => {
                    assert_eq!(one.name(), name);
                    assert_eq!(Paged::length(name), Packed::length(name), "{name:?}");
                    assert!(name.in_page().end() <= PAGE_LEN, "{name:?}");
                }
                None => assert!(name.real().is_some(), "{name:?}"),
            }
        }
        let all = OnePage::all().map(OnePage::name);
        assert!(all.eq(Name::all().filter(|name| name.real().is_none())));
        assert_eq!(
            OnePage::all().count(),
            Name::all().count() - REAL * (1 + MEMBERS)
        );
    }
}
