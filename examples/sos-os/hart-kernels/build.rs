//! The four harts' kernels' build. It says, once, whether the kernels are being built for
//! the machine: a RISC-V target with no operating system under it. If they are, the build
//! sets the `machine` cfg, which is all the code asks, and links each kernel by itself, by
//! the package's own script, `hart.ld`, into one ELF file whose loaded bytes, from the
//! first, begin with the byte linked where every kernel is linked to run from (`harts.md`,
//! "The harts"). A build for the host links nothing.
//!
//! It starts no other build. It takes from the library, `sos-kernel`, as a dependency of its
//! own: the numbers its link is given, `hart_layout`, worked out from `parts`; and the check
//! of its sources, `program_runner`. The library's build starts none either, so this build
//! builds nothing of boot's, whose build builds this one.
//!
//! The script's numbers are not written in it. The build writes them into `layout.ld` in the
//! build's own folder, which the script includes: the memory the image may fill, a kernel's
//! code pages from where every kernel is linked, and a symbol for each number the script
//! checks. So the script and `parts` take every number from one place.
//!
//! The routine's numbers it does not write. Each kernel works its own out as it is
//! compiled, by the library's `const fn`s, from the one thing its source says, which hart it
//! is (`src/machine/handed.rs`), so no build can hand a kernel another hart's. The link's
//! checks of the routine's places meet the places the code lays, and the numbers the code
//! carries, against the numbers this build writes: two made apart.
//!
//! It also tells the linker to fail on any section the script does not place, and the
//! script itself gathers any such section and refuses it, so that the script's checks count
//! every section of the image. The linker writes an ELF file, not a flat one, so the file
//! carries the lengths of the kernel's clock as symbols, which the script asks for by name,
//! from the library's `carried`, and refuses a kernel without (`records/briefs/103`,
//! decided 4). Boot's build holds them to its own clock, lays the file's loaded sections
//! from the first as the flat file of the kernel's pages, reads that file's first run of
//! code pages, and refuses one that is not the kernel as designed.
//!
//! And for the host and the machine alike it reads every file under `src/`, whatever its
//! name, and hands them to `program_runner::check` and `own_files::check`: a kernel whose
//! code names any of `period`'s ways to run a piece, or takes a file from outside its own
//! `src/` as that reading reads it, or whose assembly text names a file, does not build.
//! Then it reads each as tokens, `build/tokens.rs`, and holds it to five rules of
//! spellings of its own (`records/briefs/71`, decided 2, 3 and 4, `records/briefs/101`,
//! decided 3, and `records/briefs/106`, item 3), each a module of `build/` tested by the
//! package's test `tests/spelled.rs`: `hart`, that no file but `machine/handed.rs` and the
//! programs names a hart, a hart's number, an `Own` or a `Handed`, by naming of the other
//! packages only what it lists; `console`, that no file but the send's and the console's own
//! names a way to the console, so no stop reaches it; `time`, that no file makes a time of
//! its own, nor a reading but the one read of the counter; `nothing`, that no file makes a
//! value without its maker; and `assembly`, that only the files it lists hold assembly, each
//! only the instructions it lists, and that no string names a place of the first code page
//! but the page's own routines' labels. Each reads text, so a name a macro makes is not
//! seen. It is run again when any file under `src/` or `build/` changes. What the
//! compiler then says it read for each kernel is held to `src/` by boot's build, which runs
//! this one (`records/briefs/69`, decided 6).

#[path = "build/assembly.rs"]
mod assembly;
#[path = "build/console.rs"]
mod console;
#[path = "build/hart.rs"]
mod hart;
#[path = "build/nothing.rs"]
mod nothing;
#[path = "build/paths.rs"]
mod paths;
#[path = "build/time.rs"]
mod time;
#[path = "build/tokens.rs"]
mod tokens;

