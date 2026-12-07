//! Boot's build. It says, once, whether boot is being built for the machine: a RISC-V
//! target with no operating system under it. If it is, the build sets the `machine` cfg,
//! which is all the code asks, builds the user programs and the four harts' kernels, and
//! links the program by its own script, `boot.ld`, with each image in its domain's code
//! pages. A build for the host builds no image and needs none.
//!
//! It is the one build that starts others. What boot and the kernels share are two
//! libraries, `sos-kernel` and `sos-machine`, whose builds start none, so no build that uses
//! them builds itself (`harts.md`, "The harts"). This build takes from the library of plain
//! logic, as a dependency of its own: the layout, `layout`, which works every number of the
//! linker's script out from `parts`; which image goes in which pages, `images`; and the
//! checks of its own sources, `program_runner` and `own_files`.
//!
//! The script's numbers are not written in it. The build writes them into `layout.ld` in
//! the build's own folder, which the script includes: the memory the image may fill, the
//! kernel's code's bound from the start `parts` names, and a symbol for each number the
//! script checks or the code uses. So the script and the code take every number from one
//! place, and the link fails if the two disagree.
//!
//! The build runs each build of images, `images::Programs`, as its alias does: the user
//! programs' as `cargo user` does, and the four kernels' as `cargo hart-kernels` does for
//! the optimised build of boot and `cargo hart-kernels-dev` for the unoptimised,
//! `images::Build`, which Cargo's name for this build's profile says and nothing else. Each
//! is run in a folder of its own, `nested`: not inside the build's own folder, which Cargo
//! lays deep, but in the build folder's own `images/<profile>/`, so that the paths its
//! builds make are short enough for the host's linker from a deep workspace; with nothing of
//! this build's settings; fails, with what that build printed, if it fails; and is run again
//! when anything its images are built from changes. Then it reads each of the four kernels
//! as boot's link lays it, by the library's `as_laid::kernel`, the one function boot reads
//! each with where it lies (`records/briefs/63`, decided 5): its first code page whole, by
//! the library's reader, against that hart's numbers, which the library works out here as
//! each kernel works out its own where it is compiled, every part at its place and every
//! other byte zero; and the rest of the first run of its code pages, its instructions, by
//! the library's two looks, `past`: at every instruction, read one after another, nothing
//! that changes what the machine does under it, and at every second byte between, no write
//! of the trap address, the table's word or the status, no return to user mode and no call
//! of the firmware. It refuses to link a kernel that is not as designed, saying which hart,
//! where, what should be there and what is (`harts.md`, "The harts", how a hart begins;
//! "How it is built, in order", step 6). It is run again whenever a built kernel's file
//! changes. Then it
//! writes boot's own first code page, the library's `boot_page`, a jump and stops, whole, to
//! a file of its own, and the part of the script that lays that file, and nothing else, at
//! the start of boot's code, `first_page.ld`; boot's program source holds no part of the
//! page, so boot as built holds the page as designed, byte for byte, and the script refuses a
//! page of any other length or place. Then it writes the images' numbers and the files they
//! are read from into `layout.ld`, and their sections and the link's checks of them into
//! `images.ld`, which the script includes among its sections.
//!
//! Every build of images is handed the period this build's clock was compiled with,
//! `sos_clock::SAID`, explicitly, in its environment and as Cargo's setting from the command
//! line, whatever its environment says. A settings file that sets the variable too is not
//! outranked (`records/briefs/110-handback.md`, part 3): in the plain form it fails the
//! build, in Cargo's words, and in the forced table form it wins, for boot's own clock as
//! for every image's, so the run still has one clock. Each makes its programs as
//! the linker's ELF files, which carry the lengths of the clock each was built with;
//! `carried` reads them, refuses an image whose lengths are not this build's clock's, and
//! lays each file's loaded sections, from the first, as the flat file the link and every
//! read below take, in `images::FLAT`. The script holds boot's own carried lengths to the
//! same clock (`records/briefs/103`, decided 4).
//!
//! It also tells the linker to fail on any section the script does not place, and the
//! script itself gathers any such section and refuses it, so that the script's checks count
//! every section of the image.
//!
//! Once the images are built it holds what the compiler says it read for each program, and
//! for boot, to the program's own `src/` and what its build wrote for it, `compiled`
//! (`records/briefs/69`, decided 6). Before that, for the host and the machine alike, it reads
//! every file under `src/`, whatever its name, and hands them to the library's
//! `program_runner::check` and `own_files::check`: a program whose code names any of
//! `period`'s ways to run a piece, in any file, or takes a file from outside its own `src/`
//! as that reading reads it, by the attribute `path` or an include macro, or whose assembly
//! text names a file, does not build. It is run again when any file under `src/` changes.
//!
//! It also works out the number of each image as the link lays it, `held::number`, and writes
//! the fifteen into `layout.ld` as symbols, which boot's own read-only data takes; boot holds each
//! image where it lies to its number (decided 1).
//!
//! And no image holds a path of the machine that built it (`records/briefs/106`, item 5),
//! `folders`: every build of images is handed the compiler's remapping of the toolchain's
//! folder of the language's library's sources to the name the library was built with,
//! worked out when this build runs, and each image as laid is refused where it holds a
//! folder of this machine's as this build knows them. The linker is handed the folders it
//! searches named from the workspace's top, so the symbols it gives the files it lays whole
//! name none either.

