//! The tests of a kernel read whole: by the words of its image, as boot's build hands them
//! from the built file, and where it lies in the pages, as boot reads it. The first code
//! pages are those the build laid, H1's kept by `built`'s tests and the others written here
//! as the words in which they differ from H1's; every place and every finding is written out
//! here, not taken from the code under test.

extern crate alloc;

use super::*;
use crate::built::tests::kept;
use crate::harts::CARRIERS;
use crate::held::double::Images;
use crate::past::{By, Forbidden, Kind};
use alloc::vec;
use alloc::vec::Vec;
use sos_pages::fake::Fake;

/// How many bytes a kernel's instructions are, written out: 112 pages.
const RUN: usize = 0x7_0000;

/// How many bytes a kernel's code pages are, written out: 128 pages.
const CODE: usize = 0x8_0000;

/// The numbers of `hart`'s kernel.
fn handed(hart: Hart) -> Handed {
    Handed::of(&CARRIERS, hart).unwrap()
}

/// H1's kernel as laid: its kept first code page, `fill` in every byte past it, and `words`
/// laid over it, each four bytes at its place, low byte first.
fn image(fill: u8, words: &[(usize, u32)]) -> Vec<u8> {
    let mut bytes = kept().to_vec();
    bytes.resize(CODE, fill);
    for (at, word) in words {
        bytes[*at..at + 4].copy_from_slice(&word.to_le_bytes());
    }
    bytes
}

/// What [`kernel`] finds of `bytes`, handed word by word, each read, with `hart`'s numbers.
fn read_as(bytes: &[u8], hart: Hart) -> Result<(), Wrong<()>> {
    let words = bytes
        .as_chunks::<8>()
        .0
        .iter()
        .map(|chunk| Ok::<[u8; 8], ()>(*chunk));
    kernel(words, &handed(hart), Hypervisor::Present)
}

#[test]
fn h1_s_kernel_with_nothing_past_its_page_that_changes_the_machine_is_as_designed() {
    assert_eq!(read_as(&image(0, &[]), Hart::H1), Ok(()));
    // Ordinary code past the page: `nop`s, every one.
    assert_eq!(
        read_as(
            &image(
                0,
                &(0x1000..RUN)
                    .step_by(4)
                    .map(|at| (at, 0x13))
                    .collect::<Vec<_>>()
            ),
            Hart::H1
        ),
        Ok(())
    );
}

#[test]
fn a_byte_of_the_first_code_page_changed_is_found_by_the_reader() {
    // The timer's extension: the high byte of its `addi a7, a7`. H1's kernel holds a stop
    // where the line's extension was, so the timer's is the first number at its place.
    let mut bytes = image(0, &[]);
    bytes[0x7C7] ^= 0x01;
    assert!(
        matches!(read_as(&bytes, Hart::H1), Err(Wrong::Page(unlike)) if unlike.at == 0x7C0),
        "{:?}",
        read_as(&bytes, Hart::H1)
    );
    // Read with another hart's numbers, H1's page is found at the first number that differs,
    // act 3's.
    assert!(matches!(
        read_as(&image(0, &[]), Hart::H2),
        Err(Wrong::Page(unlike)) if unlike.at == 0x24
    ));
}

#[test]
fn an_instruction_past_the_page_that_changes_the_machine_is_found_by_the_look() {
    for (at, kind, word) in [
        (0x1000, Kind::Write, 0x1040_1073_u32), // csrw sie, zero
        (0x2000, Kind::Call, 0x0000_0073),      // ecall
        (0x3002, Kind::Return, 0x1020_0073),    // sret, two bytes into a word
        (0x5_FFFC, Kind::Forget, 0x1200_0073),  // sfence.vma, the run's last instruction
    ] {
        assert_eq!(
            read_as(&image(0, &[(at, word)]), Hart::H1),
            Err(Wrong::Run(Past::Found(Forbidden {
                at,
                by: By::Instructions,
                kind,
                word
            }))),
            "{at:#x}"
        );
    }
}

