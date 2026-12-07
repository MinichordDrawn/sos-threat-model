//! Which image goes in which domain's code pages, said once, and the parts of boot's
//! linker script that put each there. `spaces.md`, "Code and page tables become
//! real": boot's build builds the eleven user programs, the kernel's scope's six and the
//! machine's program's five (`records/briefs/133`), and its linker script places each
//! image at the machine's address of that domain's code pages, whole pages, the rest zero;
//! so boot as loaded has every program already in its pages, copies none, and its own code
//! does not hold them a second time. `harts.md`, "How it is built,
//! in order", step 5: its build builds the four harts' kernels as it builds the user
//! programs, and its link lays each whole in its pages the same way.
//!
//! [`PROGRAMS`] is the one list of which user program is whose: the name of each, as `cargo
//! user` builds it, in the order of `Domain::users`. [`KERNELS`] is the one list of which
//! hart's kernel is whose: the name of each, as `cargo hart-kernels` builds it, in the order
//! of the harts. Each list is as long as its domains, so a domain without an image, or an
//! image without a domain, does not build. [`LAID`] is the one list of what the link lays,
//! in the order of their numbers: the user programs, then the harts' kernels, each a
//! [`Laid`], which names its domain. It is as long as there are images, so one left out
//! does not build; and the library's build holds each to its own number and to a domain
//! there is, so one laid twice, swapped, or of no domain does not build either.
//! [`Image::all`] gives an image for each, as an array as long as the list.
//!
//! Two builds make the images, [`Programs`]: the user programs' and the four kernels'.
//! Boot's build runs each by its alias, [`Programs::alias`], into a folder of its own,
//! [`Programs::folder`], and writes [`inputs`] and [`sections`] into the script's parts in
//! the build's own folder. The user programs are built by their own profile, `user`, in
//! either build of boot; the four kernels by boot's own, [`Build`], so
//! that `cargo kernel` lays four optimised kernels and `cargo kernel-dev` four that are not.
//! So the link reads only the images these lists name, each from where its build puts it,
//! and places each only in the pages `parts` gives its domain; the script's checks refuse an
//! image that is empty, longer than those pages, anywhere else, or on a page another image
//! has. The tests hold the lists to the programs' own sources, and the numbers to `parts`.

use core::fmt::{self, Write};
use sos_clock::Clock;
use sos_parts::domain::{Domain, HART_KERNELS, PROGRAM_DOMAINS, USER_DOMAINS};
use sos_parts::page::{Holds, Page, KERNEL_CODE_PAGES, PAGE_LEN, USER_CODE_PAGES};
use sos_types::Hart;

/// How many user programs there are: one for each user domain of the kernel's scope, and
/// one for each of the program's pieces (`records/briefs/133`, decided 5).
pub const USER_PROGRAMS: usize = USER_DOMAINS + PROGRAM_DOMAINS;

/// The user programs, by the name `cargo user` builds each under, in the order of
/// `Domain::entered`: the kernel's scope's user domains, then the program's pieces, its step
/// first and then the observers of its ring in seat order. The image of each goes in the
/// code pages of the user domain at its place.
pub const PROGRAMS: [&str; USER_PROGRAMS] = [
    "coordinator",
    "member-0",
    "member-1",
    "member-2",
    "step-a",
    "step-b",
    "program-step",
    "program-coordinator",
    "program-member-0",
    "program-member-1",
    "program-member-2",
];

/// The harts' kernels, by the name `cargo hart-kernels` builds each under, in the order of
/// the harts: the image of each goes in the code pages of that hart's kernel.
pub const KERNELS: [&str; HART_KERNELS] = ["h0", "h1", "h2", "h3"];

/// The machine every image is built for, as Cargo names it: the folder under a build's
/// folder that holds its images' profile's folder.
pub const MACHINE: &str = "riscv64imac-unknown-none-elf";

/// How many images boot's link lays: one for each user domain, the program's pieces among
/// them, and one for each hart's kernel: fifteen.
pub const IMAGES: usize = USER_PROGRAMS + HART_KERNELS;

/// An image boot's link lays, by whose it is: a user program, by its domain's
/// place in `Domain::entered`, or a hart's kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Laid {
    /// The program of the user domain at this place of `Domain::entered`: the kernel's
    /// scope's six, then the program's five.
    Program(usize),
    /// This hart's kernel.
    Kernel(Hart),
}