#[path = "build/carried.rs"]
mod carried;
#[path = "build/compiled.rs"]
mod compiled;
#[path = "build/folders.rs"]
mod folders;
#[path = "build/nested.rs"]
mod nested;

use sos_kernel::hart_layout::HartLayout;
use sos_kernel::harts::CARRIERS;
use sos_kernel::images::{self, Build, Image, Programs};
use sos_kernel::routine::Handed;
use sos_kernel::{as_laid, boot_page, held, hypervisor, layout, own_files, past, program_runner};
use sos_parts::domain::Domain;
use sos_parts::paged::WORD_LEN;
use std::error::Error;
use std::ffi::OsStr;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rustc-check-cfg=cfg(machine)");
    println!("cargo::rerun-if-changed=boot.ld");
    println!("cargo::rerun-if-changed=src");
    let folder = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    sources_hold(&folder.join("src"))?;
    let arch = env::var("CARGO_CFG_TARGET_ARCH")?;
    let os = env::var("CARGO_CFG_TARGET_OS")?;
    if arch == "riscv64" && os == "none" {
        let top = folder
            .parent()
            .ok_or("boot's folder has no workspace above it")?;
        let out = PathBuf::from(env::var("OUT_DIR")?);
        let profile = env::var("PROFILE")?;
        let build = Build::of(&profile)
            .ok_or_else(|| format!("no build of boot is built by {profile:?}"))?;
        let nested = nested::Nested::of(&out, &env::var("TARGET")?)?;
        let folders = folders_of_this_machine(top, &nested.build_folder)?;
        let mut libraries = compiled::Libraries::new();
        for programs in Programs::ALL {
            let into = nested.images.join(programs.folder());
            let said = build_images(top, &into, programs, build, folders.remap()?)?;
            compiled::programs(top, &into, programs, build)?;
            hold_and_lay(&into, &out, programs, build)?;
            hold_no_folder(&out, programs, build, &folders)?;
            if programs == Programs::Kernels {
                libraries = compiled::libraries(&said, &deps(&into, programs, build));
            }
        }
        let kernels = Programs::Kernels;
        let made = deps(&nested.images.join(kernels.folder()), kernels, build);
        compiled::boot(top, &out, &libraries, &made, build)?;
        kernels_are_as_designed(&out, build)?;
        let numbers = laid_numbers(&out, build)?;
        let page = boot_page::page(hypervisor::MACHINE)
            .ok_or("boot's first code page as designed does not fit its instructions")?;
        fs::write(out.join(FIRST_PAGE), page)?;
        fs::write(out.join("first_page.ld"), first_page_section()?)?;
        let layout = layout::Layout::of().ok_or("boot's layout is past the machine's numbers")?;
        fs::write(out.join("layout.ld"), script(&layout, build, &numbers)?)?;
        let mut sections = String::new();
        images::sections(&mut sections, build)?;
        fs::write(out.join("images.ld"), sections)?;
        // The linker finds the script in the package's folder, which Cargo names, and the
        // numbers, the images' sections and the images in the build's own folder. Each is
        // named from the workspace's top, where the compiler, and the linker it runs, are
        // run, where it lies under it: the linker names the symbols of each file it lays
        // whole by the path it found it at, so boot's file holds no folder of this machine's
        // by them (`records/briefs/106`, item 5).
        println!("cargo::rustc-cfg=machine");
        println!(
            "cargo::rustc-link-search=native={}",
            from_top(top, &folder).display()
        );
        println!(
            "cargo::rustc-link-search=native={}",
            from_top(top, &out).display()
        );
        println!("cargo::rustc-link-arg-bins=-Tboot.ld");
        println!("cargo::rustc-link-arg-bins=--orphan-handling=error");
    }
    Ok(())
}

