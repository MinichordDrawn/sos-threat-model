//! Where boot's build runs the builds of images: in a folder of the build folder's own,
//! `images/<profile>`, beside the folders Cargo lays, and not inside boot's build's own
//! folder. `records/briefs/111-handback.md`: run inside boot's build's own folder, which
//! Cargo lays as `<build folder>/<target>/<profile>/build/sos-boot-<hash>/out`, each build of
//! images made its own build scripts some sixty characters deeper than here, and from a
//! workspace about a hundred characters deep the host's linker could not open one, a path
//! of 279 characters (`records/briefs/112`, item 9).
//!
//! [`Nested::of`] names the folder from boot's build's own, `OUT_DIR`, as Cargo lays it, and
//! refuses one laid any other way rather than guess where the build folder is. It reads no
//! file, so the package's test `tests/nested.rs` holds it to folders of its own.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// The folder of the build folder's own that holds the builds of images, a folder for each
/// profile of boot's under it.
pub const IMAGES: &str = "images";

/// The folders boot's build names from its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nested {
    /// The build folder, which holds boot's build's own folder and the builds of images.
    pub build_folder: PathBuf,
    /// The folder the builds of images of this profile of boot's run in, each in a folder of
    /// its own under it: `<build folder>/images/<profile>`.
    pub images: PathBuf,
}

impl Nested {
    /// The folders for boot's build's own folder `out`, built for `target`, which Cargo lays
    /// as `<build folder>/<target>/<profile>/build/sos-boot-<hash>/out`. Refused where `out`
    /// is not laid so, saying what it is.
    pub fn of(out: &Path, target: &str) -> Result<Nested, String> {
        let wrong = || {
            format!(
                "boot's build's own folder, {}, is not laid as Cargo lays it, <build folder>/\
                 {target}/<profile>/build/sos-boot-<hash>/out: the folder its builds of images \
                 run in is not named",
                out.display()
            )
        };
        let package = out
            .parent()
            .filter(|_| name(out) == Some("out"))
            .ok_or_else(wrong)?;
        let build = package
            .parent()
            .filter(|_| name(package).is_some_and(|named| named.starts_with("sos-boot-")))
            .ok_or_else(wrong)?;
        let profile = build
            .parent()
            .filter(|_| name(build) == Some("build"))
            .ok_or_else(wrong)?;
        let named = name(profile).ok_or_else(wrong)?;
        let machine = profile.parent().ok_or_else(wrong)?;
        let build_folder = machine
            .parent()
            .filter(|top| name(machine) == Some(target) && !top.as_os_str().is_empty())
            .ok_or_else(wrong)?;
        Ok(Nested {
            build_folder: build_folder.to_path_buf(),
            images: build_folder.join(IMAGES).join(named),
        })
    }
}

/// The last name of `path`, where it has one that is text.
fn name(path: &Path) -> Option<&str> {
    path.file_name().and_then(OsStr::to_str)
}
