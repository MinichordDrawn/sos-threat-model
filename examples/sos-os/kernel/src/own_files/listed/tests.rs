//! Tests of the compiler's list of what it read, held to a program's own folders: on lists
//! written here as the compiler writes them on this machine and on others.

extern crate alloc;

use super::*;
use alloc::vec::Vec;

/// A user program's list as the compiler writes it, its files named from where it ran.
const USER: &str = "C:\\t\\out\\user\\deps\\coordinator-27204cdab84c0b41.d: user\\src\\bin\\coordinator.rs user\\src\\bin\\..\\machine\\mod.rs user\\src\\bin\\..\\machine\\end.rs\n\nC:\\t\\out\\user\\deps\\coordinator-27204cdab84c0b41: user\\src\\bin\\coordinator.rs user\\src\\bin\\..\\machine\\mod.rs user\\src\\bin\\..\\machine\\end.rs\n\nuser\\src\\bin\\coordinator.rs:\nuser\\src\\bin\\..\\machine\\mod.rs:\nuser\\src\\bin\\..\\machine\\end.rs:\n\n# env-dep:CARGO_PKG_NAME=sos-user\n";

/// The folders of the user programs: their `src/`, from where the compiler ran and from the
/// root, and what their build wrote.
const ROOTS: [&str; 3] = [
    "user/src",
    "C:/w/user/src",
    "C:\\t\\out\\user\\build\\sos-user-862f88c69fb4cdff\\out",
];

#[test]
fn every_file_of_a_list_is_named_once_for_each_rule_that_names_it() {
    let files: Vec<&str> = files(USER).collect();
    assert_eq!(files.len(), 6);
    assert_eq!(files[0], "user\\src\\bin\\coordinator.rs");
    assert_eq!(files[2], "user\\src\\bin\\..\\machine\\end.rs");
    assert!(files.iter().all(|file| !file.contains("env-dep")));
}

#[test]
fn a_program_built_from_its_own_src_alone_passes() {
    assert_eq!(check(USER, &ROOTS), Ok(()));
    let unix =
        "/t/deps/h1-1.d: hart-kernels/src/bin/h1.rs hart-kernels/src/bin/../machine/mod.rs\n";
    assert_eq!(check(unix, &["hart-kernels/src"]), Ok(()));
}

#[test]
fn a_file_from_outside_its_src_is_refused_by_its_name() {
    for (list, file) in [
        (
            "x.d: user/src/main.rs user/src/../../kernel/src/lib.rs\n",
            "user/src/../../kernel/src/lib.rs",
        ),
        (
            "x.d: user\\src\\main.rs user\\src\\..\\outside.rs\n",
            "user\\src\\..\\outside.rs",
        ),
        ("x.d: user/src/main.rs user/srcs/x.rs\n", "user/srcs/x.rs"),
        ("x.d: user/src/main.rs user/x.rs\n", "user/x.rs"),
        (
            "x.d: user/src/main.rs C:\\w\\kernel\\src\\x.rs\n",
            "C:\\w\\kernel\\src\\x.rs",
        ),
        (
            "x.d: user/src/main.rs C:\\w\\user\\src\\..\\..\\x.rs\n",
            "C:\\w\\user\\src\\..\\..\\x.rs",
        ),
        (
            "x.d: user/src/main.rs ../user/src/x.rs\n",
            "../user/src/x.rs",
        ),
        ("x.d: user/src/main.rs /etc/x\n", "/etc/x"),
        (
            "x.d: user/src/main.rs C:\\..\\user\\src\\x.rs\n",
            "C:\\..\\user\\src\\x.rs",
        ),
        ("x.d: user/src/main.rs user/src\n", "user/src"),
        (
            "x.d: user/src/main.rs c:\\w\\user\\src\\x.rs\n",
            "c:\\w\\user\\src\\x.rs",
        ),
        (
            "x.d: user/src/main.rs C:\\t\\out\\user\\build\\sos-kernel-1\\out\\x.rs\n",
            "C:\\t\\out\\user\\build\\sos-kernel-1\\out\\x.rs",
        ),
    ] {
        assert_eq!(check(list, &ROOTS), Err(Unowned { file }), "{list}");
    }
}

#[test]
fn a_file_its_build_wrote_for_it_passes() {
    let list = "x.d: user/src/main.rs C:\\t\\out\\user\\build\\sos-user-862f88c69fb4cdff\\out\\layout.rs\n";
    assert_eq!(check(list, &ROOTS), Ok(()));
}

#[test]
fn a_space_in_a_name_is_read_as_the_compiler_writes_it() {
    let list = "x.d: my\\ tree/user/src/main.rs my\\ tree/user/src/a\\ b.rs\n";
    assert_eq!(check(list, &["my tree/user/src"]), Ok(()));
    assert_eq!(
        check(list, &["my/user/src"]),
        Err(Unowned {
            file: "my\\ tree/user/src/main.rs"
        })
    );
    let files: Vec<&str> = files(list).collect();
    assert_eq!(
        files,
        ["my\\ tree/user/src/main.rs", "my\\ tree/user/src/a\\ b.rs"]
    );
}

#[test]
fn a_list_that_names_nothing_is_refused() {
    for list in ["", "x.d:\n", "# env-dep:A=b\n"] {
        assert!(check(list, &ROOTS).is_err(), "{list:?}");
    }
}

#[test]
fn a_name_deeper_than_the_bound_is_refused() {
    let mut deep = alloc::string::String::from("x.d: user/src");
    for _ in 0..DEEPEST {
        deep.push_str("/a");
    }
    deep.push_str("/x.rs\n");
    assert!(check(&deep, &ROOTS).is_err());
}