/// Refuses the program's sources, every file under `src`, if any names one of
/// `period`'s ways to run a piece, by `program_runner::check`, or takes a file by its path
/// from outside `src`, by `own_files::check`. A file that cannot be read refuses them too.
fn sources_hold(src: &Path) -> Result<(), Box<dyn Error>> {
    let mut files = Vec::new();
    sources_under(src, src, &mut files)?;
    let each = || {
        files
            .iter()
            .map(|(file, text)| (file.as_str(), text.as_str()))
    };
    program_runner::check(each()).map_err(|misnamed| {
        format!(
            "boot names a way of period's to run a piece, which only the library's \
             run::Run::run may: {misnamed:?}"
        )
    })?;
    own_files::check(each()).map_err(|outside| {
        format!(
            "boot takes a file by its path from outside its own src, where only a library \
             may share it: {outside:?}"
        )
    })?;
    Ok(())
}

/// Every file under `folder`, at any depth, whatever its name, put in `files` with its path
/// from `src`, folders joined by `/`, and its text: a file that is no `.rs` file can be
/// taken in by a module's path or an include macro, so it is held as any other
/// (`records/briefs/69`, decided 6).
fn sources_under(
    src: &Path,
    folder: &Path,
    files: &mut Vec<(String, String)>,
) -> Result<(), Box<dyn Error>> {
    for found in fs::read_dir(folder)? {
        let path = found?.path();
        if path.is_dir() {
            sources_under(src, &path, files)?;
        } else {
            let from_src = path.strip_prefix(src)?;
            let names: Vec<String> = from_src
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect();
            // Read as text whatever it holds: bytes that are no text are read as a mark
            // that stands for them, which no path or name holds.
            let text = String::from_utf8_lossy(&fs::read(&path)?).into_owned();
            files.push((names.join("/"), text));
        }
    }
    Ok(())
}

/// `folder` as named from the workspace's top, `top`, where it lies under it; otherwise as
/// it is.
fn from_top(top: &Path, folder: &Path) -> PathBuf {
    folder
        .strip_prefix(top)
        .map_or_else(|_| folder.to_path_buf(), Path::to_path_buf)
}

/// Holds every image the build of `programs` made into `into`, for `build`, to boot's own
/// clock, by `carried::flat`, and writes each one's flat file into `out`, where boot's link
/// reads it, `images::FLAT/<profile>/<program>`. Refuses the first image that is no ELF
/// file, carries no lengths, or carries lengths not boot's own, saying both. Cargo runs this
/// build again when a built file changes.
fn hold_and_lay(
    into: &Path,
    out: &Path,
    programs: Programs,
    build: Build,
) -> Result<(), Box<dyn Error>> {
    let own = carried::Own {
        lengths: build.clock().lengths(),
        set: sos_clock::SET,
    };
    let profile = programs.profile(build);
    let made = into.join(images::MACHINE).join(profile);
    let laid = out.join(images::FLAT).join(profile);
    fs::create_dir_all(&laid)?;
    for program in programs.names() {
        let file = made.join(program);
        println!("cargo::rerun-if-changed={}", file.display());
        let flat = carried::flat(program, programs.alias(build), &fs::read(&file)?, own)?;
        fs::write(laid.join(program), flat)?;
    }
    Ok(())
}

