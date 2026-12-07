//! Tests of the check that a program takes no file by its path from outside its own `src/`:
//! on texts written here, each a file of a program's sources as its build hands it over.

extern crate alloc;

use super::*;
use alloc::format;

/// How each of the four kernels takes the machine half they share: from inside `src/`.
const BIN: &str = "#![no_std]\n#[path = \"../machine/mod.rs\"]\nmod machine;\n";

/// A file of another package's, taken as the kernels took them before the library for the
/// machine.
const ELSEWHERE: &str = "#[path = \"../../../other/src/machine/cause.rs\"]\nmod cause;\n";

#[test]
fn a_program_that_takes_files_only_from_inside_its_own_src_passes() {
    let files = [
        ("bin/h0.rs", BIN),
        ("machine/mod.rs", "mod acts;\n"),
        (
            "machine/sbi.rs",
            "#[path = \"sbi/timer.rs\"]\npub mod timer;\n",
        ),
        (
            "main.rs",
            "#[path = \"./machine/../machine/mod.rs\"]\nmod machine;\n",
        ),
    ];
    assert_eq!(check(files), Ok(()));
    assert_eq!(check([]), Ok(()));
}

#[test]
fn a_file_taken_from_another_package_is_refused_with_its_path() {
    let files = [("bin/h0.rs", BIN), ("machine/mod.rs", ELSEWHERE)];
    assert_eq!(
        check(files),
        Err(Outside {
            file: "machine/mod.rs",
            path: "../../../other/src/machine/cause.rs"
        })
    );
}

#[test]
fn a_path_that_climbs_past_src_by_one_folder_is_refused_from_any_depth() {
    for (file, path) in [
        ("main.rs", "../x.rs"),
        ("bin/h0.rs", "../../x.rs"),
        ("machine/sbi/timer.rs", "../../../x.rs"),
        ("machine/mod.rs", "a/../../../x.rs"),
        ("main.rs", "machine/../../src/main.rs"),
    ] {
        let text = format!("#[path = \"{path}\"]\nmod x;\n");
        assert_eq!(
            check([(file, text.as_str())]),
            Err(Outside { file, path }),
            "{file} {path}"
        );
    }
}

#[test]
fn a_path_from_the_root_or_a_drive_is_refused() {
    for path in ["/x.rs", "C:/x.rs", "C:\\\\x.rs", "\\\\server\\\\x.rs"] {
        let text = format!("#[path = \"{path}\"]\nmod x;\n");
        assert_eq!(
            check([("main.rs", text.as_str())]),
            Err(Outside {
                file: "main.rs",
                path
            }),
            "{path}"
        );
    }
}

#[test]
fn an_attribute_with_no_path_in_quotes_is_refused() {
    let text = "#[path = concat!(\"..\", \"/x.rs\")]\nmod x;\n";
    let refused = check([("main.rs", text)]);
    assert!(
        matches!(
            refused,
            Err(Outside {
                file: "main.rs",
                ..
            })
        ),
        "{refused:?}"
    );
}

#[test]
fn an_attribute_in_a_comment_is_not_code() {
    let text = "// #[path = \"../../other/src/x.rs\"]\n/// Takes no file: `#[path = \"..\"]`.\n";
    assert_eq!(check([("main.rs", text)]), Ok(()));
}

/// Whether `text`, as the file `main.rs`, is refused, whatever path is named.
fn refused(text: &str) -> bool {
    matches!(
        check([("main.rs", text)]),
        Err(Outside {
            file: "main.rs",
            ..
        })
    )
}

/// The probe of brief 62's reader: the attribute in `cfg_attr`, which the compiler applies
/// where the condition holds, here the build for the machine.
#[test]
fn a_path_in_cfg_attr_is_refused_with_its_path() {
    let path = "../../../hart-kernels/src/machine/counter.rs";
    for text in [
        format!("#[cfg_attr(machine, path = \"{path}\")]\nmod counter;\n"),
        format!("#[cfg_attr(all(), cfg_attr(machine, path = \"{path}\"))]\nmod counter;\n"),
        format!("#![cfg_attr(machine, path = \"{path}\")]\n"),
    ] {
        assert_eq!(
            check([("machine/mod.rs", text.as_str())]),
            Err(Outside {
                file: "machine/mod.rs",
                path
            }),
            "{text}"
        );
    }
    let inside = "#[cfg_attr(machine, path = \"sbi/timer.rs\")]\nmod timer;\n";
    assert_eq!(check([("machine/sbi.rs", inside)]), Ok(()));
}

