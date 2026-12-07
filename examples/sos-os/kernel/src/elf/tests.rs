//! The tests of the reading of a built program's file: files made here, byte by byte, as
//! the linker lays an ELF file of 64 bits, with loaded sections, a section that is not
//! loaded, one of no bits, and a table of symbols; each read, and each spoilt in one way and
//! refused.

extern crate alloc;

use super::*;
use alloc::vec;
use alloc::vec::Vec;

/// A section to make: its name, kind, flags, address and bytes; a section of no bits lays
/// none in the file but says its size, `size`.
struct Made<'a> {
    name: &'a str,
    kind: u32,
    flags: u64,
    address: u64,
    bytes: &'a [u8],
    size: u64,
}

/// A symbol to make: its name, its binding, its section's number and its value.
struct Symbol<'a> {
    name: &'a str,
    binding: u8,
    section: u16,
    value: u64,
}

/// An ELF file of 64 bits, little-endian, for RISC-V: the header, then each section's
/// bytes, then a table of symbols and its names, then the names of the sections, then the
/// table of sections: the empty one first, `sections` in order, the symbols, their names,
/// and the sections' names.
fn file(sections: &[Made<'_>], symbols: &[Symbol<'_>]) -> Vec<u8> {
    let mut bytes = vec![0_u8; 64];
    bytes[..4].copy_from_slice(&MAGIC);
    bytes[4] = 2;
    bytes[5] = 1;
    bytes[6] = 1;
    bytes[16..18].copy_from_slice(&2_u16.to_le_bytes());
    bytes[18..20].copy_from_slice(&0xF3_u16.to_le_bytes());
    // The section headers' rows: name's place, kind, flags, address, offset, size, link.
    let mut rows = vec![(0_u32, 0_u32, 0_u64, 0_u64, 0_u64, 0_u64, 0_u32)];
    let mut section_names = vec![0_u8];
    let name = |names: &mut Vec<u8>, text: &str| {
        let at = u32::try_from(names.len()).unwrap();
        names.extend_from_slice(text.as_bytes());
        names.push(0);
        at
    };
    for made in sections {
        let at = name(&mut section_names, made.name);
        let offset = u64::try_from(bytes.len()).unwrap();
        bytes.extend_from_slice(made.bytes);
        rows.push((
            at,
            made.kind,
            made.flags,
            made.address,
            offset,
            made.size,
            0,
        ));
    }
    let strings_number = u32::try_from(rows.len() + 1).unwrap();
    let mut strings = vec![0_u8];
    let mut table = vec![0_u8; SYMBOL_LEN];
    for symbol in symbols {
        let at = name(&mut strings, symbol.name);
        table.extend_from_slice(&at.to_le_bytes());
        table.push(symbol.binding << 4);
        table.push(0);
        table.extend_from_slice(&symbol.section.to_le_bytes());
        table.extend_from_slice(&symbol.value.to_le_bytes());
        table.extend_from_slice(&0_u64.to_le_bytes());
    }
    let at = name(&mut section_names, ".symtab");
    let offset = u64::try_from(bytes.len()).unwrap();
    bytes.extend_from_slice(&table);
    let size = u64::try_from(table.len()).unwrap();
    rows.push((at, SYMBOLS, 0, 0, offset, size, strings_number));
    let at = name(&mut section_names, ".strtab");
    let offset = u64::try_from(bytes.len()).unwrap();
    bytes.extend_from_slice(&strings);
    rows.push((
        at,
        3,
        0,
        0,
        offset,
        u64::try_from(strings.len()).unwrap(),
        0,
    ));
    let at = name(&mut section_names, ".shstrtab");
    let offset = u64::try_from(bytes.len()).unwrap();
    let names_len = u64::try_from(section_names.len()).unwrap();
    bytes.extend_from_slice(&section_names);
    rows.push((at, 3, 0, 0, offset, names_len, 0));
    while !bytes.len().is_multiple_of(8) {
        bytes.push(0);
    }
    let table_at = u64::try_from(bytes.len()).unwrap();
    for (name, kind, flags, address, offset, size, link) in &rows {
        bytes.extend_from_slice(&name.to_le_bytes());
        bytes.extend_from_slice(&kind.to_le_bytes());
        bytes.extend_from_slice(&flags.to_le_bytes());
        bytes.extend_from_slice(&address.to_le_bytes());
        bytes.extend_from_slice(&offset.to_le_bytes());
        bytes.extend_from_slice(&size.to_le_bytes());
        bytes.extend_from_slice(&link.to_le_bytes());
        bytes.extend_from_slice(&[0; 4]);
        bytes.extend_from_slice(&[0; 16]);
    }
    bytes[0x28..0x30].copy_from_slice(&table_at.to_le_bytes());
    bytes[0x34..0x36].copy_from_slice(&64_u16.to_le_bytes());
    bytes[0x3A..0x3C].copy_from_slice(&64_u16.to_le_bytes());
    let count = u16::try_from(rows.len()).unwrap();
    bytes[0x3C..0x3E].copy_from_slice(&count.to_le_bytes());
    bytes[0x3E..0x40].copy_from_slice(&(count - 1).to_le_bytes());
    bytes
}

/// A section of bytes, loaded at `address`.
fn loaded<'a>(name: &'a str, address: u64, bytes: &'a [u8]) -> Made<'a> {
    Made {
        name,
        kind: 1,
        flags: LOADED,
        address,
        bytes,
        size: u64::try_from(bytes.len()).unwrap(),
    }
}