/// The folders of this machine, which `folders::Folders` holds every image to: from the
/// environment Cargo hands the build, the workspace's top, `top`, and the build folder,
/// `build_folder`, which holds this build's own folder and those of the builds of images; and
/// from the compiler Cargo names, its folder, its folder of the language's library's sources
/// where it has one, and its commit.
fn folders_of_this_machine(
    top: &Path,
    build_folder: &Path,
) -> Result<folders::Folders, Box<dyn Error>> {
    let compiler = env::var_os("RUSTC").ok_or("Cargo did not say where the compiler is")?;
    let sysroot = asked(&compiler, &["--print", "sysroot"])?.trim().to_owned();
    let said = asked(&compiler, &["-vV"])?;
    let library = PathBuf::from(&sysroot)
        .join("lib")
        .join("rustlib")
        .join("src")
        .join("rust");
    let mut known = vec![
        ("the toolchain's folder", sysroot),
        ("the workspace's folder", top.display().to_string()),
        ("the build folder", build_folder.display().to_string()),
    ];
    for (what, name) in [
        ("the user's home", "USERPROFILE"),
        ("the user's home", "HOME"),
        ("Cargo's home", "CARGO_HOME"),
        ("rustup's home", "RUSTUP_HOME"),
    ] {
        if let Some(folder) = env::var_os(name) {
            known.push((what, folder.to_string_lossy().into_owned()));
        }
    }
    let library = library.is_dir().then(|| library.display().to_string());
    Ok(folders::Folders::of(known, library, &said)?)
}

/// What `compiler` says when asked `arguments`.
fn asked(compiler: &OsStr, arguments: &[&str]) -> Result<String, String> {
    let done = Command::new(compiler)
        .args(arguments)
        .output()
        .map_err(|error| format!("the compiler could not be asked {arguments:?}: {error}"))?;
    if !done.status.success() {
        return Err(format!(
            "the compiler refused {arguments:?}, {}",
            done.status
        ));
    }
    Ok(String::from_utf8_lossy(&done.stdout).into_owned())
}

/// Refuses the build where an image of `programs`, laid for `build` as its flat file in
/// `out`, holds a folder of this machine's, by `folders::Folders::refuse`
/// (`records/briefs/106`, item 5).
fn hold_no_folder(
    out: &Path,
    programs: Programs,
    build: Build,
    folders: &folders::Folders,
) -> Result<(), Box<dyn Error>> {
    let laid = out.join(images::FLAT).join(programs.profile(build));
    for program in programs.names() {
        folders.refuse(program, &fs::read(laid.join(program))?)?;
    }
    Ok(())
}

