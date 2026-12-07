//! How the kernel is built and run, taken from the one place it is written: the workspace's
//! `.cargo/config.toml`, its aliases `kernel` and `kernel-dev` and its runner for the
//! machine. So the kernel held is the file `cargo kernel` runs, built by the same words,
//! and the emulator is started as the runner starts it; nothing of either is written here.
//!
//! The file is read when the program is compiled, so no path of the host is in the program.
//! The words are read plainly: an alias's line and the runner's line, each a quoted run of
//! words parted by spaces, as the file writes them.

use crate::failure::Failure;
use sos_clock::{Clock, Lengths};
use std::path::{Path, PathBuf};

/// The workspace's cargo configuration, as it was when the program was compiled.
pub const CONFIG: &str = include_str!("../../.cargo/config.toml");

/// Which of the two builds of the kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    /// The optimised build, which `cargo kernel` runs.
    Kernel,
    /// The unoptimised build, which `cargo kernel-dev` runs.
    KernelDev,
}

impl Build {
    /// Both, in order.
    pub const ALL: [Build; 2] = [Build::Kernel, Build::KernelDev];

    /// Its alias's name, which is also how the program is told which build.
    pub const fn alias(self) -> &'static str {
        match self {
            Build::Kernel => "kernel",
            Build::KernelDev => "kernel-dev",
        }
    }

    /// The build of this alias's name, if any.
    pub fn named(name: &str) -> Option<Build> {
        Build::ALL.into_iter().find(|build| build.alias() == name)
    }

    /// The clock this build's kernel and programs run by: the one its build chooses.
    /// This program is built by a profile of its own, so it holds the kernel to the
    /// clock of the build it runs, said here, and not to the one it was built with.
    pub const fn clock(self) -> Clock {
        match self {
            Build::Kernel => sos_clock::OPTIMISED,
            Build::KernelDev => sos_clock::UNOPTIMISED,
        }
    }
}

/// The lengths of the clock the kernel of `build` was built with, which its file carries,
/// `carried`, held to the clock this program holds that build by, [`Build::clock`]: the
/// lengths, where they are the same, or the failure that says both. The program reads the
/// kernel's file before it starts any emulator, so no run is held by a clock not the
/// kernel's (`records/briefs/103`, decided 5).
pub fn held(build: Build, carried: Option<Lengths>) -> Result<Lengths, Failure> {
    let held = build.clock().lengths();
    match carried {
        Some(carried) if carried == held => Ok(held),
        _ => Err(Failure::Clock {
            carried: carried.map(Box::new),
            held: Box::new(held),
        }),
    }
}

/// What the program takes from the configuration for one build: the words that build the
/// kernel, and where the built file is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kernel {
    /// The arguments to `cargo` that build it: the alias's, with `build` for `run`.
    pub build: Vec<String>,
    /// The package, the target and the profile's folder: the file is
    /// `<target folder>/<target>/<profile>/<package>`.
    pub package: String,
    /// The machine's target.
    pub target: String,
    /// The profile's folder: `release` with `--release`, `debug` without.
    pub profile: String,
}

impl Kernel {
    /// The built file, under the workspace's target folder `target`.
    pub fn file(&self, target: &Path) -> PathBuf {
        target
            .join(&self.target)
            .join(&self.profile)
            .join(&self.package)
    }
}

/// The emulator and its arguments, as the runner has them: the kernel's file goes last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Runner {
    /// The emulator, found on the path.
    pub program: String,
    /// Its arguments, the last of which is followed by the kernel's file.
    pub arguments: Vec<String>,
}

/// The kernel of `build`, from `config`; `None` if the alias is not written as expected.
pub fn kernel(config: &str, build: Build) -> Option<Kernel> {
    let words = quoted(config, build.alias())?;
    let (first, rest) = words.split_first()?;
    if first != "run" {
        return None;
    }
    let after = |flag: &str| {
        rest.iter()
            .position(|word| word == flag)
            .and_then(|at| rest.get(at.checked_add(1)?))
            .cloned()
    };
    let release = rest.iter().any(|word| word == "--release");
    Some(Kernel {
        build: core::iter::once("build".to_string())
            .chain(rest.iter().cloned())
            .collect(),
        package: after("--package")?,
        target: after("--target")?,
        profile: if release { "release" } else { "debug" }.to_string(),
    })
}

/// The runner for the machine, from `config`; `None` if it is not written as expected.
pub fn runner(config: &str) -> Option<Runner> {
    let words = quoted(config, "runner")?;
    let (program, arguments) = words.split_first()?;
    Some(Runner {
        program: program.clone(),
        arguments: arguments.to_vec(),
    })
}

