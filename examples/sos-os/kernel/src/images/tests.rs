//! The tests of which image is whose: the lists name each user domain and each hart's kernel
//! once and each image once, each image is the program built for its domain, each build is
//! where the script reads its images from, and the numbers the script is given for each
//! domain are that domain's code pages, worked out here from every page of `parts`.

extern crate alloc;

use super::*;
use crate::layout::Layout;
use crate::text::Text;
use alloc::vec::Vec;
use alloc::{format, vec};
use sos_parts::program::Piece;
use sos_parts::tables::Doing;
use sos_types::{Seat, Side, Third};

/// Every user program's name and its source, written out here apart from the list under
/// test.
const SOURCES: [(&str, &str); USER_PROGRAMS] = [
    (
        "coordinator",
        include_str!("../../../user/src/bin/coordinator.rs"),
    ),
    (
        "member-0",
        include_str!("../../../user/src/bin/member-0.rs"),
    ),
    (
        "member-1",
        include_str!("../../../user/src/bin/member-1.rs"),
    ),
    (
        "member-2",
        include_str!("../../../user/src/bin/member-2.rs"),
    ),
    ("step-a", include_str!("../../../user/src/bin/step-a.rs")),
    ("step-b", include_str!("../../../user/src/bin/step-b.rs")),
    (
        "program-step",
        include_str!("../../../user/src/bin/program-step.rs"),
    ),
    (
        "program-coordinator",
        include_str!("../../../user/src/bin/program-coordinator.rs"),
    ),
    (
        "program-member-0",
        include_str!("../../../user/src/bin/program-member-0.rs"),
    ),
    (
        "program-member-1",
        include_str!("../../../user/src/bin/program-member-1.rs"),
    ),
    (
        "program-member-2",
        include_str!("../../../user/src/bin/program-member-2.rs"),
    ),
];

/// Every hart's kernel's name and its source, written out here apart from the list under
/// test.
const KERNEL_SOURCES: [(&str, &str); HART_KERNELS] = [
    ("h0", include_str!("../../../hart-kernels/src/bin/h0.rs")),
    ("h1", include_str!("../../../hart-kernels/src/bin/h1.rs")),
    ("h2", include_str!("../../../hart-kernels/src/bin/h2.rs")),
    ("h3", include_str!("../../../hart-kernels/src/bin/h3.rs")),
];

/// The line by which a program built for `domain` says who it is, written out from the
/// domain.
fn says(domain: Domain) -> &'static str {
    match domain {
        Domain::Observer(Seat::Coordinator) => {
            "const PROGRAM: Program = Program::Observer(Seat::Coordinator);"
        }
        Domain::Observer(Seat::Member(Third::Zero)) => {
            "const PROGRAM: Program = Program::Observer(Seat::Member(Third::Zero));"
        }
        Domain::Observer(Seat::Member(Third::One)) => {
            "const PROGRAM: Program = Program::Observer(Seat::Member(Third::One));"
        }
        Domain::Observer(Seat::Member(Third::Two)) => {
            "const PROGRAM: Program = Program::Observer(Seat::Member(Third::Two));"
        }
        Domain::Step(doing) if doing.side() == Side::A => {
            "const PROGRAM: Program = Program::Step(StepId::of::<0>(), Side::A);"
        }
        Domain::Step(_) => "const PROGRAM: Program = Program::Step(StepId::of::<0>(), Side::B);",
        Domain::Program(Piece::Step) => "const PROGRAM: Program = Program::ProgramStep;",
        Domain::Program(Piece::Observer(Seat::Coordinator)) => {
            "const PROGRAM: Program = Program::ProgramObserver(Seat::Coordinator);"
        }
        Domain::Program(Piece::Observer(Seat::Member(Third::Zero))) => {
            "const PROGRAM: Program = Program::ProgramObserver(Seat::Member(Third::Zero));"
        }
        Domain::Program(Piece::Observer(Seat::Member(Third::One))) => {
            "const PROGRAM: Program = Program::ProgramObserver(Seat::Member(Third::One));"
        }
        Domain::Program(Piece::Observer(Seat::Member(Third::Two))) => {
            "const PROGRAM: Program = Program::ProgramObserver(Seat::Member(Third::Two));"
        }
        Domain::HartKernel(Hart::H0) => "const HART: Hart = Hart::H0;",
        Domain::HartKernel(Hart::H1) => "const HART: Hart = Hart::H1;",
        Domain::HartKernel(Hart::H2) => "const HART: Hart = Hart::H2;",
        Domain::HartKernel(Hart::H3) => "const HART: Hart = Hart::H3;",
    }
}