impl Laid {
    /// Its number in the link: a program's place, or, for a hart's kernel, its hart's place
    /// past the programs. It never saturates: a place is below the number of user programs
    /// or of harts, which the build holds.
    pub const fn number(self) -> usize {
        match self {
            Laid::Program(place) => place,
            Laid::Kernel(hart) => USER_PROGRAMS.saturating_add(hart.index()),
        }
    }

    /// Whether it names a program or a kernel there is: a program's place below the number
    /// of user programs. Every hart has a kernel.
    const fn is(self) -> bool {
        match self {
            Laid::Program(place) => place < USER_PROGRAMS,
            Laid::Kernel(_) => true,
        }
    }

    /// The image laid for `domain`: its program, for a user domain, the program's pieces'
    /// among them; its kernel, for a hart's kernel. Boot's own code, the program being
    /// linked, is in no domain and laid by none of these.
    pub fn of(domain: Domain) -> Option<Laid> {
        match domain {
            Domain::Observer(_) | Domain::Step(_) | Domain::Program(_) => Domain::entered()
                .position(|user| user == domain)
                .map(Laid::Program),
            Domain::HartKernel(hart) => Some(Laid::Kernel(hart)),
        }
    }

    /// The domain whose code it is, or `None` for a program's place past the user programs.
    pub fn domain(self) -> Option<Domain> {
        match self {
            Laid::Program(place) => Domain::entered().nth(place),
            Laid::Kernel(hart) => Some(Domain::HartKernel(hart)),
        }
    }

    /// The image and where it goes, or `None` where a number of it is past the machine's.
    pub fn image(self) -> Option<Image> {
        let (from, program, pages) = match self {
            Laid::Program(place) => (Programs::User, *PROGRAMS.get(place)?, USER_CODE_PAGES),
            Laid::Kernel(hart) => (Programs::Kernels, *hart.pick(&KERNELS), KERNEL_CODE_PAGES),
        };
        let domain = self.domain()?;
        let page = |nth| Some(Page::of(Holds::Code { domain, nth })?.machine_address());
        Some(Image {
            number: self.number(),
            domain,
            from,
            program,
            at: page(0)?,
            end: page(pages.checked_sub(1)?)?.checked_add(PAGE_LEN)?,
        })
    }
}

/// Every image boot's link lays, in the order of their numbers: the eleven user programs
/// in the order of `Domain::entered`, the kernel's scope's six and then the program's five,
/// then the four harts' kernels in the order of the harts. The one list of what is laid. It
/// is as long as there are images, so one left out does not build; and each must be at its
/// own number and name a program or a kernel there is, so one laid twice, out of its place,
/// or of no domain does not build either: the library's build refuses it, below, before any
/// test runs.
pub const LAID: [Laid; IMAGES] = [
    Laid::Program(0),
    Laid::Program(1),
    Laid::Program(2),
    Laid::Program(3),
    Laid::Program(4),
    Laid::Program(5),
    Laid::Program(6),
    Laid::Program(7),
    Laid::Program(8),
    Laid::Program(9),
    Laid::Program(10),
    Laid::Kernel(Hart::H0),
    Laid::Kernel(Hart::H1),
    Laid::Kernel(Hart::H2),
    Laid::Kernel(Hart::H3),
];

/// Whether every image of `laid` is at its own number, and names a program or a kernel
/// there is: so, with as many as there are images, each of the fifteen once and each in its
/// place.
const fn is_each_its_number(laid: &[Laid; IMAGES]) -> bool {
    let mut number = 0;
    let mut rest: &[Laid] = laid;
    while let [first, more @ ..] = rest {
        if first.number() != number || !first.is() {
            return false;
        }
        number = number.saturating_add(1);
        rest = more;
    }
    true
}

// The list of what is laid is the fifteen images, each at its own number, each its own
// domain's: a list that breaks this does not build.
const _: () = assert!(
    is_each_its_number(&LAID),
    "an image the link lays is left out, laid twice, out of its place, or of no domain"
);

/// Which build of boot this is, by the profile Cargo builds it by: the four harts'
/// kernels are built by the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    /// `cargo kernel`: Cargo's profile `release`.
    Optimised,
    /// `cargo kernel-dev`: Cargo's profile `dev`, which Cargo tells a build as `debug`.
    Unoptimised,
}