/// Runs the build of `programs` for `build` by its alias, `cargo user` or `cargo
/// hart-kernels` or `cargo hart-kernels-dev`, from the top of the workspace, into `into`, a
/// folder of its own in the build folder, `nested`, and says what it was built from.
///
/// It is run with this build's environment less every setting of Cargo's or the
/// compiler's, [`kept`], so it builds what the alias typed at the top of the working copy
/// builds, whatever this build was started with. If it fails, so does this build, with
/// what it printed. Cargo runs this build again when a file it names changes:
/// [`built_from`].
fn build_images(
    top: &Path,
    into: &Path,
    programs: Programs,
    build: Build,
    remap: Option<String>,
) -> Result<String, Box<dyn Error>> {
    let cargo = env::var_os("CARGO").ok_or("Cargo did not say where it is")?;
    let alias = programs.alias(build);
    // Cargo says what it made as one message of JSON to a line, and prints what the compiler
    // says as it would: which libraries it made is read from it, for the compiler's list of
    // boot's own.
    // The period every program of the run takes its clock from: the text the clock was
    // compiled with for this build, handed explicitly, in the environment and as Cargo's
    // setting from the command line (`records/briefs/103`, decided 4). It does not outrank a
    // settings file's: one in the plain form fails the build, in Cargo's words, and one in the
    // forced table form wins, boot's own clock with it (`records/briefs/110-handback.md`,
    // part 3).
    let value = format!("env.{}.value={:?}", sos_clock::VARIABLE, sos_clock::SAID);
    let force = format!("env.{}.force=true", sos_clock::VARIABLE);
    // The remapping of the toolchain's folder of the library's sources, so that no image
    // holds it (`records/briefs/106`, item 5): the compiler's own setting, handed as Cargo's.
    let remap: Vec<String> = remap
        .into_iter()
        .flat_map(|remap| ["--config".to_owned(), remap])
        .collect();
    let done = Command::new(cargo)
        .current_dir(top)
        .env_clear()
        .envs(env::vars_os().filter(|(name, _)| kept(name)))
        .env(sos_clock::VARIABLE, sos_clock::SAID)
        .args(["--config", &value, "--config", &force])
        .args(&remap)
        .arg(alias)
        .arg("--target-dir")
        .arg(into)
        .arg("--message-format=json-render-diagnostics")
        .output()?;
    if !done.status.success() {
        // What it printed, as it printed it, which Cargo shows with this build's failure.
        eprint!(
            "{}{}",
            String::from_utf8_lossy(&done.stdout),
            String::from_utf8_lossy(&done.stderr)
        );
        return Err(format!("the build `cargo {alias}` failed, {}", done.status).into());
    }
    for path in built_from(top, into, programs, build)? {
        println!("cargo::rerun-if-changed={}", path.display());
    }
    Ok(String::from_utf8_lossy(&done.stdout).into_owned())
}

/// The folder the build of `programs` for `build`, run into `into`, puts what it made for the
/// machine, its libraries and the compiler's lists among them.
fn deps(into: &Path, programs: Programs, build: Build) -> PathBuf {
    into.join(images::MACHINE)
        .join(programs.profile(build))
        .join("deps")
}

/// Reads each of the four kernels the build of the four laid in `into`, for `build`, as
/// boot's link lays it, its file and zeros after it, by the library's `as_laid::kernel`, the
/// function boot reads it with where it lies: its first code page whole, by the library's
/// reader, against that hart's numbers as the library works them out here, on the host, from
/// the data of which hart carries which; and the rest of the first run of its code pages,
/// its instructions, by the library's two looks, `past`. It refuses the build at the first
/// kernel that is not as designed, saying which hart, where, what should be there and what
/// is (`records/briefs/63`, decided 5). The read-only data past the run is not read: no
/// table maps it to run.
///
/// Cargo runs this build again whenever a built kernel's file changes, which it names, so a
/// file changed after a good build is read again before any link takes it.
fn kernels_are_as_designed(out: &Path, build: Build) -> Result<(), Box<dyn Error>> {
    let images = out
        .join(images::FLAT)
        .join(Programs::Kernels.profile(build));
    for image in Image::all() {
        let image = image.ok_or("an image's place is past the machine's numbers")?;
        let Domain::HartKernel(hart) = image.domain else {
            continue;
        };
        let program = image.program;
        let file = images.join(program);
        let mut laid = fs::read(&file)?;
        if laid.len() < past::TO {
            laid.resize(past::TO, 0);
        }
        let words = laid
            .as_chunks::<WORD_LEN>()
            .0
            .iter()
            .map(|word| Ok::<_, ()>(*word));
        let handed = Handed::of(&CARRIERS, hart)
            .ok_or_else(|| format!("the numbers of {hart:?}'s routine cannot be worked out"))?;
        as_laid::kernel(words, &handed, hypervisor::MACHINE).map_err(|wrong| {
            format!(
                "the kernel of {hart:?}, {program}, is not the kernel as designed with \
                 {hart:?}'s numbers: {wrong}"
            )
        })?;
    }
    Ok(())
}