/// Every domain whose code is an image the link lays, written out: the user domains, then
/// the program's pieces, its step first, then the harts' kernels.
fn laid() -> impl Iterator<Item = Domain> {
    let pieces = [
        Piece::Step,
        Piece::Observer(Seat::Coordinator),
        Piece::Observer(Seat::Member(Third::Zero)),
        Piece::Observer(Seat::Member(Third::One)),
        Piece::Observer(Seat::Member(Third::Two)),
    ];
    Domain::users()
        .chain(pieces.map(Domain::Program))
        .chain(Domain::hart_kernels())
}

/// Every image, each worked out.
fn images() -> impl Iterator<Item = Image> {
    Image::all().into_iter().map(Option::unwrap)
}

#[test]
fn the_lists_name_each_user_domain_and_each_hart_s_kernel_once_and_each_image_once() {
    let mut count = 0;
    for (k, image) in images().enumerate() {
        assert_eq!(Image::of(image.domain), Some(image));
        assert_eq!(image.number, k);
        assert!(!image.program.is_empty(), "{image:?}");
        let domains = images().filter(|other| other.domain == image.domain);
        assert_eq!(domains.count(), 1, "{image:?}");
        let programs = images().filter(|other| other.program == image.program);
        assert_eq!(programs.count(), 1, "{image:?}");
        count += 1;
    }
    assert_eq!(count, IMAGES);
    assert_eq!(IMAGES, 15);
    assert!(images().map(|image| image.domain).eq(laid()));
    // Every domain's code is an image the link lays: boot's own, which is in no domain, is
    // the program being linked.
    for domain in Domain::all() {
        assert_eq!(Image::of(domain).map(|image| image.domain), Some(domain));
    }
    for image in images() {
        let from = if image.domain.is_user() {
            Programs::User
        } else {
            Programs::Kernels
        };
        assert_eq!(image.from, from, "{image:?}");
    }
}

