//! Boot's build's hold of every laid image to holding no folder of the machine that built it,
//! `build/folders.rs`, held to what it must refuse and what it must take
//! (`records/briefs/106`, item 5; `records/briefs/111-handback.md`, break 18): what it
//! refuses and what it does not hold, the spellings it tries, that it finds a folder in either
//! letter case and with either separator, and the remapping it hands the builds of images.
//! Each test hands it folders and bytes it makes itself, and nothing else; no folder here is
//! a folder of any machine's.

#[path = "../build/folders.rs"]
mod folders;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::folders::{spellings, Folders};

    /// A commit as the compiler says it, among the other lines it says.
    const SAID: &str = "rustc 1.0.0\nbinary: rustc\ncommit-hash: 0123abcdef\nhost: x\n";

    /// A home with each kind of separator and letters of both cases.
    const HOME: &str = "C:\\Users\\Builder/Work";

    /// Folders that know `HOME` as Cargo's home, and nothing else.
    fn home() -> Folders {
        Folders::of(vec![("Cargo's home", HOME.to_owned())], None, SAID).unwrap()
    }

    #[test]
    fn a_folder_is_tried_as_written_and_with_every_separator_of_each_kind() {
        assert_eq!(
            spellings(HOME),
            [
                "C:\\Users\\Builder/Work".to_owned(),
                "C:/Users/Builder/Work".to_owned(),
                "C:\\Users\\Builder\\Work".to_owned(),
            ]
        );
    }

    /// An image that holds the folder in any of its spellings, in any letters' case, is
    /// refused, saying which image, which folder and where; one that holds it in none is
    /// taken.
    #[test]
    fn an_image_that_holds_a_folder_in_either_case_and_with_either_separator_is_refused() {
        let folders = home();
        for held in [
            "C:\\Users\\Builder/Work",
            "C:/Users/Builder/Work",
            "C:\\Users\\Builder\\Work",
            "c:\\users\\builder\\work",
            "C:/USERS/BUILDER/WORK",
            "c:/uSeRs/bUiLdEr/wOrK",
        ] {
            let image = [b"\0\x13panic at ".as_slice(), held.as_bytes(), b"/x.rs"].concat();
            assert_eq!(
                folders.refuse("h1", &image),
                Err(format!(
                    "the image of h1 holds Cargo's home, {HOME}, at byte 0xb: no image holds \
                     a path of the machine that built it"
                )),
                "{held}"
            );
        }
        for taken in [
            b"".as_slice(),
            b"/rustc/0123abcdef/library/core/src/iter/range.rs",
            b"C:\\Users\\Builder",
            b"C:\\Users\\Builder/Wor",
            b"C:\\Users\\Builder Work",
            b"D:\\Users\\Builder\\Work",
        ] {
            assert_eq!(folders.refuse("h1", taken), Ok(()));
        }
    }

    /// The first folder known that the image holds is said, in the order it was handed.
    #[test]
    fn every_folder_known_is_held_and_the_first_held_is_said() {
        let folders = Folders::of(
            vec![
                ("the toolchain's folder", "/opt/tool".to_owned()),
                ("the workspace's folder", "/home/b/work".to_owned()),
                ("the user's home", "/home/b".to_owned()),
            ],
            None,
            SAID,
        )
        .unwrap();
        let said = |bytes: &[u8]| folders.refuse("coordinator", bytes).unwrap_err();
        assert!(said(b"/opt/tool/x").contains("holds the toolchain's folder, /opt/tool,"));
        assert!(said(b"\\home\\b\\work").contains("holds the workspace's folder,"));
        assert!(said(b"/home/b/other").contains("holds the user's home, /home/b, at byte 0x0"));
        assert_eq!(
            folders.refuse("coordinator", b"/opt/tools"),
            Err(said(b"/opt/tool"))
        );
        assert_eq!(folders.refuse("coordinator", b"/home"), Ok(()));
    }

    /// The root alone is no folder of the machine's, and is not held: every image would hold
    /// it. Nor is a folder of no name. So on every host.
    #[test]
    fn the_root_or_nothing_alone_is_not_held() {
        let folders = Folders::of(
            vec![("the root", "/".to_owned()), ("nothing", String::new())],
            None,
            SAID,
        )
        .unwrap();
        assert_eq!(folders.refuse("h0", b"C:\\ C: / \\ anything"), Ok(()));
    }

    /// Nor is a drive alone, or the root written with the other separator, where the host
    /// has drives: a folder is read as the host that builds reads its own, and on a host
    /// with none `C:` is a folder's name like any other.
    #[cfg(windows)]
    #[test]
    fn a_drive_alone_is_not_held_where_the_host_has_drives() {
        let folders = Folders::of(
            vec![
                ("a drive", "C:\\".to_owned()),
                ("a drive", "C:".to_owned()),
                ("the root", "\\".to_owned()),
            ],
            None,
            SAID,
        )
        .unwrap();
        assert_eq!(folders.refuse("h0", b"C:\\ C: / \\ anything"), Ok(()));
    }

    /// The builds of images are handed the compiler's remapping of the toolchain's folder of
    /// the library's sources to the name the library was built with, where it has that
    /// folder, and nothing where it has none; a folder a setting's literal string cannot hold
    /// is refused.
    #[test]
    fn the_remapping_is_of_the_library_s_sources_to_the_name_it_was_built_with() {
        let library = "C:\\tool\\lib\\rustlib\\src\\rust";
        let folders = Folders::of(Vec::new(), Some(library.to_owned()), SAID).unwrap();
        assert_eq!(
            folders.remap(),
            Ok(Some(format!(
                "build.rustflags=['--remap-path-prefix={library}=/rustc/0123abcdef/']"
            )))
        );
        assert_eq!(home().remap(), Ok(None));
        for spoilt in ["C:\\it's\\rust", "C:\\a\nb"] {
            let folders = Folders::of(Vec::new(), Some(spoilt.to_owned()), SAID).unwrap();
            assert!(folders.remap().is_err(), "{spoilt}");
        }
    }

    #[test]
    fn a_compiler_that_does_not_say_its_commit_in_hexadecimal_is_refused() {
        for said in [
            "",
            "rustc 1.0.0\n",
            "commit-hash: \n",
            "commit-hash: unknown\n",
            "commit-hash: 0123 abc\n",
        ] {
            assert_eq!(
                Folders::of(Vec::new(), None, said).err(),
                Some("the compiler does not say its commit".to_owned()),
                "{said:?}"
            );
        }
    }
}