use sos_kernel::hart_layout::HartLayout;
use sos_kernel::{own_files, program_runner};
use std::error::Error;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rustc-check-cfg=cfg(machine)");
    println!("cargo::rerun-if-changed=hart.ld");
    println!("cargo::rerun-if-changed=src");
    println!("cargo::rerun-if-changed=build");
    let folder = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    names_no_runner(&folder.join("src"))?;
    let arch = env::var("CARGO_CFG_TARGET_ARCH")?;
    let os = env::var("CARGO_CFG_TARGET_OS")?;
    if arch == "riscv64" && os == "none" {
        let layout = HartLayout::of().ok_or(
            "the harts' kernels' layout is past the machine's numbers, or the four disagree",
        )?;
        let out = PathBuf::from(env::var("OUT_DIR")?);
        fs::write(out.join("layout.ld"), script(&layout)?)?;
        // The linker finds the script in the package's folder, which Cargo names, and the
        // numbers in the build's own folder.
        println!("cargo::rustc-cfg=machine");
        println!("cargo::rustc-link-search=native={}", folder.display());
        println!("cargo::rustc-link-search=native={}", out.display());
        println!("cargo::rustc-link-arg-bins=-Thart.ld");
        println!("cargo::rustc-link-arg-bins=--orphan-handling=error");
    }
    Ok(())
}

/// Refuses the kernels' sources, every file under `src`, if any names one of
/// `period`'s ways to run a piece, by `program_runner::check`, or takes a file from outside
/// `src`, by `own_files::check`; and if any file breaks one of the five rules of
/// spellings of `build/`, each over the file's tokens: [`hart::check`], [`console::check`],
/// [`time::check`], [`nothing::check`] and [`assembly::check`], the last handed the names of
/// the link's numbers of the first code page, from the library's `hart_layout`. A file that
/// cannot be read refuses them too.
fn names_no_runner(src: &Path) -> Result<(), Box<dyn Error>> {
    let mut files = Vec::new();
    sources_under(src, src, &mut files)?;
    program_runner::check(
        files
            .iter()
            .map(|(file, text)| (file.as_str(), text.as_str())),
    )
    .map_err(|misnamed| {
        format!(
            "a hart's kernel names a way of period's to run a piece, which only the \
             library's run::Run::run may: {misnamed:?}"
        )
    })?;
    own_files::check(
        files
            .iter()
            .map(|(file, text)| (file.as_str(), text.as_str())),
    )
    .map_err(|outside| {
        format!(
            "a hart's kernel takes a file by its path from outside its own src, where only \
             a library may share it: {outside:?}"
        )
    })?;
    let layout = HartLayout::of()
        .ok_or("the harts' kernels' layout is past the machine's numbers, or the four disagree")?;
    let page = layout.symbols().map(|(name, _)| name);
    for (file, text) in &files {
        let read = tokens::tokens(text);
        hart::check(file, &read)?;
        console::check(file, &read)?;
        time::check(file, &read)?;
        nothing::check(file, &read)?;
        assembly::check(file, &read, &page)?;
    }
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

/// The part of the linker's script the build writes: the memory the image may fill, which
/// is a kernel's code pages from where every kernel is linked, as their two runs, its
/// instructions and its read-only data, divided where `parts` divides them; and every number
/// of the layout as a symbol.
fn script(layout: &HartLayout) -> Result<String, std::fmt::Error> {
    let mut text = String::new();
    writeln!(
        text,
        "/* Written by build.rs from the library's hart_layout and parts. */"
    )?;
    let instructions = layout
        .read_only
        .checked_sub(layout.at)
        .ok_or(std::fmt::Error)?;
    let read_only = layout
        .code_end
        .checked_sub(layout.read_only)
        .ok_or(std::fmt::Error)?;
    writeln!(text, "MEMORY {{")?;
    writeln!(
        text,
        "    instructions (rx) : ORIGIN = {:#x}, LENGTH = {instructions:#x}",
        layout.at
    )?;
    writeln!(
        text,
        "    read_only (r) : ORIGIN = {:#x}, LENGTH = {read_only:#x}",
        layout.read_only
    )?;
    writeln!(text, "}}")?;
    for (name, value) in layout.symbols() {
        writeln!(text, "{name} = {value:#x};")?;
    }
    sos_kernel::carried::named(&mut text)?;
    Ok(text)
}