#[test]
fn the_images_laid_are_the_eleven_programs_then_the_four_kernels_each_at_its_number() {
    let want = [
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
    assert_eq!(LAID, want);
    for (number, laid) in LAID.into_iter().enumerate() {
        assert_eq!(laid.number(), number, "{laid:?}");
        let image = laid.image().unwrap();
        assert_eq!(image.number, number, "{laid:?}");
        assert_eq!(Some(image.domain), laid.domain(), "{laid:?}");
    }
    assert!(Image::all()
        .into_iter()
        .map(|image| image.unwrap().domain)
        .eq(laid()));
    // Each is its own domain's, and a domain is laid by its own: none but these fifteen.
    for domain in laid() {
        let laid = Laid::of(domain).unwrap();
        assert_eq!(laid.domain(), Some(domain));
    }
    assert_eq!(Laid::Program(11).domain(), None);
    assert!(!is_each_its_number(&[Laid::Program(0); IMAGES]));
}

/// The three checks the link makes of image `n`, `program`, written out in full.
fn checks(n: usize, program: &str) -> [Text; 3] {
    [
        text(format_args!(
            "ASSERT(image_{n}_last > image_{n}_at, \"the image of {program} is empty\")\n"
        )),
        text(format_args!(
            "ASSERT(image_{n}_last <= image_{n}_end, \"the image of {program} is longer \
             than its domain's code pages\")\n"
        )),
        text(format_args!(
            "ASSERT(ADDR(.image_{n}) == image_{n}_at && LOADADDR(.image_{n}) == image_{n}_at \
             && SIZEOF(.image_{n}) == image_{n}_end - image_{n}_at && image_{n}_at % \
             page_len == 0 && image_{n}_end % page_len == 0, \"the image of {program} does \
             not lie in its domain's code pages, the whole of them\")\n"
        )),
    ]
}

#[test]
fn each_image_s_checks_are_written_whole_an_empty_image_refused_and_where_it_is_loaded_from_held() {
    for build in [Build::Optimised, Build::Unoptimised] {
        let mut script = Text::new();
        sections(&mut script, build).unwrap();
        let script = script.as_str();
        for image in images() {
            for check in checks(image.number, image.program) {
                assert_eq!(
                    script.matches(check.as_str()).count(),
                    1,
                    "{}",
                    check.as_str()
                );
            }
        }
    }
}

#[test]
fn each_image_is_the_program_built_for_its_domain() {
    let mut count = 0;
    for image in images() {
        let (_, source) = SOURCES
            .iter()
            .chain(KERNEL_SOURCES.iter())
            .find(|(name, _)| *name == image.program)
            .unwrap();
        let says = says(image.domain);
        assert!(!says.is_empty());
        assert_eq!(source.matches(says).count(), 1, "{image:?}");
        count += 1;
    }
    assert_eq!(count, SOURCES.len() + KERNEL_SOURCES.len());
    let side_a = Doing::all().next().unwrap();
    assert_eq!(side_a.side(), Side::A);
    assert_eq!(Image::of(Domain::Step(side_a)).unwrap().program, "step-a");
    assert_eq!(
        Image::of(Domain::HartKernel(Hart::H2)).unwrap().program,
        "h2"
    );
}

#[test]
fn the_four_kernels_sources_differ_in_their_hart_alone() {
    let (_, first) = KERNEL_SOURCES[0];
    for (hart, (_, source)) in Hart::ALL.into_iter().zip(KERNEL_SOURCES) {
        let n = hart.index();
        let as_h0 = source.replace(&format!("H{n}"), "H0");
        assert_eq!(as_h0, first, "{hart:?}");
    }
}

/// Each build of boot holds its images to its own build's clock, the clock's optimised
/// or unoptimised one, whatever this library was itself built with; and lays each image's
/// flat file in a folder of boot's build's own, `flat`.
#[test]
fn each_build_holds_its_images_to_its_own_build_s_clock_and_lays_them_in_flat() {
    assert_eq!(Build::Optimised.clock(), sos_clock::OPTIMISED);
    assert_eq!(Build::Unoptimised.clock(), sos_clock::UNOPTIMISED);
    assert_eq!(FLAT, "flat");
}

#[test]
fn a_build_is_named_by_cargo_s_profile_and_by_nothing_else() {
    assert_eq!(Build::of("release"), Some(Build::Optimised));
    assert_eq!(Build::of("debug"), Some(Build::Unoptimised));
    for other in ["", "dev", "user", "Release", "release ", "bench", "test"] {
        assert_eq!(Build::of(other), None, "{other}");
    }
}

/// The words of the alias `name`, in `.cargo/config.toml`.
fn alias(name: &str) -> impl Iterator<Item = &'static str> {
    const CONFIG: &str = include_str!("../../../.cargo/config.toml");
    let mut lines = CONFIG
        .lines()
        .filter(|line| line.split_whitespace().next() == Some(name));
    let line = lines.next().unwrap();
    assert_eq!(lines.next(), None, "{name}");
    line.split(['"', ' ']).filter(|word| !word.is_empty())
}

