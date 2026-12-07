//! The library's build: it writes one file from `parts` and checks the library's sources,
//! and starts no other build. `harts.md`, "The harts": what the kernels share is a library
//! whose build builds nothing, so no build that uses it builds itself. The builds of the
//! user programs and of the four harts' kernels, and the link of boot, are boot's
//! package's, `sos-boot`.
//!
//! For the host and the machine alike it writes `first_tables.rs` into the build's own
//! folder: for every user domain, the entries `parts` gives its first table for the table's
//! region and for its own, which `src/first_table.rs` includes. So the kernel compares a
//! domain's first table before it enters a piece with words worked out from `parts` once,
//! when it is built, and not again at every entry.
//!
//! And for both it reads every source file under `src/` and hands them to
//! `src/runner.rs`'s check: a library whose code names any of `period`'s ways to run a
//! piece anywhere but in `run.rs`, and there anything but `run_piece`, `run_send_with`,
//! `run_drain` and `run_program_kernel` once each, does not build.
//! It is run again when any file under `src/` changes.

#[path = "src/runner.rs"]
mod runner;

use sos_parts::address::Region;
use sos_parts::domain::Domain;
use sos_parts::page_table::{PageTable, ROOT};
use std::error::Error;
use std::ffi::OsStr;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=src");
    let folder = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    one_runner(&folder.join("src"))?;
    let out = PathBuf::from(env::var("OUT_DIR")?);
    fs::write(out.join(FIRST_TABLES), first_tables()?)?;
    Ok(())
}

/// Refuses the library's sources, every `.rs` file under `src`, unless they name `period`'s
/// ways to run a piece in the one place alone, by `runner::check`. A file that cannot be
/// read refuses them too.
fn one_runner(src: &Path) -> Result<(), Box<dyn Error>> {
    let mut files = Vec::new();
    sources_under(src, src, &mut files)?;
    runner::check(
        files
            .iter()
            .map(|(file, text)| (file.as_str(), text.as_str())),
    )
    .map_err(|misnamed| {
        format!(
            "the kernel names a way of period's to run a piece outside run::Run::run: \
                 {misnamed:?}"
        )
    })?;
    Ok(())
}

/// Every `.rs` file under `folder`, at any depth, put in `files` with its path from `src`,
/// folders joined by `/`, and its text.
fn sources_under(
    src: &Path,
    folder: &Path,
    files: &mut Vec<(String, String)>,
) -> Result<(), Box<dyn Error>> {
    for found in fs::read_dir(folder)? {
        let path = found?.path();
        if path.is_dir() {
            sources_under(src, &path, files)?;
        } else if path.extension() == Some(OsStr::new("rs")) {
            let from_src = path.strip_prefix(src)?;
            let names: Vec<String> = from_src
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect();
            files.push((names.join("/"), fs::read_to_string(&path)?));
        }
    }
    Ok(())
}

/// The file in the build's own folder that [`first_tables`] is written to, and
/// `src/first_table.rs` includes.
const FIRST_TABLES: &str = "first_tables.rs";

/// For every user domain, in the order of `Domain::entered`, the entries of its first table
/// for the table's region and for its own, as `parts` gives them, each with its own row
/// alone, as boot builds them: a Rust array of `first_table::FromParts`, which
/// `src/first_table.rs` includes. An error if `parts` refuses a table.
fn first_tables() -> Result<String, Box<dyn Error>> {
    let mut text = String::new();
    writeln!(text, "// Written by build.rs from parts.")?;
    writeln!(text, "[")?;
    for domain in Domain::entered() {
        let words = PageTable::of(domain)
            .and_then(|table| table.page(ROOT))
            .map_err(|unfit| format!("parts refuses the first table of {domain:?}: {unfit:?}"))?;
        let at = |region: Region| {
            words
                .get(region.entry())
                .copied()
                .ok_or_else(|| format!("{domain:?}'s first table has no entry for {region:?}"))
        };
        let (table, own) = (at(Region::Table)?, at(Region::Own)?);
        writeln!(
            text,
            "    FromParts {{ table: {table:#x}, own: {own:#x} }},"
        )?;
    }
    writeln!(text, "]")?;
    Ok(text)
}