/// The attribute spelt with spaces, a line break or a comment between its tokens, all of
/// which the compiler takes as the plain attribute; and its name written raw.
#[test]
fn the_attribute_in_any_spelling_the_compiler_takes_is_refused_with_its_path() {
    for text in [
        "# [path = \"../x.rs\"]\nmod x;\n",
        "#[ path = \"../x.rs\" ]\nmod x;\n",
        "#[path=\"../x.rs\"]\nmod x;\n",
        "#\n[\npath\n=\n\"../x.rs\"\n]\nmod x;\n",
        "#[path /* the file */ = \"../x.rs\"]\nmod x;\n",
        "#[path // the file\n = \"../x.rs\"]\nmod x;\n",
        "#[r#path = \"../x.rs\"]\nmod x;\n",
        "#[path = r\"../x.rs\"]\nmod x;\n",
        "#[path = r#\"../x.rs\"#]\nmod x;\n",
        "mod a; #[path = \"../x.rs\"] mod x;\n",
    ] {
        assert_eq!(
            check([("main.rs", text)]),
            Err(Outside {
                file: "main.rs",
                path: "../x.rs"
            }),
            "{text}"
        );
    }
}

/// A path whose quotes hold an escape is refused, whatever it spells: `\x2e\x2e` is `..`.
#[test]
fn a_path_with_an_escape_in_its_quotes_is_refused() {
    for text in [
        "#[path = \"\\x2e\\x2e/x.rs\"]\nmod x;\n",
        "#[path = \"machine\\u{2f}x.rs\"]\nmod x;\n",
        "#[path = b\"x.rs\"]\nmod x;\n",
    ] {
        assert!(refused(text), "{text}");
    }
}

/// The attribute made by a macro, whose name or whole text is a fragment the macro is handed,
/// so that no `path` is written in it.
#[test]
fn an_attribute_a_macro_fills_in_is_refused() {
    for text in [
        "macro_rules! m { ($a:meta) => { #[$a] mod x; }; }\nm!(path = \"../x.rs\");\n",
        "macro_rules! m { ($p:literal) => { #[path = $p] mod x; }; }\nm!(\"../x.rs\");\n",
    ] {
        assert!(refused(text), "{text}");
    }
}

/// The three ways of the language to take a file's text into a program, each with a path
/// that climbs past `src/`: the probes of brief 62's reader, and the third.
#[test]
fn each_include_macro_of_a_file_outside_src_is_refused_with_its_path() {
    let path = "../../../hart-kernels/src/machine/counter.rs";
    for text in [
        format!("include!(\"{path}\");\n"),
        format!("const A: &str = include_str!(\"{path}\");\n"),
        format!("const A: &[u8] = include_bytes!(\"{path}\");\n"),
        format!("const A: &str = core::include_str! [\"{path}\"];\n"),
        format!("const A: &str = ::core::include_str! {{ \"{path}\" }};\n"),
        format!("const A: &str = r#include_str!(\"{path}\");\n"),
        format!("const A: &str = include_str!(\n    \"{path}\",\n);\n"),
        format!("#[doc = include_str!(\"{path}\")]\nmod x;\n"),
    ] {
        assert_eq!(
            check([("machine/mod.rs", text.as_str())]),
            Err(Outside {
                file: "machine/mod.rs",
                path
            }),
            "{text}"
        );
    }
}

/// An include macro whose path is not written in plain quotes is refused, for no build writes
/// a file for a program to include: the path made from where the build writes, from pieces,
/// or handed by a macro; and a name that holds one of the three without a `!` after it.
#[test]
fn an_include_macro_with_no_plain_path_in_quotes_is_refused() {
    for text in [
        "include!(concat!(env!(\"OUT_DIR\"), \"/page.rs\"));\n",
        "const A: &str = include_str!(concat!(\"..\", \"/x.rs\"));\n",
        "macro_rules! m { ($p:literal) => { include_bytes!($p) }; }\n",
        "use core::include_str as text;\nconst A: &str = text!(\"../x.rs\");\n",
        "const A: &str = include_str!();\n",
        "const A: &str = include_str!(\"x.rs\" \"y.rs\");\n",
        "const A: &str = include_str!\n",
    ] {
        assert!(refused(text), "{text}");
    }
}

/// An include macro of a file inside `src/`, which the language reads from the folder of the
/// file that names it, as it reads a module's path.
#[test]
fn an_include_of_a_file_inside_src_passes() {
    let files = [
        (
            "machine/mod.rs",
            "const A: &str = include_str!(\"sbi/line.txt\");\n",
        ),
        ("bin/h0.rs", "include!(\"../machine/acts.rs\");\n"),
    ];
    assert_eq!(check(files), Ok(()));
    let climbs = [("bin/h0.rs", "include!(\"../../machine/acts.rs\");\n")];
    assert_eq!(
        check(climbs),
        Err(Outside {
            file: "bin/h0.rs",
            path: "../../machine/acts.rs"
        })
    );
}

