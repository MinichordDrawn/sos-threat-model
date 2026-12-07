//! What the compiler says it read for each program, held to the program's own folders, in
//! boot's build: `records/briefs/69`, decided 6, "what a program is built from is what the
//! compiler says it read". The library's `own_files::listed` holds one list; this finds the
//! lists and the folders.
//!
//! - For the eleven user programs and the four kernels, which this build builds, [`programs`]
//!   reads the list the compiler wrote beside each crate of the package, `deps/NAME-HASH.d`,
//!   for its library, if it has one, and each of its programs, and holds every file named to
//!   the package's `src/` and the folders its own build wrote into, `build/PACKAGE-HASH/out`.
//!   Every list there is held, an older build's too, so a list cannot be missed by its name.
//! - Boot itself is compiled after this build, so its compiler's list is not written yet.
//!   [`boot`] asks the compiler for it: the compiler's front end alone, run on boot's sources
//!   with the libraries the kernels' build just made for the same machine and build, writes
//!   the list of every file it read for boot, macros of the libraries expanded, and nothing
//!   else; that list is held to boot's `src/` and this build's own folder. It builds nothing,
//!   so no build builds itself.
//!
//! A file the assembler reads is on no list: the library's `own_files::check` holds every
//! program's assembly text to naming none.

use sos_kernel::images::{self, Build, Programs};
use sos_kernel::own_files::listed;
use std::error::Error;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The libraries a build of images made for the machine: each crate's name and its file.
pub type Libraries = Vec<(String, PathBuf)>;

/// Holds every list the compiler wrote for the crates of `programs`, built for `build` into
/// `into` from the workspace at `top`, to the package's own `src/` and what its build wrote.
pub fn programs(
    top: &Path,
    into: &Path,
    programs: Programs,
    build: Build,
) -> Result<(), Box<dyn Error>> {
    let profile = into.join(images::MACHINE).join(programs.profile(build));
    let package = programs.package();
    let source = programs.source();
    let mut roots = vec![
        format!("{source}/src"),
        top.join(source).join("src").display().to_string(),
    ];
    for found in fs::read_dir(profile.join("build"))? {
        let folder = found?.path();
        let named = folder
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if hashed(&named, package).is_some() && folder.join("out").is_dir() {
            roots.push(folder.join("out").display().to_string());
        }
    }
    let roots: Vec<&str> = roots.iter().map(String::as_str).collect();
    let crates: Vec<String> = std::iter::once(package)
        .chain(programs.names().iter().copied())
        .map(|name| name.replace('-', "_"))
        .collect();
    let mut held = vec![0_usize; crates.len()];
    for found in fs::read_dir(profile.join("deps"))? {
        let path = found?.path();
        let named = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let Some(stem) = named.strip_suffix(".d") else {
            continue;
        };
        let Some(which) = crates.iter().position(|name| hashed(stem, name).is_some()) else {
            continue;
        };
        let list = fs::read_to_string(&path)?;
        listed::check(&list, &roots).map_err(|unowned| {
            format!(
                "the compiler read {} for {}, built by `cargo {}`, which lies outside its own \
                 src and what its build wrote for it",
                unowned.file,
                crates.get(which).map_or("", String::as_str),
                programs.alias(build)
            )
        })?;
        if let Some(count) = held.get_mut(which) {
            *count = count.saturating_add(1);
        }
    }
    // Every program has a list: the first is the package's library, which a package may not
    // have.
    for (name, count) in crates.iter().zip(&held).skip(1) {
        if *count == 0 {
            return Err(format!(
                "the build `cargo {}` wrote no list of what the compiler read for {name}",
                programs.alias(build)
            )
            .into());
        }
    }
    Ok(())
}

