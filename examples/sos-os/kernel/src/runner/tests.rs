//! Tests of the check of where the kernel names `period`'s ways to run a piece: on texts
//! written here, each a file of the kernel's sources as the build hands it over.

extern crate alloc;

use super::*;
use alloc::format;

/// The one place as it is meant to be: it names `run_piece`, `run_send_with`, `run_drain`
/// and `run_program_kernel` once each, in its code.
const ONE_PLACE_TEXT: &str = "//! Names `period::run_piece` in a comment.
use sos_period::{End, Period, Piece, Ran, Store};
fn run() { let _ = sos_period::run_piece(store, now, piece); }
fn sent() { sos_period::program::run_send_with(store, now, row) }
fn drained() { sos_period::run_drain(store, leave.now()) }
fn program() { let _ = sos_period::program::run_program_kernel(store, now, row, piece); }
";

/// A file that names no way to run a piece, but in comments and inside longer words.
const QUIET: &str = "/// Not `run_step`, nor run_entry: only in a comment.
fn run_pieces() {} // run_piece
fn my_run_piece() {}
";

#[test]
fn a_name_counts_in_code_and_not_in_a_comment_or_inside_a_longer_word() {
    assert_eq!(named(ONE_PLACE_TEXT, "run_piece"), 1);
    assert_eq!(named(QUIET, "run_piece"), 0);
    assert_eq!(named(QUIET, "run_step"), 0);
    assert_eq!(named(QUIET, "run_entry"), 0);
    assert_eq!(named("run_piece(a); x = run_piece;", "run_piece"), 2);
    assert_eq!(named("use sos_period::{run_entry, End};", "run_entry"), 1);
    assert_eq!(
        named("use sos_period::*; run_step(store, doing)", "run_step"),
        1
    );
}

/// `records/briefs/135`: a program's pieces are run by `period::program`'s three ways, and
/// the kernel runs its pieces of the program's by the one that runs a kernel's piece alone,
/// in the one place. `records/briefs/141`, decided 5: H0's send in a system with a program
/// is a way of `period::program`'s too, and the kernel's send is it, never the send of the
/// system alone, which reads no program shown.
#[test]
fn the_ways_are_period_s_nine_and_the_kernel_s_four() {
    assert_eq!(
        WAYS,
        [
            "run_piece",
            "run_step",
            "run_entry",
            "run_send",
            "run_drain",
            "run_program_piece",
            "run_program_step",
            "run_program_kernel",
            "run_send_with"
        ]
    );
    assert_eq!(
        ONE_WAYS,
        [
            "run_piece",
            "run_send_with",
            "run_drain",
            "run_program_kernel"
        ]
    );
    assert_eq!(ONE_PLACE, "run.rs");
}

#[test]
fn sources_that_name_run_piece_once_in_the_one_place_pass() {
    let files = [("run.rs", ONE_PLACE_TEXT), ("machine/acts.rs", QUIET)];
    assert_eq!(check(files), Ok(()));
}

#[test]
fn any_way_named_in_code_anywhere_but_the_one_place_is_refused() {
    for way in WAYS {
        for file in [
            "order.rs",
            "machine/acts.rs",
            "machine/run.rs",
            "run/more.rs",
        ] {
            let text = format!("fn f() {{ sos_period::{way}(store); }}\n");
            let files = [("run.rs", ONE_PLACE_TEXT), (file, text.as_str())];
            assert_eq!(
                check(files),
                Err(Misnamed::Elsewhere { file, way }),
                "{way} {file}"
            );
        }
    }
}

#[test]
fn the_one_place_naming_another_way_is_refused() {
    for way in [
        "run_step",
        "run_entry",
        "run_send",
        "run_program_step",
        "run_program_piece",
    ] {
        let text = format!("{ONE_PLACE_TEXT}fn g() {{ {way}(store); }}\n");
        let files = [("run.rs", text.as_str())];
        let want = Misnamed::Elsewhere {
            file: "run.rs",
            way,
        };
        assert_eq!(check(files), Err(want), "{way}");
    }
}

#[test]
fn either_of_the_kernel_s_ways_named_twice_or_not_at_all_in_the_one_place_is_refused() {
    for way in ONE_WAYS {
        let twice = format!("{ONE_PLACE_TEXT}fn h() {{ {way}(store, now); }}\n");
        let files = [("run.rs", twice.as_str())];
        assert_eq!(check(files), Err(Misnamed::NotOnce { way, times: 2 }));
    }
    let piece_alone = "fn run() { let _ = sos_period::run_piece(store, now, piece); }\n";
    let files = [("run.rs", piece_alone)];
    let want = Misnamed::NotOnce {
        way: "run_send_with",
        times: 0,
    };
    assert_eq!(check(files), Err(want));
    let files = [("run.rs", QUIET), ("order.rs", QUIET)];
    let want = Misnamed::NotOnce {
        way: "run_piece",
        times: 0,
    };
    assert_eq!(check(files), Err(want));
    assert_eq!(check([]), Err(want));
}

#[test]
fn a_file_of_tests_may_name_any_way() {
    let text = "use sos_period::{run_entry, run_piece, run_step};\nfn t() { run_step(s, d); }\n";
    for file in ["tests.rs", "begin/tests.rs", "machine/x/tests.rs"] {
        let files = [("run.rs", ONE_PLACE_TEXT), (file, text)];
        assert_eq!(check(files), Ok(()), "{file}");
        assert!(is_tests(file), "{file}");
    }
    for file in ["tests_of.rs", "begin.rs", "tests/begin.rs", "my_tests.rs"] {
        assert!(!is_tests(file), "{file}");
    }
}