/// What lies in quotes or in a comment is no code, however it is spelt: line, block and
/// nested comments, strings with escaped quotes, raw strings, characters and lifetimes.
#[test]
fn quoted_text_and_comments_hold_no_attribute_and_no_macro() {
    let text = concat!(
        "/// `#[path = \"../x.rs\"]` and `include!(\"../x.rs\")`\n",
        "//! include_str!(\"../x.rs\")\n",
        "/* #[path = \"../x.rs\"] /* include!(\"../x.rs\") */ still a comment */\n",
        "const A: &str = \"#[path = \\\"../x.rs\\\"] include!(\\\"../x.rs\\\")\";\n",
        "const B: &str = r#\"#[path = \"../x.rs\"] include_bytes!(\"../x.rs\")\"#;\n",
        "const C: char = '#'; const D: char = '\\''; const E: char = '\"';\n",
        "fn f<'a>(x: &'a str) -> &'a str { x } // #[path = \"../x.rs\"]\n",
        "#[doc = \"path\"] #[allow(dead_code)] #[cfg_attr(machine, no_std)] mod y;\n",
        "core::arch::asm!(\"# include!(../x.rs)\", \"1: wfi\", \"j 1b\");\n",
    );
    assert_eq!(check([("main.rs", text)]), Ok(()));
}

/// Text the compiler would refuse is read to its end, and an attribute or a macro left open
/// at the end is refused or let be, never read past.
#[test]
fn text_left_open_at_its_end_is_read_to_its_end() {
    for text in ["\"", "r#\"", "b'", "'", "/*", "/* /* */", "#", "#!", "#["] {
        assert_eq!(check([("main.rs", text)]), Ok(()), "{text}");
    }
    for text in ["#[path", "#[path =", "include_str!(", "include!(\"x.rs\""] {
        assert!(refused(text), "{text}");
    }
}

#[test]
fn the_first_file_that_takes_one_from_outside_is_named() {
    let files = [
        ("bin/h0.rs", BIN),
        ("a.rs", "#[path = \"../one.rs\"]\nmod one;\n"),
        ("b.rs", "#[path = \"../two.rs\"]\nmod two;\n"),
    ];
    assert_eq!(
        check(files),
        Err(Outside {
            file: "a.rs",
            path: "../one.rs"
        })
    );
}

/// A path written from `./` is read from the folder of the file that names it, as the
/// compiler reads it: `.` is that folder, and no folder deeper (brief 66's break O4).
#[test]
fn a_path_written_from_dot_slash_is_read_from_the_file_s_own_folder() {
    for (file, path) in [
        ("main.rs", "./../x.rs"),
        ("bin/h0.rs", "./../../x.rs"),
        ("machine/mod.rs", "./././../../x.rs"),
    ] {
        let text = format!("#[path = \"{path}\"]\nmod x;\n");
        assert_eq!(
            check([(file, text.as_str())]),
            Err(Outside { file, path }),
            "{file} {path}"
        );
    }
    let inside = [(
        "bin/h0.rs",
        "#[path = \"./../machine/mod.rs\"]\nmod machine;\n",
    )];
    assert_eq!(check(inside), Ok(()));
}

/// A backslash inside quotes takes the character after it, an escaped quote among them, so
/// the quotes end where the compiler ends them and what follows is read as code (brief 66's
/// break O8).
#[test]
fn a_backslash_inside_quotes_takes_the_next_character() {
    for text in [
        "const A: &str = \"\\\"\"; #[path = \"../x.rs\"] mod x;\n",
        "const A: &str = \"\\\\\\\"\"; #[path = \"../x.rs\"] mod x;\n",
        "const A: &str = \"a\\\"b\\\"c\"; #[path = \"../x.rs\"] mod x;\n",
    ] {
        assert_eq!(
            check([("main.rs", text)]),
            Err(Outside {
                file: "main.rs",
                path: "../x.rs"
            }),
            "{text}"
        );
    }
}