/// The code and read-only data of a program, apart, one not loaded, and one of no bits.
fn program() -> Vec<Made<'static>> {
    vec![
        loaded(".text", 0x1000, &[1, 2, 3, 4, 5, 6, 7, 8]),
        loaded(".rodata", 0x1010, &[9, 10, 11]),
        Made {
            name: ".comment",
            kind: 1,
            flags: 0,
            address: 0,
            bytes: b"not loaded",
            size: 10,
        },
        Made {
            name: ".bss",
            kind: NO_BITS,
            flags: LOADED | 1,
            address: 0x1013,
            bytes: &[],
            size: 0x100,
        },
    ]
}

/// An absolute global symbol.
fn absolute(name: &str, value: u64) -> Symbol<'_> {
    Symbol {
        name,
        binding: GLOBAL,
        section: ABSOLUTE,
        value,
    }
}

#[test]
fn an_absolute_global_symbol_named_once_gives_its_value() {
    let bytes = file(
        &program(),
        &[absolute("sos_clock_work", 310_000), absolute("other", 7)],
    );
    let elf = Elf::read(&bytes).unwrap();
    assert_eq!(elf.symbol("sos_clock_work"), Some(310_000));
    assert_eq!(elf.symbol("other"), Some(7));
    assert_eq!(elf.symbol("sos_clock_vote"), None);
    assert_eq!(elf.symbol("sos_clock_wor"), None);
    assert_eq!(elf.symbol(""), None);
}

/// A symbol's value is read whole, all its 64 bits, however wide it is: a length of a period
/// over about 2,450 seconds is wider than 32 (`records/briefs/110-handback.md`, break 16).
#[test]
fn a_symbol_s_value_wider_than_32_bits_is_read_whole() {
    let bytes = file(
        &program(),
        &[
            absolute("past_32_bits", 0x1_0000_0002),
            absolute("widest", u64::MAX),
        ],
    );
    let elf = Elf::read(&bytes).unwrap();
    assert_eq!(elf.symbol("past_32_bits"), Some(0x1_0000_0002));
    assert_eq!(elf.symbol("widest"), Some(u64::MAX));
}

/// A symbol named twice, or named as any other kind, gives no value: none is chosen.
#[test]
fn a_symbol_named_twice_or_as_another_kind_gives_none() {
    let twice = file(
        &program(),
        &[absolute("sos_clock_work", 1), absolute("sos_clock_work", 2)],
    );
    assert_eq!(Elf::read(&twice).unwrap().symbol("sos_clock_work"), None);
    let local = file(
        &program(),
        &[Symbol {
            binding: 0,
            ..absolute("sos_clock_work", 1)
        }],
    );
    assert_eq!(Elf::read(&local).unwrap().symbol("sos_clock_work"), None);
    let in_a_section = file(
        &program(),
        &[Symbol {
            section: 1,
            ..absolute("sos_clock_work", 1)
        }],
    );
    assert_eq!(
        Elf::read(&in_a_section).unwrap().symbol("sos_clock_work"),
        None
    );
}

/// The loaded sections lie from the first's address to the end of the last that holds
/// bytes, and are laid there, the place between them zero; a section not loaded, and one of
/// no bits, are not laid.
#[test]
fn the_loaded_sections_are_laid_from_the_first_the_places_between_zero() {
    let bytes = file(&program(), &[]);
    let elf = Elf::read(&bytes).unwrap();
    assert_eq!(elf.loaded(), Some((0x1000, 0x1013)));
    let mut into = vec![0xEE_u8; 0x13];
    into[8..0x10].fill(0);
    elf.lay(&mut into).unwrap();
    let mut want = vec![1, 2, 3, 4, 5, 6, 7, 8];
    want.extend_from_slice(&[0; 8]);
    want.extend_from_slice(&[9, 10, 11]);
    assert_eq!(into, want);
    let mut short = vec![0_u8; 0x12];
    assert_eq!(elf.lay(&mut short), None);
}

#[test]
fn a_file_with_no_loaded_section_lies_nowhere() {
    let bytes = file(&[], &[]);
    assert_eq!(Elf::read(&bytes).unwrap().loaded(), None);
}

/// A file that is not an ELF file of 64 bits, little-endian, or whose table of sections
/// does not lie in it, is refused; and one whose section's bytes do not lie in it is not
/// laid.
#[test]
fn a_file_of_another_kind_or_cut_short_is_refused() {
    let good = file(&program(), &[absolute("a", 1)]);
    assert!(Elf::read(&good).is_some());
    for (at, byte) in [(0, 0x7E), (4, 1), (5, 2)] {
        let mut bad = good.clone();
        bad[at] = byte;
        assert!(Elf::read(&bad).is_none(), "{at}");
    }
    assert!(Elf::read(&good[..good.len() - 1]).is_none());
    assert!(Elf::read(&good[..10]).is_none());
    assert!(Elf::read(&[0_u8; 0]).is_none());
    let mut wrong_length = good.clone();
    wrong_length[0x3A] = 40;
    assert!(Elf::read(&wrong_length).is_none());
    // The text's bytes said to lie past the file's end.
    let table_at = usize::try_from(u64::from_le_bytes(word(&good, 0x28).unwrap())).unwrap();
    let mut past = good.clone();
    let text_offset = table_at + SECTION_LEN + 24;
    past[text_offset..text_offset + 8].copy_from_slice(&u64::MAX.to_le_bytes());
    let elf = Elf::read(&past).unwrap();
    let mut into = vec![0_u8; 0x13];
    assert_eq!(elf.lay(&mut into), None);
}
