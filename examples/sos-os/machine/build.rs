//! The build of the library for the machine. It says, once, whether the library is being
//! built for the machine: a RISC-V target with no operating system under it. If it is, the
//! build sets the `machine` cfg, which is all the code asks; on the host the library is
//! empty. It builds nothing and links nothing: the programs that use the library, boot and
//! the four kernels, link it into themselves (`harts.md`, "The harts": what boot and the
//! kernels share is a library whose build builds nothing).
//!
//! For the host and the machine alike it reads every file under `src/`, whatever its name,
//! and holds it to the two checks each program's build makes, the library's
//! `program_runner` and `own_files`: the library names none of `period`'s ways to run a
//! piece, takes no file by its path from outside its own `src/` as that reading reads it, and
//! its assembly text names no file. It is run again when any file under `src/` changes.

use sos_kernel::{own_files, program_runner};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rustc-check-cfg=cfg(machine)");
    println!("cargo::rerun-if-changed=src");
    let folder = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    sources_hold(&folder.join("src"))?;
    let arch = env::var("CARGO_CFG_TARGET_ARCH")?;
    let os = env::var("CARGO_CFG_TARGET_OS")?;
    if arch == "riscv64" && os == "none" {
        println!("cargo::rustc-cfg=machine");
    }
    Ok(())
}

/// Refuses the library's sources, every file under `src`, if any names one of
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
            "the library for the machine names a way of period's to run a piece, which only \
             the library's run::Run::run may: {misnamed:?}"
        )
    })?;
    own_files::check(each()).map_err(|outside| {
        format!(
            "the library for the machine takes a file by its path from outside its own src: \
             {outside:?}"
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