/// The words of the first line of `config` that sets `key` to a quoted string.
fn quoted(config: &str, key: &str) -> Option<Vec<String>> {
    config.lines().find_map(|line| {
        let value = line.trim().strip_prefix(key)?.trim_start();
        let value = value.strip_prefix('=')?.trim();
        let value = value.strip_prefix('"')?.strip_suffix('"')?;
        Some(value.split_whitespace().map(str::to_string).collect())
    })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    /// Each build's kernel is held by its own build's clock, whatever this program was
    /// built with: the two clocks differ, so a kernel held by the other's would be read in
    /// the wrong slices.
    #[test]
    fn each_build_s_kernel_is_held_by_its_own_build_s_clock() {
        assert_eq!(Build::Kernel.clock(), sos_clock::OPTIMISED);
        assert_eq!(Build::KernelDev.clock(), sos_clock::UNOPTIMISED);
        assert_ne!(sos_clock::OPTIMISED, sos_clock::UNOPTIMISED);
    }

    #[test]
    fn the_optimised_build_is_cargo_kernel_s_words_with_build_for_run() {
        let kernel = kernel(CONFIG, Build::Kernel).unwrap();
        assert_eq!(
            kernel.build,
            [
                "build",
                "--quiet",
                "--release",
                "--package",
                "sos-boot",
                "--target",
                "riscv64imac-unknown-none-elf"
            ]
        );
        assert_eq!(
            (
                kernel.package.as_str(),
                kernel.target.as_str(),
                kernel.profile.as_str()
            ),
            ("sos-boot", "riscv64imac-unknown-none-elf", "release")
        );
        assert_eq!(
            kernel.file(Path::new("target")),
            Path::new("target")
                .join("riscv64imac-unknown-none-elf")
                .join("release")
                .join("sos-boot")
        );
    }

    #[test]
    fn the_unoptimised_build_is_cargo_kernel_dev_s_words_in_the_debug_folder() {
        let kernel = kernel(CONFIG, Build::KernelDev).unwrap();
        assert_eq!(
            kernel.build,
            [
                "build",
                "--quiet",
                "--package",
                "sos-boot",
                "--target",
                "riscv64imac-unknown-none-elf"
            ]
        );
        assert_eq!(kernel.profile, "debug");
    }

    #[test]
    fn the_runner_is_the_emulator_with_four_harts_and_its_last_word_is_kernel() {
        let runner = runner(CONFIG).unwrap();
        assert_eq!(runner.program, "qemu-system-riscv64");
        assert_eq!(
            runner.arguments,
            [
                "-machine",
                "virt",
                "-smp",
                "4",
                "-m",
                "1280M",
                "-nographic",
                "-bios",
                "default",
                "-kernel"
            ]
        );
    }

    #[test]
    fn a_configuration_without_the_lines_gives_nothing() {
        assert_eq!(kernel("[alias]\n", Build::Kernel), None);
        assert_eq!(runner("[alias]\n"), None);
        let other = "[alias]\nkernel = \"test --package sos-boot\"\n";
        assert_eq!(kernel(other, Build::Kernel), None);
    }

    /// A kernel whose file carries the clock this program holds its build by is held by
    /// it; one that carries another, or none, is refused before any run, the failure saying
    /// both clocks and their periods.
    #[test]
    fn a_kernel_is_run_only_where_its_file_carries_the_clock_the_program_holds_its_build_by() {
        for build in Build::ALL {
            let own = build.clock().lengths();
            assert_eq!(held(build, Some(own)), Ok(own));
            let other = Lengths {
                work: own.work + 1_000,
                ..own
            };
            assert_eq!(
                held(build, Some(other)),
                Err(Failure::Clock {
                    carried: Some(Box::new(other)),
                    held: Box::new(own)
                })
            );
            assert_eq!(
                held(build, None),
                Err(Failure::Clock {
                    carried: None,
                    held: Box::new(own)
                })
            );
        }
        let other = sos_clock::scaled(sos_clock::OPTIMISED.lengths(), 2_000_000).unwrap();
        let refused = held(Build::Kernel, Some(other)).unwrap_err().to_string();
        let own = sos_clock::OPTIMISED.period_len();
        let theirs = other.period().unwrap();
        assert!(refused.contains(&format!("{other:?}, a period of {theirs} counts")));
        assert!(
            refused.contains(&format!(
                "a period of {own} counts: build both with one SOS_PERIOD"
            )),
            "{refused}"
        );
        assert!(held(Build::Kernel, None)
            .unwrap_err()
            .to_string()
            .starts_with("the kernel's file carries no clock, and this program holds it"));
    }

    #[test]
    fn each_build_is_named_by_its_alias() {
        for build in Build::ALL {
            assert_eq!(Build::named(build.alias()), Some(build));
        }
        assert_eq!(Build::named("kernel-release"), None);
    }
}
