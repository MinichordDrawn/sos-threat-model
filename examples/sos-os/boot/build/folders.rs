//! No image holds a path of the machine that built it (`records/briefs/106`, item 5).
//! `standards.md`, "Documentation": no machine-specific paths in any file; an image laid in
//! the machine's memory is a file too, and boot's build lays fifteen.
//!
//! The language's own library is built with its file names written as `/rustc/` and the
//! compiler's commit, but where the toolchain holds the library's sources, as this machine's
//! does, the compiler writes the name of each such file it builds code of into the program
//! in that folder's spelling, under the toolchain's own folder: the file a panic in that code
//! reports. So [`Folders::remap`] is the setting every build of images is handed, as Cargo's
//! setting from the command line: the compiler's `--remap-path-prefix`, from the folder of
//! the library's sources to the name the library was built with, worked out when the build
//! runs from the compiler it is handed, so no file holds it.
//!
//! And [`Folders::refuse`] holds every laid image to holding none of this machine's folders
//! as the build knows them when it runs: the user's home, Cargo's and rustup's homes, the
//! toolchain's, the workspace's and the build folder, which holds this build's own folder
//! and those of the builds of images, each as written and with every
//! separator of either kind, letters of either case. A folder that is a drive or the root
//! alone is no folder of this machine's, and is not held.
//!
//! Boot's build asks the machine and the compiler for the folders and hands them to
//! [`Folders::of`]; everything here is worked out from what it is handed, so the package's
//! test `tests/folders.rs` holds it to folders of its own (`records/briefs/111-handback.md`,
//! break 18).

use std::path::{Component, Path};

/// The folders of the machine that builds, as this build knows them, each with what it is.
pub struct Folders {
    /// Each folder's name, and its path as the build was handed it.
    known: Vec<(&'static str, String)>,
    /// The toolchain's folder of the language's library's sources, if it has one.
    library: Option<String>,
    /// The name the language's library was built with in place of that folder:
    /// `/rustc/` and the compiler's commit.
    built_as: String,
}

impl Folders {
    /// The folders `known`, each with what it is, but those that are a drive or the root
    /// alone; the toolchain's folder of the library's sources, `library`, where it has one;
    /// and the compiler's commit, from `said`, what the compiler says when asked `-vV`.
    /// Refused where the compiler does not say its commit, in hexadecimal digits.
    pub fn of(
        mut known: Vec<(&'static str, String)>,
        library: Option<String>,
        said: &str,
    ) -> Result<Folders, String> {
        let commit = said
            .lines()
            .find_map(|line| line.strip_prefix("commit-hash: "))
            .map(str::trim)
            .filter(|hash| !hash.is_empty() && hash.chars().all(|c| c.is_ascii_hexdigit()))
            .ok_or("the compiler does not say its commit")?;
        known.retain(|(_, folder)| below_a_root(Path::new(folder)));
        Ok(Folders {
            known,
            library,
            built_as: format!("/rustc/{commit}/"),
        })
    }

    /// Cargo's setting, for its command line, that hands every compiler the build of images
    /// runs the remapping of the library's sources' folder to the name the library was built
    /// with; or none, where the toolchain holds no such folder. A folder whose name a
    /// setting's literal string cannot hold is refused.
    pub fn remap(&self) -> Result<Option<String>, String> {
        let Some(library) = &self.library else {
            return Ok(None);
        };
        let flag = format!("--remap-path-prefix={library}={}", self.built_as);
        if flag.contains('\'') || flag.contains('\n') {
            return Err(format!(
                "the toolchain's folder of the library's sources, {library}, cannot be written \
                 in a setting's literal string"
            ));
        }
        Ok(Some(format!("build.rustflags=['{flag}']")))
    }

    /// Refuses `bytes`, the image of `program` as laid, where it holds a folder of this
    /// machine's, saying which folder and where.
    pub fn refuse(&self, program: &str, bytes: &[u8]) -> Result<(), String> {
        for (what, folder) in &self.known {
            for spelled in spellings(folder) {
                if let Some(at) = find(bytes, spelled.as_bytes()) {
                    return Err(format!(
                        "the image of {program} holds {what}, {folder}, at byte {at:#x}: no \
                         image holds a path of the machine that built it"
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Whether `folder` is a folder below a drive or the root, and not one of them alone.
fn below_a_root(folder: &Path) -> bool {
    folder
        .components()
        .any(|part| matches!(part, Component::Normal(_)))
}

/// `folder` as written, with every separator `/`, and with every separator `\`.
pub fn spellings(folder: &str) -> [String; 3] {
    [
        folder.to_owned(),
        folder.replace('\\', "/"),
        folder.replace('/', "\\"),
    ]
}

/// Where `needle` first lies in `bytes`, letters of either case taken as one.
fn find(bytes: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return None;
    }
    bytes
        .windows(needle.len())
        .position(|window| window.eq_ignore_ascii_case(needle))
}