#[test]
fn where_no_instruction_begins_the_look_at_every_second_byte_is_made_too() {
    // Inside `addi zero, t1, ...` at 0x2000, two bytes on: `csrrci s0, 0xa83, 10`, as the
    // optimised kernels hold, passes; `ecall` and `csrw stvec, t0` are found.
    for (word, found) in [
        (0xA835_7473_u32, None),
        (0x0000_0073, Some(Kind::Call)),
        (0x1052_9073, Some(Kind::Write)),
    ] {
        let bytes = image(0, &[(0x2000, (word << 16) | 0x13), (0x2004, word >> 16)]);
        assert_eq!(
            read_as(&bytes, Hart::H1),
            match found {
                None => Ok(()),
                Some(kind) => Err(Wrong::Run(Past::Found(Forbidden {
                    at: 0x2002,
                    by: By::Halves,
                    kind,
                    word
                }))),
            },
            "{word:#010x}"
        );
    }
}

#[test]
fn the_read_only_data_past_the_instructions_is_not_looked_at() {
    for at in [RUN, RUN + 4, CODE - 4] {
        assert_eq!(
            read_as(&image(0, &[(at, 0x0000_0073)]), Hart::H1),
            Ok(()),
            "{at:#x}"
        );
    }
}

#[test]
fn a_kernel_handed_short_or_with_a_word_not_read_is_found_where_it_was() {
    let bytes = image(0, &[]);
    assert_eq!(
        read_as(&bytes[..0x320], Hart::H1),
        Err(Wrong::Run(Past::Short { at: 0x320 }))
    );
    assert_eq!(
        read_as(&bytes[..RUN - 8], Hart::H1),
        Err(Wrong::Run(Past::Short { at: RUN - 8 }))
    );
    let refused = kernel(
        bytes
            .as_chunks::<8>()
            .0
            .iter()
            .enumerate()
            .map(|(k, chunk)| if k == 0x30 { Err('r') } else { Ok(*chunk) }),
        &handed(Hart::H1),
        Hypervisor::Present,
    );
    assert_eq!(
        refused,
        Err(Wrong::Run(Past::Unread {
            at: 0x180,
            why: 'r'
        }))
    );
}

/// The words in which each hart's kernel's first code page, as the build laid it, differs from
/// H1's kept page, each four bytes at its place: written out from the four built files of
/// `records/briefs/133`, both builds alike. Acts 3 and 6, the word that says the number and
/// its complement, act 6's place, act 5's and act 7's table word and each entry's, each
/// table word's `addi`, since each kernel's table lies at pages of its own in block 0, and
/// the four tables' words share their `lui`; and in H0's alone, the device's hart's, the
/// call that writes a line, at 0x780, the call that ends the run, at 0x800, and the call
/// that reads what was typed, at 0x880, where the others hold a stop (`records/briefs/101`,
/// decided 2; `records/briefs/113`). Act 6's place is built in H0's, H1's and
/// H3's by `lui`, `addi` and `slli`, and in H2's by `lui`, `slli` and `addi`, since the
/// program's pages moved every hart's block (`records/briefs/133`): the assembler's choice
/// for each number, which the reader holds by its value.
fn differs_from_h1(hart: Hart) -> Vec<(usize, u32)> {
    match hart {
        Hart::H0 => vec![
            (0x024, 0x0000_0293),
            (0x038, 0xA9D2_8293),
            (0x0B0, 0x0000_0000),
            (0x0B8, 0xFFFF_FFFF),
            (0x0C0, 0x0000_0293),
            (0x0D8, 0x0141_9337),
            (0x0DC, 0x6E13_0313),
            (0x100, 0xA9D3_0313),
            (0x218, 0xA9D2_8293),
            (0x418, 0xA9D2_8293),
            (0x518, 0xA9D2_8293),
            (0x780, 0x4442_48B7),
            (0x784, 0x34E8_8893),
            (0x788, 0x0000_0813),
            (0x78C, 0x0000_0613),
            (0x790, 0x0000_0073),
            (0x794, 0x0000_8067),
            (0x800, 0x5352_58B7),
            (0x804, 0x3548_8893),
            (0x808, 0x0000_0813),
            (0x80C, 0x0000_0513),
            (0x810, 0x0000_0593),
            (0x814, 0x0000_0073),
            (0x818, 0x0000_8067),
            (0x880, 0x4442_48B7),
            (0x884, 0x34E8_8893),
            (0x888, 0x0010_0813),
            (0x88C, 0x0000_0613),
            (0x890, 0x0000_0073),
            (0x894, 0x0000_8067),
        ],
        Hart::H1 => vec![],
        Hart::H2 => vec![
            (0x024, 0x0020_0293),
            (0x038, 0xA512_8293),
            (0x0B0, 0x0000_0002),
            (0x0B8, 0xFFFF_FFFD),
            (0x0C0, 0x0020_0293),
            (0x0D8, 0x151D_5337),
            (0x0DC, 0x0033_1313),
            (0x0E0, 0x0803_0313),
            (0x100, 0xA513_0313),
            (0x218, 0xA512_8293),
            (0x418, 0xA512_8293),
            (0x518, 0xA512_8293),
        ],
        Hart::H3 => vec![
            (0x024, 0x0030_0293),
            (0x038, 0xA2B2_8293),
            (0x0B0, 0x0000_0003),
            (0x0B8, 0xFFFF_FFFC),
            (0x0C0, 0x0030_0293),
            (0x0D8, 0x015A_0337),
            (0x0DC, 0xAA13_0313),
            (0x100, 0xA2B3_0313),
            (0x218, 0xA2B2_8293),
            (0x418, 0xA2B2_8293),
            (0x518, 0xA2B2_8293),
        ],
    }
}