impl Build {
    /// The build Cargo names `profile` to a build script, or `None` for any other name.
    pub fn of(profile: &str) -> Option<Build> {
        match profile {
            "release" => Some(Build::Optimised),
            "debug" => Some(Build::Unoptimised),
            _ => None,
        }
    }

    /// The clock this build's kernels and programs run by, and boot's build holds each image
    /// it lays to: the clock's own for this build, which debug assertions choose for every
    /// program built for it.
    pub const fn clock(self) -> Clock {
        match self {
            Build::Optimised => sos_clock::OPTIMISED,
            Build::Unoptimised => sos_clock::UNOPTIMISED,
        }
    }
}

/// The folder in boot's build's own folder that holds each image's flat file, as boot's
/// build lays it from the ELF file the image's build made, under the folder of the profile
/// the image is built by: what the link reads.
pub const FLAT: &str = "flat";

/// The two builds that make the images boot's link lays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Programs {
    /// The eleven user programs, `cargo user` or `cargo user-dev`.
    User,
    /// The four harts' kernels, `cargo hart-kernels` or `cargo hart-kernels-dev`.
    Kernels,
}

impl Programs {
    /// Both builds, in the order their images are laid.
    pub const ALL: [Programs; 2] = [Programs::User, Programs::Kernels];

    /// The alias in `.cargo/config.toml` that runs this build for boot's `build`.
    pub const fn alias(self, build: Build) -> &'static str {
        match (self, build) {
            (Programs::User, Build::Optimised) => "user",
            (Programs::User, Build::Unoptimised) => "user-dev",
            (Programs::Kernels, Build::Optimised) => "hart-kernels",
            (Programs::Kernels, Build::Unoptimised) => "hart-kernels-dev",
        }
    }

    /// The folder this build is run in, inside the one boot's build names for the builds of
    /// images in the build folder, so that it shares nothing with boot's build nor with the
    /// other.
    pub const fn folder(self) -> &'static str {
        match self {
            Programs::User => "user",
            Programs::Kernels => "kernels",
        }
    }

    /// The folder under [`MACHINE`]'s that holds this build's images, for boot's
    /// `build`: the profile Cargo builds them by, as Cargo names its folder. The user
    /// programs are built small for both builds, by `user`, and for the unoptimised by
    /// `user-dev`, which is `user` with debug assertions on, as the unoptimised kernels
    /// have them: so the programs and the kernels of one build take their time from one
    /// clock, which debug assertions choose (`sos_clock::THIS_BUILD`).
    pub const fn profile(self, build: Build) -> &'static str {
        match (self, build) {
            (Programs::User, Build::Optimised) => "user",
            (Programs::User, Build::Unoptimised) => "user-dev",
            (Programs::Kernels, Build::Optimised) => "release",
            (Programs::Kernels, Build::Unoptimised) => "debug",
        }
    }

    /// The package this build builds, as Cargo names it: the name of its library, if it has
    /// one, with `_` for `-`, and the start of the names of its own build's folders.
    pub const fn package(self) -> &'static str {
        match self {
            Programs::User => "sos-user",
            Programs::Kernels => "sos-hart-kernels",
        }
    }

    /// The package's folder at the top of the workspace, which holds its `src/`.
    pub const fn source(self) -> &'static str {
        match self {
            Programs::User => "user",
            Programs::Kernels => "hart-kernels",
        }
    }

    /// The name of each image this build makes, in the order they are laid.
    pub const fn names(self) -> &'static [&'static str] {
        match self {
            Programs::User => &PROGRAMS,
            Programs::Kernels => &KERNELS,
        }
    }
}

/// One image and where it goes: its domain's code pages in the machine's memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Image {
    /// Its place in [`Image::all`], which names it in the script.
    pub number: usize,
    /// The domain whose code it is: a user domain, or a hart's kernel.
    pub domain: Domain,
    /// The build that makes it.
    pub from: Programs,
    /// The program's name, as its build makes it.
    pub program: &'static str,
    /// The machine's address of the domain's first code page.
    pub at: usize,
    /// Just past the domain's last code page.
    pub end: usize,
}

impl Image {
    /// The image of `domain`'s code, or `None` where a number of it is past the machine's
    /// numbers.
    pub fn of(domain: Domain) -> Option<Image> {
        Laid::of(domain)?.image()
    }

    /// The image of every one [`LAID`] names, in its order: every user domain's, in the
    /// order of `Domain::users`, then every hart's kernel's, in the order of the harts. As
    /// long as the list, so none can be left out on the way.
    pub fn all() -> [Option<Image>; IMAGES] {
        LAID.map(Laid::image)
    }
}

