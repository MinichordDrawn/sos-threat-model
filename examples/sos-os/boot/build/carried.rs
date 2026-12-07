//! Each built image held to boot's clock, and laid as its flat file, in boot's build.
//! `records/briefs/103`, decided 4: every image that holds a clock carries its lengths where
//! boot's build can read them, and boot's build refuses to build where an image's lengths
//! are not its own.
//!
//! The builds of images write each image as the linker's ELF file, which carries the
//! lengths of the clock the image was built with as symbols of its own, `sos_clock`'s
//! [`NAMES`](sos_clock::NAMES). [`flat`] reads one file's bytes by the library's `elf`,
//! refuses it unless it carries every length and each is the length of boot's own clock for
//! this build, [`Own`], the one the clock's build read `SOS_PERIOD` for and boot's build
//! handed every build of images; and gives the file's loaded sections, from the first, the
//! places between them zero, as the flat file boot's link lays in the image's pages. It reads
//! and writes no file, so the package's test `tests/carried.rs` hands it files it makes
//! itself (`records/briefs/110-handback.md`, break 18).

use sos_clock::Lengths;
use sos_kernel::elf::Elf;

/// Boot's own clock for this build, which every image is held to: its lengths, and what
/// `SOS_PERIOD` was set to where the clock was compiled, or `None` where it was unset.
#[derive(Clone, Copy, Debug)]
pub struct Own<'a> {
    /// The lengths of boot's clock for this build.
    pub lengths: Lengths,
    /// What the variable was set to, if it was.
    pub set: Option<&'a str>,
}

/// What the period was asked for by, in words: the variable's text as it was set, or that
/// it was unset, which is the cautious preset.
pub fn asked(set: Option<&str>) -> String {
    match set {
        Some(text) => format!("{} {text:?}", sos_clock::VARIABLE),
        None => format!(
            "{} unset, which is the preset {}",
            sos_clock::VARIABLE,
            sos_clock::said(None)
        ),
    }
}

/// The flat file of the image of `program`, built by `cargo <alias>`, from `bytes`, the ELF
/// file its build made: its loaded sections, from the first, the places between zero.
/// Refused, saying why, where the file is no ELF file of the machine's, carries no lengths
/// of a clock, carries lengths not `own`'s, or loads nothing.
pub fn flat(program: &str, alias: &str, bytes: &[u8], own: Own<'_>) -> Result<Vec<u8>, String> {
    let elf = Elf::read(bytes).ok_or_else(|| {
        format!("the image of {program}, built by `cargo {alias}`, is no ELF file of the machine's")
    })?;
    let carried = Lengths::carried(|name| elf.symbol(name)).ok_or_else(|| {
        format!("the image of {program}, built by `cargo {alias}`, carries no lengths of a clock")
    })?;
    if carried != own.lengths {
        return Err(format!(
            "the image of {program}, built by `cargo {alias}`, holds a clock of lengths \
             {carried:?}, and this build of boot's clock, for {}, is of lengths {:?}: the \
             image's clock is not boot's",
            asked(own.set),
            own.lengths,
        ));
    }
    let (first, last) = elf
        .loaded()
        .ok_or_else(|| format!("the image of {program} loads nothing"))?;
    let length = last
        .checked_sub(first)
        .and_then(|length| usize::try_from(length).ok())
        .ok_or_else(|| format!("the image of {program}'s loaded sections end before they begin"))?;
    let mut flat = vec![0; length];
    elf.lay(&mut flat)
        .ok_or_else(|| format!("the image of {program}'s sections do not lie in its file"))?;
    Ok(flat)
}
