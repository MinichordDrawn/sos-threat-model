//! A program's shape: what its ring looks at. `programs.md`, "The bare ring" and "Making a
//! ring deeper".
//!
//! The kernel's things are named at the crate's top, as they always were, and a program's in
//! `program`, each with its own tag. So a thing of one scope cannot be handed where the
//! other's is taken, and one scope's answer or vote written where the other's lies does not
//! decode. The kernel's ring is the one built, and has no shape to choose. A program's is
//! [`Shape`], whose one variant now is [`Shape::Bare`]. A deeper shape is a variant more
//! (`programs.md`, "Making a ring deeper"), and nothing of the bare ring is the kernel's ring
//! with pieces switched off.
//!
//! Why the kernel's things are not one generic type with a program's: the kernel's images
//! were built from the kernel's alone, and had to stay the same bytes until a program was
//! put in the machine's (`records/briefs/130`, decided 2, and `records/briefs/133`). A
//! generic round, tried, changed the images' code. So the kernel's types are left as they
//! were, a program's are types beside them, and the rules a program shares with the kernel's
//! scope read a program's things by the kernel's rule (`rules::program`), crossing a round
//! from one scope to the other only by `program::Round`'s two functions.

/// A program's shape: how deep its ring looks. One variant now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// The bare ring: three members and a coordinator that look at the program's round
    /// numbers and its value's labels, and at nothing of what the value means. Its members
    /// hold no rules, no copy and no reference (`programs.md`, "The bare ring").
    Bare,
}
