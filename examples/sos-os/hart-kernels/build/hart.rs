//! The rule that only `machine/handed.rs` says which hart a kernel is (`records/briefs/71`,
//! decided 2). It is a rule of spellings, not a type: the language has no structure that
//! lets a library's maker of an `Own` be reached from one file of another package alone,
//! since a public item of a library is named by every module of every package that takes
//! it, and a type only one file makes can be asked for only through a trait, which any
//! file of that package may implement for a type of its own.
//!
//! So in every file of the kernels' sources but [`HANDED`] and the four programs, `bin/`,
//! [`check`] refuses every way to name a hart, a hart's number, an `Own` or a `Handed`: the
//! names [`NAMES`] wherever they stand; a path into the program's own root, `crate::` or
//! `super::super::`, or from `machine/mod.rs` `super::`, where each program says which hart
//! it is; `extern crate`, which would rename a package; a glob of another package's items;
//! and any path into another of the project's packages, by its name or by a name a `use`
//! bound to it, that is not one of [`MAY_NAME`]. Each of those is a type, a module, a
//! constant or a function that is not, does not hold and does not give a hart, a hart's
//! number, an `Own` or a `Handed`, but for a function that takes one, which no file but
//! `handed.rs` can give it: this kernel's own hart is reached only through what
//! `handed.rs` gives, the machine's `own()` and its numbers. A path read whole and refused
//! by its whole spelling, so a type alias, a `use ... as`, a re-export or a module bound
//! by a `use` does not pass it; but a name a macro makes is not seen.

use crate::paths;
use crate::tokens::Token;

/// The one file of the machine half that says which hart this kernel is.
pub const HANDED: &str = "machine/handed.rs";

/// The project's packages a kernel takes, by the names its source calls them.
pub const PACKAGES: [&str; 7] = [
    "sos_types",
    "sos_kernel",
    "sos_machine",
    "sos_pages",
    "sos_parts",
    "sos_period",
    "sos_clock",
];

/// Names refused wherever they stand: each program's constant, and the types of a hart, of
/// a kernel's own and of its routine's numbers.
pub const NAMES: [&str; 4] = ["HART", "Hart", "Own", "Handed"];

/// Every path into another of the project's packages a file of the kernels' sources but
/// `handed.rs` and the programs may name, each read: none is, holds or gives a hart, a
/// hart's number, an `Own` or a `Handed`. A path names the item and nothing under it, but
/// for those in [`WITH_MEMBERS`].
pub const MAY_NAME: [&str; 82] = [
    // The clock: the two types a kernel's timer and its read of the counter take.
    "sos_clock::EdgeAt",
    "sos_clock::Reading",
    "sos_clock::Reading::from_counter",
    // The library's two comparisons before a user piece, and the way in.
    "sos_kernel::agreed",
    "sos_kernel::agreed::compared",
    "sos_kernel::first_table",
    "sos_kernel::first_table::compared",
    "sos_kernel::first_table::Enters",
    "sos_kernel::first_table::Expected",
    "sos_kernel::first_table::Admitted",
    "sos_kernel::first_table::leaving::BeginAt",
    "sos_kernel::first_table::leaving::Counteren",
    "sos_kernel::first_table::leaving::Envcfg",
    "sos_kernel::first_table::leaving::Hstatus",
    "sos_kernel::first_table::leaving::Satp",
    "sos_kernel::first_table::leaving::StackTop",
    "sos_kernel::first_table::leaving::Status",
    "sos_kernel::first_table::leaving::WayIn",
    // The routine between two pieces.
    "sos_kernel::begin::AtAfresh",
    "sos_kernel::begin::Between",
    "sos_kernel::begin::EntryWord",
    "sos_kernel::begin::PeriodWord",
    "sos_kernel::begin::PlaceWord",
    "sos_kernel::begin::Words",
    // The order of acts, and what it hands back.
    "sos_kernel::order",
    "sos_kernel::order::Acts",
    "sos_kernel::order::Timer",
    "sos_kernel::order::TimerRefused",
    "sos_kernel::order::Waiting",
    "sos_kernel::order::RunEnds",
    "sos_kernel::order::afresh",
    "sos_kernel::order::begun",
    "sos_kernel::order::trap",
    // The machine's own, asked of it; H0's drain and its leave; H0's send, the send as
    // begun, and its way out for rows on the screen; the look at its programs.
    "sos_kernel::routine::Whose",
    "sos_kernel::begin::In",
    "sos_kernel::drain",
    "sos_kernel::drain::drain",
    "sos_kernel::begin::Out",
    "sos_kernel::send",
    "sos_kernel::send::send_asking",
    "sos_kernel::send::Screen",
    "sos_kernel::loaded",
    "sos_kernel::loaded::Entered",
    "sos_kernel::loaded::entered",
    "sos_kernel::run::Run",
    // Stopping, the silent stop's four words and its type, a trap, the numbers of the first
    // code page.
    "sos_kernel::stop",
    "sos_kernel::stop::Stops",
    "sos_kernel::stop::stop_hart",
    "sos_kernel::stop::end",
    "sos_kernel::silent::Registers",
    "sos_kernel::silent::Loaded",
    "sos_kernel::silent::Routine",
    "sos_kernel::hart_layout::TRAP_STOP",
    "sos_kernel::registers::SIE",
    "sos_kernel::hypervisor",
    "sos_kernel::hypervisor::MACHINE",
    "sos_kernel::firmware",
    // The library for the machine.
    "sos_machine::memory::Reach",
    "sos_machine::memory::Reach::of",
    "sos_machine::with_entry_list",
    "sos_machine::no_stack_stop",
    "sos_machine::silent_stop",
    "sos_machine::program::Program",
    "sos_machine::screen::Call",
    // The read of what was typed: the program that reads, and the drain's way in over it.
    "sos_machine::program::Reads",
    "sos_machine::typed::Typed",
    "sos_machine::cause",
    "sos_machine::cause::read",
    // The pages and the period.
    "sos_pages::store::Memory",
    "sos_pages::store::Memory::without_device",
    "sos_pages::store::Memory::reading",
    "sos_period::Period",
    "sos_period::TheEnd",
    // How many bytes a drain asks the firmware for, the same for every hart.
    "sos_parts::input::TYPED",
    // The routine's places, which are distances in a page, the same for every hart.
    "sos_parts::paged::WORD_LEN",
    "sos_parts::routine::ACT_3_STOP",
    "sos_parts::routine::ACT_6_STOP",
    "sos_parts::routine::ACT_7_STOP",
    "sos_parts::routine::COMPLEMENT",
    "sos_parts::routine::NUMBER",
    "sos_parts::routine::ON",
    "sos_parts::routine::STOP",
];

