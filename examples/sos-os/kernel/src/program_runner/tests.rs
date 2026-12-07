//! Tests of the check of a program's sources: on texts written here, each a file of a
//! program's sources as its build hands it over.

extern crate alloc;

use super::*;
use alloc::format;

/// A file that names no way to run a piece, but in comments and inside longer words.
const QUIET: &str = "/// Not `run_step`, nor run_entry: only in a comment.
fn run_pieces() {} // run_piece
fn my_run_piece() {}
";

#[test]
fn a_program_s_sources_that_name_no_way_pass() {
    let files = [("main.rs", QUIET), ("machine/acts.rs", QUIET)];
    assert_eq!(check(files), Ok(()));
    assert_eq!(check([]), Ok(()));
}

#[test]
fn a_program_naming_any_way_in_code_in_any_file_is_refused_its_run_rs_among_them() {
    for way in WAYS {
        for file in ["main.rs", "run.rs", "machine/acts.rs", "bin/h0.rs"] {
            let text = format!("fn f() {{ sos_period::{way}(store); }}\n");
            let files = [("main.rs", QUIET), (file, text.as_str())];
            assert_eq!(
                check(files),
                Err(Misnamed::Elsewhere { file, way }),
                "{way} {file}"
            );
        }
    }
}

#[test]
fn a_program_s_file_of_tests_may_name_any_way() {
    let text = "use sos_period::{run_entry, run_piece, run_step};\nfn t() { run_step(s, d); }\n";
    for file in ["tests.rs", "machine/tests.rs"] {
        assert_eq!(check([("main.rs", QUIET), (file, text)]), Ok(()), "{file}");
    }
}