/// Holds what the compiler reads for boot itself, whose sources lie in `src`, to `src` and
/// this build's own folder, `out`: the compiler's front end alone, run from the workspace's
/// top, `top`, on boot's first file, for the machine, with the `machine` cfg and the
/// assertions of `build`, against `libraries`, which the kernels' build made in `deps`;
/// writing the list into `out`, and nothing else.
pub fn boot(
    top: &Path,
    out: &Path,
    libraries: &Libraries,
    deps: &Path,
    build: Build,
) -> Result<(), Box<dyn Error>> {
    let compiler = std::env::var_os("RUSTC").ok_or("Cargo did not say where the compiler is")?;
    let target = std::env::var("TARGET")?;
    let list = out.join("boot-read.d");
    let mut emit = OsString::from("dep-info=");
    emit.push(&list);
    let mut found = OsString::from("dependency=");
    found.push(deps);
    let assertions = match build {
        Build::Optimised => "debug-assertions=off",
        Build::Unoptimised => "debug-assertions=on",
    };
    let mut command = Command::new(compiler);
    command
        .current_dir(top)
        .args([
            "--edition",
            "2021",
            "--crate-name",
            "sos_boot",
            "--crate-type",
            "bin",
        ])
        .args(["--target", &target, "--cfg", "machine", "-C", assertions])
        .arg("--emit")
        .arg(emit)
        .arg("-L")
        .arg(found);
    for (name, file) in libraries {
        let mut extern_ = OsString::from(format!("{name}="));
        extern_.push(file);
        command.arg("--extern").arg(extern_);
    }
    let done = command.arg("boot/src/main.rs").output()?;
    if !done.status.success() {
        eprint!("{}", String::from_utf8_lossy(&done.stderr));
        return Err(format!(
            "the compiler could not say what it reads for boot, {}",
            done.status
        )
        .into());
    }
    let read = fs::read_to_string(&list)?;
    let roots = [
        "boot/src".to_owned(),
        top.join("boot").join("src").display().to_string(),
        out.display().to_string(),
    ];
    let roots: Vec<&str> = roots.iter().map(String::as_str).collect();
    listed::check(&read, &roots).map_err(|unowned| {
        format!(
            "the compiler reads {} for boot, which lies outside its own src and what its \
             build wrote for it",
            unowned.file
        )
    })?;
    Ok(())
}

/// The libraries a build made for the machine, from what Cargo said of it, `said`, one
/// message of JSON to a line: for every crate it made, its name, and the file of its library,
/// the one ending in `.rlib`, which Cargo names in the message's `filenames`, where it lies in
/// `deps`, the folder of what it made for the machine, and not among what it made for the
/// host to build with.
pub fn libraries(said: &str, deps: &Path) -> Libraries {
    let mut libraries = Vec::new();
    for line in said.lines() {
        if !line.contains("\"reason\":\"compiler-artifact\"") {
            continue;
        }
        let Some((_, rest)) = line.split_once("\"filenames\":[") else {
            continue;
        };
        let Some((names, _)) = rest.split_once(']') else {
            continue;
        };
        for quoted in names.split("\",\"") {
            let file = unescaped(quoted.trim_matches('"'));
            let path = PathBuf::from(&file);
            if !path.starts_with(deps) {
                continue;
            }
            let Some(named) = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
            else {
                continue;
            };
            let Some(stem) = named
                .strip_prefix("lib")
                .and_then(|named| named.strip_suffix(".rlib"))
            else {
                continue;
            };
            if let Some((name, _)) = stem.rsplit_once('-') {
                libraries.push((name.to_owned(), path));
            }
        }
    }
    libraries
}

/// A string of JSON's text, its escapes undone: `\\` and `\"`, and `\/`; a path holds no other.
fn unescaped(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(next) = chars.next() {
                out.push(next);
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// The hash of `named` if it is `name`, a `-`, and the sixteen hexadecimal digits Cargo
/// names each crate's files with; `None` for any other name.
fn hashed<'a>(named: &'a str, name: &str) -> Option<&'a str> {
    let hash = named.strip_prefix(name)?.strip_prefix('-')?;
    (hash.len() == 16 && hash.chars().all(|c| c.is_ascii_hexdigit())).then_some(hash)
}
