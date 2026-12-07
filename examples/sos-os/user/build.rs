//! Says, once, whether the programs are being built for the machine: a RISC-V target with
//! no operating system under it. If they are, the build sets the `machine` cfg, which is all
//! the code asks, and links each program by itself, by the crate's own script, `user.ld`,
//! into one ELF file whose loaded bytes, from the first, begin with the image's first byte.
//!
//! The script's numbers are not written in it. The build reads them from the crate's
//! layout, `src/layout.rs`, which works each out from `parts`, and writes them into
//! `layout.ld` in the build's own folder, which the script includes: the memory the image
//! may fill, a user domain's code pages from the one address every user domain's code runs
//! from, and a symbol for each number the script checks or the code uses. So the script and
//! the code take every number from one place.
//!
//! It also tells the linker to fail on any section the script does not place, so that the
//! script's checks count every section of the image. The linker writes an ELF file, not a
//! flat one, so the file carries the lengths of the program's clock as symbols, which the
//! script asks for by name, from the library's `carried`, and refuses a program without
//! (`records/briefs/103`, decided 4); boot's build holds them to its own clock and lays the
//! file's loaded sections from the first as the flat file of the program's pages.
//!
//! And for the host and the machine alike it reads every file under `src/` and hands them to
//! the library's `own_files::check`, the check boot's and the kernels' builds make of their
//! own: a program whose sources take a file from outside its own `src/`, by a module's path
//! or an include macro, or whose assembly text names a file, does not build
//! (`records/briefs/69`, decided 6). It is run again when any file under `src/` changes. What
//! the compiler then says it read for each program is held to `src/` by boot's build, which
//! runs this one.

#[path = "src/layout.rs"]
mod layout;

use sos_kernel::own_files;
use std::error::Error;
use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rustc-check-cfg=cfg(machine)");
    println!("cargo::rerun-if-changed=user.ld");
    println!("cargo::rerun-if-changed=src");
    let folder = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    sources_hold(&folder.join("src"))?;
    let arch = env::var("CARGO_CFG_TARGET_ARCH")?;
    let os = env::var("CARGO_CFG_TARGET_OS")?;
    if arch == "riscv64" && os == "none" {
        let layout =
            layout::Layout::of().ok_or("a user domain's layout is past the machine's numbers")?;
        let out = PathBuf::from(env::var("OUT_DIR")?);
        fs::write(out.join("layout.ld"), script(&layout)?)?;
        // The linker finds the script in the crate's folder, which Cargo names, and the
        // numbers in the build's own folder.
        println!("cargo::rustc-cfg=machine");
        println!("cargo::rustc-link-search=native={}", folder.display());
        println!("cargo::rustc-link-search=native={}", out.display());
        println!("cargo::rustc-link-arg-bins=-Tuser.ld");
        println!("cargo::rustc-link-arg-bins=--orphan-handling=error");
    }
    Ok(())
}

/// Refuses the programs' sources, every file under `src`, if any takes a file by its path
/// from outside `src`, or names one in assembly text, by `own_files::check`. A file that
/// cannot be read refuses them too.
fn sources_hold(src: &Path) -> Result<(), Box<dyn Error>> {
    let mut files = Vec::new();
    sources_under(src, src, &mut files)?;
    own_files::check(
        files
            .iter()
            .map(|(file, text)| (file.as_str(), text.as_str())),
    )
    .map_err(|outside| {
        format!(
            "a user program takes a file by its path from outside its own src, where only a \
             library may share it: {outside:?}"
        )
    })?;
    Ok(())
}

/// Every file under `folder`, at any depth, whatever its name, put in `files` with its path
/// from `src`, folders joined by `/`, and its text: a file that is no `.rs` file can be
/// taken in by a module's path or an include macro, so it is held as any other.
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
            // Read as text whatever it holds: bytes that are no text are read as a mark that
            // stands for them, which no path or name holds.
            let text = String::from_utf8_lossy(&fs::read(&path)?).into_owned();
            files.push((names.join("/"), text));
        }
    }
    Ok(())
}

/// The part of the linker's script the build writes: the memory the image may fill, which
/// is a user domain's code pages, and every number of the layout as a symbol.
fn script(layout: &layout::Layout) -> Result<String, std::fmt::Error> {
    let mut text = String::new();
    writeln!(
        text,
        "/* Written by build.rs from src/layout.rs and parts. */"
    )?;
    let start = layout.code_at;
    let length = layout.code_end.checked_sub(start).ok_or(std::fmt::Error)?;
    writeln!(
        text,
        "MEMORY {{ code (rx) : ORIGIN = {start:#x}, LENGTH = {length:#x} }}"
    )?;
    for (name, value) in layout.symbols() {
        writeln!(text, "{name} = {value:#x};")?;
    }
    sos_kernel::carried::named(&mut text)?;
    Ok(text)
}