#[test]
fn each_alias_builds_its_programs_for_the_machine_by_the_profile_the_script_reads_from() {
    for build in [Build::Optimised, Build::Unoptimised] {
        let user = Programs::User;
        let want = [
            user.alias(build),
            "=",
            "build",
            "--package",
            "sos-user",
            "--bins",
            "--target",
            MACHINE,
            "--profile",
            user.profile(build),
        ];
        assert!(alias(user.alias(build)).eq(want), "{build:?}");
        let kernels = Programs::Kernels;
        let mut want = vec![
            kernels.alias(build),
            "=",
            "build",
            "--package",
            "sos-hart-kernels",
            "--bins",
            "--target",
            MACHINE,
        ];
        // Cargo's `dev` profile is the one a build without a profile named is built by,
        // and its folder is `debug`; `release` is named by `--release`.
        match build {
            Build::Optimised => {
                assert_eq!(kernels.profile(build), "release");
                want.push("--release");
            }
            Build::Unoptimised => assert_eq!(kernels.profile(build), "debug"),
        }
        assert!(alias(kernels.alias(build)).eq(want), "{build:?}");
        // The user programs are built small for both builds, and for each with debug
        // assertions where its kernels have them, so that both take their time from one
        // clock, `sos_clock::THIS_BUILD`, which debug assertions choose.
        let (users, kernels) = match build {
            Build::Optimised => ("user", "release"),
            Build::Unoptimised => ("user-dev", "debug"),
        };
        assert_eq!(
            (user.alias(build), user.profile(build)),
            (users, users),
            "{build:?}"
        );
        assert_eq!(Programs::Kernels.profile(build), kernels, "{build:?}");
    }
    assert_eq!(Programs::User.folder(), "user");
    assert_eq!(Programs::Kernels.folder(), "kernels");
    assert_eq!(Programs::User.names(), &PROGRAMS[..]);
    assert_eq!(Programs::Kernels.names(), &KERNELS[..]);
}

/// The lines of the workspace's manifest's section `name`, from its heading to the next.
fn section(name: &str) -> Vec<&'static str> {
    const MANIFEST: &str = include_str!("../../../Cargo.toml");
    let heading = text(format_args!("[{name}]"));
    MANIFEST
        .lines()
        .skip_while(|line| *line != heading.as_str())
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

#[test]
fn the_user_programs_of_each_build_have_debug_assertions_where_its_kernels_have_them() {
    // `release`, which the optimised kernels are built by, and `user`, which inherits it,
    // turn none on; `dev`, the unoptimised kernels', has them by Cargo's own default, and
    // `user-dev` is `user` with them on and nothing else changed.
    assert!(!section("profile.release").contains(&"debug-assertions = true"));
    assert_eq!(section("profile.user")[0], "inherits = \"release\"");
    assert!(!section("profile.user").contains(&"debug-assertions = true"));
    assert_eq!(section("profile.dev"), Vec::<&str>::new());
    assert_eq!(
        section("profile.user-dev"),
        ["inherits = \"user\"", "debug-assertions = true"]
    );
}

/// Text written from `args`.
fn text(args: fmt::Arguments) -> Text {
    let mut text = Text::new();
    text.write_fmt(args).unwrap();
    text
}

/// The number written in hex just after `before` in the one line of `script` that begins
/// with it, read back from the text.
fn given(script: &str, before: fmt::Arguments) -> usize {
    let before = text(before);
    let mut lines = script
        .lines()
        .filter_map(|line| line.strip_prefix(before.as_str()));
    let after = lines.next().unwrap();
    assert_eq!(lines.next(), None, "{}", before.as_str());
    let digits = after
        .find(|c: char| !c.is_ascii_hexdigit())
        .unwrap_or(after.len());
    usize::from_str_radix(&after[..digits], 16).unwrap()
}

/// How many code pages `domain` has, written out: a user domain's 16, a kernel's 128.
fn code_pages(domain: Domain) -> usize {
    if domain.is_user() {
        16
    } else {
        128
    }
}

#[test]
fn the_numbers_the_script_is_given_for_each_domain_are_that_domain_s_code_pages() {
    let mut script = Text::new();
    inputs(&mut script, Build::Optimised).unwrap();
    regions(&mut script).unwrap();
    let script = script.as_str();
    let kernel_end = Layout::of().unwrap().code_end;
    let mut domains = 0;
    for (number, domain) in laid().enumerate() {
        let at = given(script, format_args!("image_{number}_at = 0x"));
        let end = given(script, format_args!("image_{number}_end = 0x"));
        let region = text(format_args!("    image_{number} (r) : ORIGIN = 0x"));
        let origin = given(script, format_args!("{}", region.as_str()));
        let length = given(
            script,
            format_args!("{}{origin:x}, LENGTH = 0x", region.as_str()),
        );
        assert_eq!((origin, origin + length), (at, end), "{domain:?}");
        // Every page from `at` to `end` is a code page of the domain, in order, and every
        // code page of the domain is one of them.
        let mut pages = 0;
        for page in Page::all() {
            let address = page.machine_address();
            let inside = (at..end).contains(&address);
            match page.holds() {
                Holds::Code { domain: owner, nth } if owner == domain => {
                    assert!(inside, "{page:?}");
                    assert_eq!(address, at + nth * PAGE_LEN, "{page:?}");
                    pages += 1;
                }
                _ => assert!(!inside, "{domain:?} {page:?}"),
            }
        }
        assert_eq!(pages, code_pages(domain), "{domain:?}");
        assert_eq!(end - at, code_pages(domain) * PAGE_LEN, "{domain:?}");
        assert!(at >= kernel_end, "{domain:?}");
        domains += 1;
    }
    assert_eq!(domains, 15);
}