/// The first run of `hart`'s kernel's code pages, its instructions, as laid: the first code
/// page of the kernel `page_of` names, as built, zeros past it, and `words` laid over it.
fn laid(page_of: Hart, words: &[(usize, u32)]) -> Vec<u8> {
    let mut bytes = image(0, &differs_from_h1(page_of));
    bytes.truncate(RUN);
    for (at, word) in words {
        bytes[*at..at + 4].copy_from_slice(&word.to_le_bytes());
    }
    bytes
}

/// The images as they lie, lent whole, with each hart's kernel's code pages laid: the first
/// run the page of the kernel `page_of` names with `change`'s words over it, and zeros to the
/// end of its 128 pages; and the value of boot's steps to the copy of the references, each
/// handed what the one before gives, over memory of their own.
fn copied(
    page_of: impl Fn(Hart) -> Hart,
    change: impl Fn(Hart) -> Vec<(usize, u32)>,
) -> (Images, Referenced) {
    let mut images = Images::laid();
    for hart in Hart::ALL {
        let image = Image::of(Domain::HartKernel(hart)).unwrap();
        let mut bytes = laid(page_of(hart), &change(hart));
        bytes.resize(CODE, 0);
        images.bytes[image.number] = bytes;
    }
    let mut pages = Fake::filled(0);
    let clear = crate::description::where_1280_mib_puts_it().unwrap();
    let filled = crate::boot::fill(&mut pages, clear).unwrap();
    let built = crate::table::build(&mut pages, filled).unwrap();
    let referenced = crate::references::copy(&mut pages, crate::held::as_built(built)).unwrap();
    (images, referenced)
}

/// Boot's reading of the four kernels, over memory laid as [`copied`] lays it: nothing
/// where it gives its value, and otherwise the kernel it stops for and what was wrong, or
/// `None` for a stop that is not of a kernel.
fn read_laid(
    page_of: impl Fn(Hart) -> Hart,
    change: impl Fn(Hart) -> Vec<(usize, u32)>,
) -> Result<(), Option<(Hart, WrongAsLaid)>> {
    let (images, referenced) = copied(page_of, change);
    match read(&images, &CARRIERS, Hypervisor::Present, referenced) {
        Ok(AsLaid(())) => Ok(()),
        Err(Why::KernelNotAsDesigned { hart, wrong }) => Err(Some((hart, wrong))),
        Err(_) => Err(None),
    }
}

/// Images that lend nothing.
struct Nowhere;

impl Lent for Nowhere {
    fn with<R>(&self, _: &Image, _: impl FnOnce(&[u8]) -> R) -> Option<R> {
        None
    }
}

/// The images, with the kernel of `short` lent cut where its instructions should go on.
struct Cut {
    images: Images,
    short: Hart,
}

impl Lent for Cut {
    fn with<R>(&self, image: &Image, work: impl FnOnce(&[u8]) -> R) -> Option<R> {
        let bytes = self.images.bytes.get(image.number)?;
        if image.domain == Domain::HartKernel(self.short) {
            Some(work(&bytes[..0x3000]))
        } else {
            Some(work(bytes))
        }
    }
}

