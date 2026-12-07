//! A built program's file, as the linker writes it for the machine: an ELF file of 64 bits,
//! little-endian, read as bytes. `records/briefs/103`, decided 4 and 5: every image that
//! holds a clock carries its lengths as symbols of its own, which boot's build reads in each
//! built image, and the tool beside the machine in boot's own file; and boot's build lays
//! each image as the bytes of its loaded sections, from the first, the places between them
//! zero, as the linker's flat file was laid before.
//!
//! [`Elf::read`] takes the file's bytes and refuses any that are not such a file, or whose
//! table of sections does not lie in them. [`Elf::symbol`] gives an absolute symbol's value,
//! by its name, where the file names it once; [`Elf::loaded`] where the loaded sections lie,
//! from the first to the end of the last; and [`Elf::lay`] lays their bytes in that span.
//! Each reads only what the file says, through `get`, so a file that lies about its own
//! numbers is refused rather than read past its end. Nothing here allocates.
//!
//! Everything here is generic over what holds the bytes, so none of it is compiled into the
//! library unless a program reads a file: the kernels read none, and their code is laid out
//! as it was without this module, byte for byte (`records/briefs/103`, decided 2). A module
//! of code compiled here moves the kernels' functions.

/// The bytes that begin every ELF file.
const MAGIC: [u8; 4] = [0x7F, b'E', b'L', b'F'];

/// Where the file says it is of 64 bits: its fifth byte, 2.
const CLASS_64: (usize, u8) = (4, 2);

/// Where the file says it is little-endian: its sixth byte, 1.
const LITTLE: (usize, u8) = (5, 1);

/// How long a section's header is, in a file of 64 bits.
const SECTION_LEN: usize = 64;

/// How long a symbol's entry is, in a file of 64 bits.
const SYMBOL_LEN: usize = 24;

/// A section's kind: the table of symbols.
const SYMBOLS: u32 = 2;

/// A section's kind: one with no bytes in the file, laid as zeros.
const NO_BITS: u32 = 8;

/// A section's flag: it is loaded.
const LOADED: u64 = 2;

/// A symbol's section number that says it is absolute: a number, in no section.
const ABSOLUTE: u16 = 0xFFF1;

/// A symbol's binding, the top half of its information byte, that says it is global.
const GLOBAL: u8 = 1;

/// A built program's file, read: its bytes, held by `B`, and where its table of sections
/// lies in them.
#[derive(Clone, Copy, Debug)]
pub struct Elf<B> {
    /// The file's bytes.
    bytes: B,
    /// Where the table of sections begins in them.
    sections_at: usize,
    /// How many sections the table holds.
    sections: usize,
}

/// One section's header, as much of it as is read here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Section {
    /// Its kind.
    kind: u32,
    /// Its flags.
    flags: u64,
    /// The address it is loaded at.
    address: u64,
    /// Where its bytes begin in the file.
    offset: u64,
    /// How many bytes it holds.
    size: u64,
    /// The section this one names: for a table of symbols, the table of their names.
    link: u32,
}

impl<B: AsRef<[u8]>> Elf<B> {
    /// The file `bytes`, if they are an ELF file of 64 bits, little-endian, whose table of
    /// sections lies wholly in them, each of the length a file of 64 bits gives; or `None`.
    pub fn read(bytes: B) -> Option<Elf<B>> {
        let file = bytes.as_ref();
        if file.get(..4)? != MAGIC
            || *file.get(CLASS_64.0)? != CLASS_64.1
            || *file.get(LITTLE.0)? != LITTLE.1
        {
            return None;
        }
        let sections_at = usize::try_from(u64::from_le_bytes(word(file, 0x28)?)).ok()?;
        let length = usize::from(u16::from_le_bytes(word(file, 0x3A)?));
        let sections = usize::from(u16::from_le_bytes(word(file, 0x3C)?));
        if length != SECTION_LEN {
            return None;
        }
        let end = sections
            .checked_mul(SECTION_LEN)?
            .checked_add(sections_at)?;
        file.get(sections_at..end)?;
        Some(Elf {
            bytes,
            sections_at,
            sections,
        })
    }