/// Paths whose members a file may name too: enums whose variants carry no hart that a file
/// can make, a trap's flag and its maker from the register, the end of a run's place, the
/// firmware's numbers, and an answer of the firmware.
pub const WITH_MEMBERS: [&str; 11] = [
    "sos_kernel::agreed::Agreement",
    "sos_kernel::first_table::Compared",
    "sos_kernel::order::Last",
    "sos_kernel::stop::Why",
    "sos_kernel::trapped::Fired",
    "sos_kernel::routine::Device",
    "sos_kernel::firmware",
    "sos_machine::program::Answer",
    "sos_pages::store::Stop",
    "sos_period::End",
    "sos_pages::place::View",
];

/// Whether a file of the kernels' sources but `handed.rs` and the programs may name `path`.
fn may_name(path: &str) -> bool {
    MAY_NAME.contains(&path)
        || WITH_MEMBERS.iter().any(|whole| {
            path == *whole
                || path
                    .strip_prefix(whole)
                    .is_some_and(|rest| rest.starts_with("::"))
        })
}

/// Refuses `file`, read as `tokens`, where it names a hart, a hart's number, an `Own` or a
/// `Handed` by any way this rule knows, and is not [`HANDED`] or a program's.
pub fn check(file: &str, tokens: &[Token<'_>]) -> Result<(), String> {
    if file == HANDED || file.starts_with("bin/") {
        return Ok(());
    }
    let refused = |what: &str| {
        Err(format!(
            "{file} names `{what}`, where only {HANDED} says which hart this kernel is: a \
             file of the kernels' but it names nothing of another package but what this \
             package's build lists, `hart::MAY_NAME`"
        ))
    };
    if let Some(name) = tokens.iter().find_map(|token| match token {
        Token::Name(name) if NAMES.contains(name) => Some(*name),
        _ => None,
    }) {
        return refused(name);
    }
    let into_the_root = file == "machine/mod.rs";
    for window in tokens.windows(4) {
        match window {
            [Token::Name("crate"), Token::Mark(':'), Token::Mark(':'), _] => {
                return refused("crate::")
            }
            [Token::Name("super"), Token::Mark(':'), Token::Mark(':'), Token::Name("super")] => {
                return refused("super::super")
            }
            [Token::Name("super"), Token::Mark(':'), Token::Mark(':'), _] if into_the_root => {
                return refused("super::")
            }
            [Token::Name("extern"), Token::Name("crate"), _, _] => return refused("extern crate"),
            _ => {}
        }
    }
    let unlisted: Vec<String> = paths::named(tokens, &PACKAGES)
        .into_iter()
        .filter(|path| path.ends_with('*') || !may_name(path))
        .collect();
    if unlisted.is_empty() {
        Ok(())
    } else {
        refused(&unlisted.join("`, `"))
    }
}