/// The number of each of the fifteen images the link lays, in the order of `images::LAID`, worked
/// out by the library's `held::number` from the bytes the link lays: the built file, which
/// the builds of images put in `out`, for `build`, and zeros after it to the end of its
/// domain's code pages, as the image's section lays it (`records/briefs/69`, decided 1).
/// Boot works each out again where it lies and stops unless all fifteen agree. A file longer than
/// its pages is refused here, as the link would refuse it. Cargo runs this build again when
/// a file it reads changes.
fn laid_numbers(out: &Path, build: Build) -> Result<[u64; images::IMAGES], Box<dyn Error>> {
    let mut numbers = [0; images::IMAGES];
    for (into, image) in numbers.iter_mut().zip(Image::all()) {
        let image = image.ok_or("an image's place is past the machine's numbers")?;
        let file = out
            .join(images::FLAT)
            .join(image.from.profile(build))
            .join(image.program);
        let mut laid = fs::read(&file)?;
        let pages = image
            .end
            .checked_sub(image.at)
            .ok_or("an image's pages end before they begin")?;
        if laid.len() > pages {
            return Err(format!(
                "the image of {} is {} bytes, longer than its domain's code pages, {pages}",
                image.program,
                laid.len()
            )
            .into());
        }
        laid.resize(pages, 0);
        *into = held::number::of(&laid);
    }
    Ok(numbers)
}

/// Whether the programs' build is handed the variable `name` of this build's environment.
/// Not if it is a setting of Cargo's or the compiler's: every name Cargo or rustup reads,
/// all beginning `CARGO` or `RUST`, among them the flags, the compiler and its wrappers,
/// the profiles, the target's folder and the toolchain this build was started with, and
/// every name Cargo sets for a build script. Cargo and rustup's homes are kept: they say
/// where the tools are, not what is built.
fn kept(name: &OsStr) -> bool {
    let name = name.to_string_lossy().to_ascii_uppercase();
    if name == sos_clock::VARIABLE {
        return false;
    }
    let home = matches!(name.as_str(), "CARGO_HOME" | "RUSTUP_HOME");
    let setting = name.starts_with("CARGO")
        || name.starts_with("RUST")
        || name.starts_with("__CARGO")
        || name.starts_with("DEP_")
        || matches!(
            name.as_str(),
            "OUT_DIR" | "TARGET" | "HOST" | "NUM_JOBS" | "OPT_LEVEL" | "DEBUG" | "PROFILE"
        );
    home || !setting
}

/// Every file the images of `programs` are built from, for `build`: what Cargo's list of
/// each image's sources names, which is every source file of every crate the image is
/// built from, and the manifest of each such crate in the workspace; and the workspace's
/// own manifest, lock file, Cargo settings and toolchain. Files the images' build wrote
/// itself, in `into`, are not among them.
fn built_from(
    top: &Path,
    into: &Path,
    programs: Programs,
    build: Build,
) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut paths: Vec<PathBuf> = [
        "Cargo.toml",
        "Cargo.lock",
        ".cargo/config.toml",
        "rust-toolchain.toml",
    ]
    .iter()
    .map(|file| top.join(file))
    .collect();
    let images = into.join(images::MACHINE).join(programs.profile(build));
    for program in programs.names() {
        let named = images.join(format!("{program}.d"));
        let list = fs::read_to_string(&named).map_err(|error| {
            format!(
                "the build `cargo {}` made no list of the sources of {program}, which \
                 src/images.rs names: {error}",
                programs.alias(build)
            )
        })?;
        for source in sources(&list) {
            if source.starts_with(into) {
                continue;
            }
            if let Some(first) = source
                .strip_prefix(top)
                .ok()
                .and_then(|within| within.components().next())
            {
                let manifest = top.join(first).join("Cargo.toml");
                if manifest.is_file() {
                    paths.push(manifest);
                }
            }
            paths.push(source);
        }
    }
    paths.sort();
    paths.dedup();
    Ok(paths)
}

/// The files a dependency list of Cargo's names after its target, `image: a b c`, where a
/// space inside a name is written `\ `.
fn sources(list: &str) -> Vec<PathBuf> {
    let Some((_, names)) = list.split_once(": ") else {
        return Vec::new();
    };
    let mut files = Vec::new();
    let mut name = String::new();
    let mut escaped = false;
    for c in names.chars() {
        match (escaped, c) {
            (false, '\\') => escaped = true,
            (false, ' ' | '\n' | '\r') => {
                if !name.is_empty() {
                    files.push(PathBuf::from(std::mem::take(&mut name)));
                }
            }
            (true, ' ') => {
                name.push(' ');
                escaped = false;
            }
            (true, other) => {
                name.push('\\');
                name.push(other);
                escaped = false;
            }
            (false, other) => name.push(other),
        }
    }
    if !name.is_empty() {
        files.push(PathBuf::from(name));
    }
    files
}