/// The part of the script read before its sections: the numbers of every image's pages,
/// and every image, read as it is, a flat file, from where boot's build lays it, in
/// [`FLAT`], from the file the image's build made for `build`. An image that cannot be
/// worked out is an error.
pub fn inputs(out: &mut impl Write, build: Build) -> fmt::Result {
    writeln!(
        out,
        "/* The images of the user programs and the harts' kernels: from images.rs and \
         parts. */"
    )?;
    for image in Image::all() {
        let Image {
            number, at, end, ..
        } = image.ok_or(fmt::Error)?;
        writeln!(out, "image_{number}_at = {at:#x};")?;
        writeln!(out, "image_{number}_end = {end:#x};")?;
    }
    // A file read under `TARGET(binary)` is its bytes as they are, in one section the
    // linker names `.data`; the target is put back for anything read after.
    writeln!(out, "TARGET(binary)")?;
    for image in Image::all() {
        let Image { from, program, .. } = image.ok_or(fmt::Error)?;
        let profile = from.profile(build);
        writeln!(out, "INPUT({FLAT}/{profile}/{program})")?;
    }
    writeln!(out, "TARGET(elf64-littleriscv)")
}

/// The lines of the script's memory the images may fill: for each, its domain's code
/// pages, under the image's own name. An image that cannot be worked out is an error.
pub fn regions(out: &mut impl Write) -> fmt::Result {
    for image in Image::all() {
        let Image {
            number, at, end, ..
        } = image.ok_or(fmt::Error)?;
        let length = end.checked_sub(at).ok_or(fmt::Error)?;
        writeln!(
            out,
            "    image_{number} (r) : ORIGIN = {at:#x}, LENGTH = {length:#x}"
        )?;
    }
    Ok(())
}

/// The part of the script inside its sections, for boot's `build`: each image in
/// its own section, in its domain's code pages, the whole of them, the rest zero; and the
/// checks the link makes of each. An image that cannot be worked out is an error.
///
/// The section takes the image's one section by the file's name, so no other input can
/// come into it, and fills the image's memory, [`regions`], which the linker refuses to
/// pass. The last check is of every two images: their sections, each whole pages, do not
/// meet.
pub fn sections(out: &mut impl Write, build: Build) -> fmt::Result {
    writeln!(out, "/* Each image in its domain's code pages. */")?;
    for image in Image::all() {
        let Image {
            number: n,
            program,
            domain,
            from,
            ..
        } = image.ok_or(fmt::Error)?;
        let profile = from.profile(build);
        writeln!(out, "/* {program}, the code of {domain:?} */")?;
        writeln!(out, ".image_{n} : {{")?;
        writeln!(out, "    KEEP(*/{profile}/{program}(.data))")?;
        writeln!(out, "    image_{n}_last = .;")?;
        writeln!(out, "    . = MAX(., image_{n}_end);")?;
        writeln!(out, "}} > image_{n}")?;
        writeln!(
            out,
            "ASSERT(image_{n}_last > image_{n}_at, \"the image of {program} is empty\")"
        )?;
        writeln!(
            out,
            "ASSERT(image_{n}_last <= image_{n}_end, \"the image of {program} is longer than \
             its domain's code pages\")"
        )?;
        writeln!(
            out,
            "ASSERT(ADDR(.image_{n}) == image_{n}_at && LOADADDR(.image_{n}) == image_{n}_at \
             && SIZEOF(.image_{n}) == image_{n}_end - image_{n}_at \
             && image_{n}_at % page_len == 0 && image_{n}_end % page_len == 0, \
             \"the image of {program} does not lie in its domain's code pages, the whole of \
             them\")"
        )?;
    }
    for (k, one) in Image::all().into_iter().enumerate() {
        let one = one.ok_or(fmt::Error)?;
        for other in Image::all().into_iter().skip(k.saturating_add(1)) {
            let other = other.ok_or(fmt::Error)?;
            let (i, j) = (one.number, other.number);
            writeln!(
                out,
                "ASSERT(ADDR(.image_{i}) + SIZEOF(.image_{i}) <= ADDR(.image_{j}) \
                 || ADDR(.image_{j}) + SIZEOF(.image_{j}) <= ADDR(.image_{i}), \
                 \"the images of {} and {} share a page\")",
                one.program, other.program
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
