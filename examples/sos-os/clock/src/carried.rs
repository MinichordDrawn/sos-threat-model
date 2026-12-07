//! The lengths a built program carries: each length of [`THIS_BUILD`](crate::THIS_BUILD),
//! the clock the program runs by, as a symbol of its own, an absolute number in no section,
//! so the program's file carries them and its bytes in memory hold nothing more.
//! `records/briefs/103`, decided 4 and 5: every image that holds a clock carries its lengths
//! where boot's build can read them, and boot's build refuses where an image's are not its
//! own; the tool beside the machine reads boot's.
//!
//! Each name is said once, by the field it carries, in the one list below, from which come
//! the names, [`NAMES`]; each length with its name, [`Lengths::by_name`]; what a file's
//! symbols read as, [`Lengths::carried`]; and the macro that makes the symbols,
//! [`carry!`](crate::carry). The symbols are made by assembly, which this crate, holding no
//! `unsafe`, does not compile itself: each program's own crate for the machine calls the
//! macro once, `sos-machine` for boot and the four kernels and the user programs' machine
//! half for the six; and each program's link asks for the symbols by name, so they are
//! linked in, and refuses a program in which one is not made.

use crate::lengths::Lengths;

/// How many lengths a program carries: one for each kind of slice, as many as the list
/// below names, or the names do not build.
const COUNT: usize = 11;

/// Says the list of carried lengths once: each field of [`Lengths`], whose symbol is named
/// `sos_clock_` and the field's name.
macro_rules! carried {
    ($($kind:ident),+ $(,)?) => {
        /// The name of the symbol each length is carried by, in the order of the fields of
        /// [`Lengths`].
        pub const NAMES: [&str; COUNT] = [$(concat!("sos_clock_", stringify!($kind))),+];

        impl Lengths {
            /// Each length, with the name of the symbol it is carried by, in the order of
            /// [`NAMES`].
            pub const fn by_name(&self) -> [(&'static str, u64); COUNT] {
                [$((concat!("sos_clock_", stringify!($kind)), self.$kind)),+]
            }

            /// The lengths a program's file carries, each the value `value` gives for its
            /// symbol's name; `None` where any is not there.
            pub fn carried(value: impl Fn(&str) -> Option<u64>) -> Option<Lengths> {
                Some(Lengths {
                    $($kind: value(concat!("sos_clock_", stringify!($kind)))?,)+
                })
            }
        }

        /// Makes, in the crate that calls it, built for the machine, the symbols the
        /// program's file carries its clock's lengths by: each a global name for its length
        /// of [`THIS_BUILD`](crate::THIS_BUILD), set as a number, in no section and holding
        /// no byte. Built for the host it makes nothing. Called once in each program's own
        /// crate for the machine, whose lints allow assembly.
        #[macro_export]
        macro_rules! carry {
            () => {
                #[cfg(all(target_arch = "riscv64", target_os = "none"))]
                core::arch::global_asm!(
                    $(
                        concat!(".globl sos_clock_", stringify!($kind)),
                        concat!(
                            ".set sos_clock_",
                            stringify!($kind),
                            ", {",
                            stringify!($kind),
                            "}"
                        ),
                    )+
                    $($kind = const $crate::THIS_BUILD.lengths().$kind,)+
                );
            };
        }
    };
}

carried!(
    input,
    first_look,
    program_first_look,
    work,
    program_work,
    out,
    second_look,
    program_second_look,
    vote,
    record,
    repair
);

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