/// Where the routine of every hart's kernel goes on at, as linked: its third distance from
/// where every kernel is linked, which is where boot's image lies, from the library's
/// `hart_layout`. A trap in a routine before its table's word is written comes there.
fn routine_on() -> Result<usize, std::fmt::Error> {
    HartLayout::of()
        .map(|layout| layout.on)
        .ok_or(std::fmt::Error)
}

/// The file the build writes boot's first code page to, as the library's `boot_page`
/// designs it: its 4,096 bytes and nothing else. Named here alone: the build writes it, and
/// its own parts of the linker's script read it and lay it.
const FIRST_PAGE: &str = "boot_first_page.bin";

/// The part of the linker's script that lays boot's first code page, which `boot.ld`
/// includes first among its sections: the file [`FIRST_PAGE`], read as its bytes, at the
/// start of boot's code, where the firmware enters it, between two symbols the script holds
/// to the page's place and length.
fn first_page_section() -> Result<String, std::fmt::Error> {
    let mut text = String::new();
    writeln!(
        text,
        "/* Boot's first code page, from the library's boot_page: written by build.rs. */"
    )?;
    writeln!(text, ".first_page : {{")?;
    writeln!(text, "    boot_first_page = .;")?;
    writeln!(text, "    KEEP(*{FIRST_PAGE}(.data))")?;
    writeln!(text, "    boot_first_page_end = .;")?;
    writeln!(text, "}} > code")?;
    Ok(text)
}

/// The part of the linker's script the build writes before its sections: the memory boot's
/// image may fill, which is its code's bound, every number of the layout as a symbol, the
/// numbers of boot's first code page, the page's file, the images of `build`, by
/// `images::inputs`, and the number of each image as laid, `numbers`, in the order of
/// `images::LAID`, as the symbol `image_N_held` for the image of number N, which boot's
/// `laid` lays in its read-only data.
fn script(
    layout: &layout::Layout,
    build: Build,
    numbers: &[u64; images::IMAGES],
) -> Result<String, std::fmt::Error> {
    let mut text = String::new();
    writeln!(
        text,
        "/* Written by build.rs from the library's layout and images, and parts. */"
    )?;
    let start = sos_parts::address::KERNEL_AT;
    let length = layout.code_end.checked_sub(start).ok_or(std::fmt::Error)?;
    writeln!(text, "MEMORY {{")?;
    writeln!(
        text,
        "    code (rx) : ORIGIN = {start:#x}, LENGTH = {length:#x}"
    )?;
    images::regions(&mut text)?;
    writeln!(text, "}}")?;
    for (name, value) in layout.symbols() {
        writeln!(text, "{name} = {value:#x};")?;
    }
    writeln!(text, "kernel_on = {:#x};", routine_on()?)?;
    writeln!(text, "boot_page_len = {:#x};", boot_page::LEN)?;
    writeln!(text, "boot_page_jump = {:#x};", boot_page::JUMP)?;
    writeln!(text, "boot_page_stop = {:#x};", boot_page::STOP)?;
    // A file read under `TARGET(binary)` is its bytes as they are, in one section the linker
    // names `.data`; the target is put back for anything read after.
    writeln!(text, "TARGET(binary)")?;
    writeln!(text, "INPUT({FIRST_PAGE})")?;
    writeln!(text, "TARGET(elf64-littleriscv)")?;
    images::inputs(&mut text, build)?;
    for (n, number) in numbers.iter().enumerate() {
        writeln!(text, "image_{n}_held = {number:#x};")?;
    }
    sos_kernel::carried::named(&mut text)?;
    sos_kernel::carried::held_to(&mut text, &build.clock().lengths())?;
    Ok(text)
}
