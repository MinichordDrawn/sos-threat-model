//! Where boot's build runs the builds of images, `build/nested.rs`: a folder of the build
//! folder's own for each profile of boot's, named from boot's build's own folder as Cargo
//! lays it, and nothing guessed where it is laid otherwise (`records/briefs/112`, item 9).
//! Each test hands it folders of its own, and nothing else.

#[path = "../build/nested.rs"]
mod nested;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::nested::{Nested, IMAGES};
    use std::path::{Path, PathBuf};

    /// The machine boot is built for.
    const TARGET: &str = "riscv64imac-unknown-none-elf";

    #[test]
    fn the_builds_of_images_run_in_the_build_folder_s_own_folder_for_boot_s_profile() {
        for (profile, build_folder) in [
            ("release", "/work/target"),
            ("debug", "/work/target"),
            ("debug", "C:\\a b\\target"),
        ] {
            let out = Path::new(build_folder)
                .join(TARGET)
                .join(profile)
                .join("build")
                .join("sos-boot-0123456789abcdef")
                .join("out");
            assert_eq!(
                Nested::of(&out, TARGET),
                Ok(Nested {
                    build_folder: PathBuf::from(build_folder),
                    images: Path::new(build_folder).join("images").join(profile),
                })
            );
        }
        assert_eq!(IMAGES, "images");
    }

    /// The folder is far shorter than boot's build's own: the machine's name, the profile,
    /// `build`, the package's folder with its hash and `out` give way to `images` and the
    /// profile, fifty-eight characters fewer for every file the builds of images make.
    #[test]
    fn the_folder_is_fifty_eight_characters_shorter_than_boot_s_build_s_own() {
        let out = Path::new("/t")
            .join(TARGET)
            .join("release")
            .join("build")
            .join("sos-boot-0123456789abcdef")
            .join("out");
        let images = Nested::of(&out, TARGET).unwrap().images;
        let length = |path: &Path| path.as_os_str().len();
        assert_eq!(length(&out) - length(&images), 58);
    }

    /// A folder not laid as Cargo lays boot's is refused, whichever part is not: nothing is
    /// guessed.
    #[test]
    fn a_folder_not_laid_as_cargo_lays_boot_s_is_refused() {
        for out in [
            "/t/riscv64imac-unknown-none-elf/release/build/sos-boot-0123456789abcdef/in",
            "/t/riscv64imac-unknown-none-elf/release/build/sos-user-0123456789abcdef/out",
            "/t/riscv64imac-unknown-none-elf/release/built/sos-boot-0123456789abcdef/out",
            "/t/x86_64-unknown-linux-gnu/release/build/sos-boot-0123456789abcdef/out",
            "riscv64imac-unknown-none-elf/release/build/sos-boot-0123456789abcdef/out",
            "release/build/sos-boot-0123456789abcdef/out",
            "out",
            "",
        ] {
            let refused = Nested::of(Path::new(out), TARGET).unwrap_err();
            assert!(
                refused.starts_with("boot's build's own folder, ")
                    && refused.ends_with(" is not named"),
                "{out}: {refused}"
            );
        }
    }
}