#[test]
fn the_script_reads_each_image_as_the_flat_file_boot_s_build_lays_from_its_build_and_nothing_else()
{
    for (build, users, profile) in [
        (Build::Optimised, "user", "release"),
        (Build::Unoptimised, "user-dev", "debug"),
    ] {
        let mut script = Text::new();
        inputs(&mut script, build).unwrap();
        let mut lines = script
            .as_str()
            .lines()
            .skip_while(|line| *line != "TARGET(binary)");
        assert_eq!(lines.next(), Some("TARGET(binary)"));
        for program in PROGRAMS {
            let want = text(format_args!("INPUT(flat/{users}/{program})"));
            assert_eq!(lines.next(), Some(want.as_str()));
        }
        for kernel in KERNELS {
            let want = text(format_args!("INPUT(flat/{profile}/{kernel})"));
            assert_eq!(lines.next(), Some(want.as_str()));
        }
        assert_eq!(lines.next(), Some("TARGET(elf64-littleriscv)"));
        assert_eq!(lines.next(), None);
        assert_eq!(script.as_str().matches("INPUT(").count(), 15);
    }
}

#[test]
fn each_image_has_one_section_at_its_numbers_and_is_held_by_the_link_s_checks() {
    for build in [Build::Optimised, Build::Unoptimised] {
        let mut script = Text::new();
        sections(&mut script, build).unwrap();
        let script = script.as_str();
        for image in images() {
            let n = image.number;
            let program = image.program;
            let profile = image.from.profile(build);
            let section = text(format_args!(
                ".image_{n} : {{\n    \
                 KEEP(*/{profile}/{program}(.data))\n    \
                 image_{n}_last = .;\n    \
                 . = MAX(., image_{n}_end);\n}} > image_{n}\n"
            ));
            assert_eq!(script.matches(section.as_str()).count(), 1, "{program}");
            for check in [
                text(format_args!("the image of {program} is empty")),
                text(format_args!(
                    "the image of {program} is longer than its domain's code pages"
                )),
                text(format_args!(
                    "the image of {program} does not lie in its domain's code pages"
                )),
            ] {
                assert_eq!(
                    script.matches(check.as_str()).count(),
                    1,
                    "{}",
                    check.as_str()
                );
            }
            for other in images().filter(|other| other.number > n) {
                let check = text(format_args!(
                    "the images of {program} and {} share a page",
                    other.program
                ));
                assert_eq!(
                    script.matches(check.as_str()).count(),
                    1,
                    "{}",
                    check.as_str()
                );
            }
        }
        // Each two of the fifteen once: 15 * 14 / 2.
        assert_eq!(script.matches("share a page").count(), 105);
    }
}

/// The manifest of each build's package, as the workspace has it.
fn manifest(programs: Programs) -> &'static str {
    match programs {
        Programs::User => include_str!("../../../user/Cargo.toml"),
        Programs::Kernels => include_str!("../../../hart-kernels/Cargo.toml"),
    }
}

#[test]
fn each_build_names_its_package_and_its_folder_as_the_workspace_has_them() {
    const WORKSPACE: &str = include_str!("../../../Cargo.toml");
    for programs in Programs::ALL {
        let named = alloc::format!("name = \"{}\"", programs.package());
        assert_eq!(
            manifest(programs).lines().nth(1),
            Some(named.as_str()),
            "{programs:?}"
        );
        let member = alloc::format!("\"{}\"", programs.source());
        assert!(WORKSPACE.contains(member.as_str()), "{programs:?}");
    }
}