/// Assembly text that names a file for the assembler to read: `.incbin` and `.include`, in
/// any case, in one piece, made by `concat!` from pieces, or spelt with escapes. The
/// compiler's list of what it read does not name a file the assembler reads.
#[test]
fn assembly_text_that_names_a_file_is_refused() {
    for text in [
        "core::arch::global_asm!(\".incbin \\\"../x.bin\\\"\");\n",
        "core::arch::global_asm!(\".pushsection .rodata\", \".incbin \\\"x.bin\\\"\", \".popsection\");\n",
        "core::arch::global_asm!(\".include \\\"x.s\\\"\");\n",
        "core::arch::global_asm!(\".INCBIN \\\"x.bin\\\"\");\n",
        "core::arch::global_asm!(r#\".Include \"x.s\"\"#);\n",
        "core::arch::global_asm!(\"\\x2eincbin \\\"x.bin\\\"\");\n",
        "core::arch::global_asm!(\"\\u{2e}incbin \\\"x.bin\\\"\");\n",
        "core::arch::global_asm!(\".inc\\\n    bin \\\"x.bin\\\"\");\n",
        "core::arch::global_asm!(concat!(\".inc\", \"bin \\\"x.bin\\\"\"));\n",
        "core::arch::global_asm!(concat!(\".in\", \"cl\", \"ude \\\"x.s\\\"\"));\n",
        "core::arch::global_asm!(concat!(\".inc\", stringify!(bin), \" \\\"x.bin\\\"\"));\n",
        "core::arch::global_asm!(stringify!(.incbin \"x.bin\"));\n",
        "macro_rules! m { ($t:literal) => { core::arch::global_asm!($t); }; }\nm!(\".incbin \\\"x\\\"\");\n",
    ] {
        assert!(refused(text), "{text}");
    }
}

/// Assembly text that names no file passes, the stop on no stack's `concat!` of plain text
/// among it, and so do the words `incbin` and `include` in comments.
#[test]
fn assembly_text_that_names_no_file_passes() {
    let text = concat!(
        "core::arch::global_asm!(\".pushsection .rodata.x, \\\"a\\\"\", \".dword y\", \".popsection\");\n",
        "macro_rules! no_stack_stop { () => { concat!(\"csrci sstatus, {interrupts}\\n\", \".if {hypervisor}\\n\", \"1:\\n\", \"wfi\\n\", \"j 1b\\n\",) }; }\n",
        "core::arch::naked_asm!(\"li t0, {stop}\", \"csrw stvec, t0\", \"jr a1\", stop = const 1);\n",
        "// .incbin \"x.bin\"\n",
        "/* .include \"x.s\" */\n",
        "const INCLUDED: &str = \"the module included\";\n",
    );
    assert_eq!(check([("main.rs", text)]), Ok(()));
}

/// A module's path is read from the folder of the file that declares it only where the module
/// is a file of its own declared outside every module written in the file: so the attribute
/// is refused on a module written in the file, inside one, as an inner attribute, and on
/// anything but a module, where the compiler reads it from somewhere else or not at all
/// (brief 66's two paths that are each inside and together are not).
#[test]
fn a_path_on_or_inside_a_module_written_in_the_file_is_refused() {
    for text in [
        "#[path = \"..\"]\nmod climb {\n    #[path = \"../outside.rs\"]\n    mod outside;\n}\n",
        "#[path = \"machine\"]\nmod climb {}\n",
        "mod a {\n    #[path = \"x.rs\"]\n    mod x;\n}\n",
        "mod a { mod b { } #[path = \"x.rs\"] mod x; }\n",
        "#![path = \"x.rs\"]\n",
        "#[path = \"x.rs\"]\nfn x() {}\n",
        "#[path = \"x.rs\"]\n",
        "#[cfg_attr(machine, path = \"x.rs\")]\nmod x { }\n",
    ] {
        assert!(refused(text), "{text}");
    }
}

/// The attribute on a module of its own, with other attributes and a visibility beside it,
/// and after a module written in the file has ended, passes.
#[test]
fn a_path_on_a_module_of_its_own_passes() {
    for text in [
        "#[path = \"machine/mod.rs\"]\nmod machine;\n",
        "#[path = \"machine/mod.rs\"]\npub mod machine;\n",
        "#[path = \"machine/mod.rs\"]\npub(crate) mod machine;\n",
        "#[path = \"machine/mod.rs\"]\n#[allow(dead_code)]\nmod machine;\n",
        "#[cfg(test)]\n#[path = \"machine/mod.rs\"]\nmod machine;\n",
        "mod a { fn f() {} }\n#[path = \"machine/mod.rs\"]\nmod machine;\n",
    ] {
        assert_eq!(check([("main.rs", text)]), Ok(()), "{text}");
    }
}

/// A file inside `src/` that is no `.rs` file is held as any other: its build hands every
/// file under `src/`, and one taken by `include!` or by a module's path and holding the
/// attribute is refused (brief 66's two such spellings).
#[test]
fn a_file_that_is_no_rs_file_is_held_as_any_other() {
    let files = [
        ("machine/mod.rs", "include!(\"inner.txt\");\n"),
        (
            "machine/inner.txt",
            "#[path = \"../../outside.rs\"]\nmod outside;\n",
        ),
    ];
    assert_eq!(
        check(files),
        Err(Outside {
            file: "machine/inner.txt",
            path: "../../outside.rs"
        })
    );
}