#[test]
fn the_four_kernels_as_built_differ_from_h1_s_page_in_their_numbers_alone() {
    // Each hart's page, written out here, is the page as designed with its numbers.
    for hart in Hart::ALL {
        assert_eq!(read_as(&laid(hart, &[]), hart), Ok(()), "{hart:?}");
    }
}

#[test]
fn boot_s_reading_gives_its_value_only_where_all_four_kernels_are_as_designed_where_they_lie() {
    assert_eq!(read_laid(|hart| hart, |_| vec![]), Ok(()));
    for changed in Hart::ALL {
        // A byte of the zeros of its first code page: that kernel, at that byte.
        let found = read_laid(
            |hart| hart,
            |hart| {
                if hart == changed {
                    vec![(0xF00, 1)]
                } else {
                    vec![]
                }
            },
        );
        assert!(
            matches!(found, Err(Some((hart, Wrong::Page(unlike)))) if hart == changed && unlike.at == 0xF00),
            "{changed:?}: {found:?}"
        );
        // `csrw sie, t0` past the page, where an instruction begins.
        let found = read_laid(
            |hart| hart,
            |hart| {
                if hart == changed {
                    vec![(0x2000, 0x1042_9073)]
                } else {
                    vec![]
                }
            },
        );
        assert_eq!(
            found,
            Err(Some((
                changed,
                Wrong::Run(Past::Found(Forbidden {
                    at: 0x2000,
                    by: By::Instructions,
                    kind: Kind::Write,
                    word: 0x1042_9073
                }))
            )))
        );
    }
}

#[test]
fn boot_reads_each_kernel_with_the_numbers_of_the_hart_whose_pages_those_are_and_names_the_first() {
    // H2's page laid in H3's pages: H3's kernel is not as designed, at act 3, its number.
    let found = read_laid(
        |hart| if hart == Hart::H3 { Hart::H2 } else { hart },
        |_| vec![],
    );
    assert!(
        matches!(found, Err(Some((Hart::H3, Wrong::Page(unlike)))) if unlike.at == 0x24),
        "{found:?}"
    );
    // H1's and H3's both changed: H1, the first read, is named.
    let found = read_laid(
        |hart| hart,
        |hart| match hart {
            Hart::H1 | Hart::H3 => vec![(0x2000, 0x0000_0073)],
            _ => vec![],
        },
    );
    assert!(matches!(found, Err(Some((Hart::H1, _)))), "{found:?}");
}

#[test]
fn a_kernel_lent_short_is_found_where_its_instructions_end() {
    let (images, referenced) = copied(|hart| hart, |_| vec![]);
    let cut = Cut {
        images,
        short: Hart::H2,
    };
    let found = match read(&cut, &CARRIERS, Hypervisor::Present, referenced) {
        Err(Why::KernelNotAsDesigned { hart, wrong }) => Some((hart, wrong)),
        _ => None,
    };
    assert_eq!(
        found,
        Some((Hart::H2, Wrong::Run(Past::Short { at: 0x3000 })))
    );
}

#[test]
fn boot_reads_the_instructions_alone_and_not_the_read_only_data_past_them() {
    // Words a kernel may not hold where an instruction begins, past the run: in its read-only
    // data, which no table maps to run.
    let (mut images, referenced) = copied(|hart| hart, |_| vec![]);
    for hart in Hart::ALL {
        let image = Image::of(Domain::HartKernel(hart)).unwrap();
        images.bytes[image.number][RUN..RUN + 4].copy_from_slice(&0x0000_0073_u32.to_le_bytes());
    }
    assert!(read(&images, &CARRIERS, Hypervisor::Present, referenced).is_ok());
}

#[test]
fn a_kernel_boot_cannot_read_where_it_lies_stops_it_naming_the_first() {
    let (_, referenced) = copied(|hart| hart, |_| vec![]);
    let found = match read(&Nowhere, &CARRIERS, Hypervisor::Present, referenced) {
        Err(Why::KernelNotAsDesigned { hart, wrong }) => Some((hart, wrong)),
        _ => None,
    };
    assert_eq!(
        found,
        Some((
            Hart::H0,
            Wrong::Run(Past::Unread {
                at: 0,
                why: Unreadable::NoPlace
            })
        ))
    );
}