    /// The section numbered `number`, or `None` past the last.
    fn section(&self, number: usize) -> Option<Section> {
        if number >= self.sections {
            return None;
        }
        let at = number
            .checked_mul(SECTION_LEN)?
            .checked_add(self.sections_at)?;
        let header = self.bytes.as_ref().get(at..at.checked_add(SECTION_LEN)?)?;
        Some(Section {
            kind: u32::from_le_bytes(word(header, 4)?),
            flags: u64::from_le_bytes(word(header, 8)?),
            address: u64::from_le_bytes(word(header, 16)?),
            offset: u64::from_le_bytes(word(header, 24)?),
            size: u64::from_le_bytes(word(header, 32)?),
            link: u32::from_le_bytes(word(header, 40)?),
        })
    }

    /// The bytes of `section` in the file, or `None` where they do not lie in it.
    fn bytes_of(&self, section: Section) -> Option<&[u8]> {
        let start = usize::try_from(section.offset).ok()?;
        let end = start.checked_add(usize::try_from(section.size).ok()?)?;
        self.bytes.as_ref().get(start..end)
    }

    /// The value of the absolute global symbol `name`, where the file's tables of symbols
    /// name it once, as such a symbol, and the name and the table lie in the file; `None`
    /// where they name it never, more than once, or as any other kind of symbol, so no two
    /// values are ever chosen between.
    pub fn symbol(&self, name: &str) -> Option<u64> {
        let mut found = None;
        let mut named = 0_usize;
        for number in 0..self.sections {
            let table = self.section(number)?;
            if table.kind != SYMBOLS {
                continue;
            }
            let names = self.bytes_of(self.section(usize::try_from(table.link).ok()?)?)?;
            for entry in self.bytes_of(table)?.chunks(SYMBOL_LEN) {
                let at = usize::try_from(u32::from_le_bytes(word(entry, 0)?)).ok()?;
                let tail = names.get(at..)?;
                let end = tail.iter().position(|byte| *byte == 0)?;
                if tail.get(..end)? != name.as_bytes() {
                    continue;
                }
                named = named.checked_add(1)?;
                let information = *entry.get(4)?;
                if information >> 4 == GLOBAL && u16::from_le_bytes(word(entry, 6)?) == ABSOLUTE {
                    found = Some(u64::from_le_bytes(word(entry, 8)?));
                }
            }
        }
        if named == 1 {
            found
        } else {
            None
        }
    }

    /// Each loaded section that holds bytes in the file, or `None` where a section's header
    /// does not lie in the file.
    fn each_loaded(&self) -> impl Iterator<Item = Option<Section>> + '_ {
        (0..self.sections)
            .map(|number| self.section(number))
            .filter(|section| {
                section.is_none_or(|section| {
                    section.flags & LOADED != 0 && section.kind != NO_BITS && section.size > 0
                })
            })
    }

    /// Where the loaded sections lie in the machine's memory: from the address of the first
    /// to the end of the last; `None` where there is none, or a header does not lie in the
    /// file, or an end passes the address's width.
    pub fn loaded(&self) -> Option<(u64, u64)> {
        let mut span: Option<(u64, u64)> = None;
        for section in self.each_loaded() {
            let section = section?;
            let end = section.address.checked_add(section.size)?;
            span = Some(match span {
                None => (section.address, end),
                Some((first, last)) => (first.min(section.address), last.max(end)),
            });
        }
        span
    }

    /// Lays the bytes of every loaded section into `into`, which stands for the span
    /// [`Elf::loaded`] gives, at its address past the span's start; the bytes between are
    /// left as they are. `None`, with `into` as far as it was laid, where the span is not
    /// `into`'s length, or a section's bytes do not lie in the file.
    pub fn lay(&self, into: &mut [u8]) -> Option<()> {
        let (first, last) = self.loaded()?;
        if usize::try_from(last.checked_sub(first)?).ok()? != into.len() {
            return None;
        }
        for section in self.each_loaded() {
            let section = section?;
            let bytes = self.bytes_of(section)?;
            let at = usize::try_from(section.address.checked_sub(first)?).ok()?;
            into.get_mut(at..at.checked_add(bytes.len())?)?
                .copy_from_slice(bytes);
        }
        Some(())
    }
}

/// The `N` bytes at `at` in `bytes`, a little-endian word's, or `None` past their end.
/// Generic in its width, so compiled only where a file is read.
fn word<const N: usize>(bytes: &[u8], at: usize) -> Option<[u8; N]> {
    bytes.get(at..at.checked_add(N)?)?.try_into().ok()
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
