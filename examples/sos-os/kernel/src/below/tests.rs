//! The page below boot's stack, laid and held, over a page of the host's memory.

use super::*;

/// The page below boot's stack in the tests: a page of the host's memory, which can be made
/// one that cannot be read.
pub(crate) struct Memory {
    /// Its bytes.
    pub(crate) bytes: [u8; PAGE_LEN],
    /// Whether a read can be made of it.
    pub(crate) readable: bool,
}

impl Memory {
    /// A page that holds `byte` at every place.
    pub(crate) fn of(byte: u8) -> Memory {
        Memory {
            bytes: [byte; PAGE_LEN],
            readable: true,
        }
    }
}

impl Below for Memory {
    fn put(&mut self, at: usize, byte: u8) {
        if let Some(place) = self.bytes.get_mut(at) {
            *place = byte;
        }
    }

    fn get(&self, at: usize) -> Option<u8> {
        if self.readable {
            self.bytes.get(at).copied()
        } else {
            None
        }
    }
}

#[test]
fn laying_writes_the_pattern_to_every_byte_whatever_the_page_held() {
    for before in [0, 0xFF, PATTERN ^ 1] {
        let mut page = Memory::of(before);
        lay(&mut page);
        assert!(
            page.bytes.iter().all(|byte| *byte == PATTERN),
            "{before:#x}"
        );
    }
}

#[test]
fn a_laid_page_is_held() {
    let mut page = Memory::of(0);
    lay(&mut page);
    assert!(held(&page).is_ok());
}

#[test]
fn one_byte_other_than_the_pattern_at_any_place_is_found_where_it_is_and_as_it_is() {
    for at in 0..PAGE_LEN {
        for value in [0, 0xFF, PATTERN ^ 0x80, PATTERN ^ 1] {
            let mut page = Memory::of(0);
            lay(&mut page);
            page.bytes[at] = value;
            let found = match held(&page) {
                Err(Why::StackPastItsPages { at, found }) => Some((at, found)),
                _ => None,
            };
            assert_eq!(found, Some((at, Some(value))), "{at} {value:#x}");
        }
    }
}

#[test]
fn of_two_bytes_written_over_the_first_is_found() {
    let mut page = Memory::of(0);
    lay(&mut page);
    page.bytes[100] = 0;
    page.bytes[4000] = 0;
    assert!(matches!(
        held(&page),
        Err(Why::StackPastItsPages {
            at: 100,
            found: Some(0)
        })
    ));
}

#[test]
fn a_page_never_laid_or_that_cannot_be_read_is_not_held() {
    let page = Memory::of(0);
    assert!(matches!(
        held(&page),
        Err(Why::StackPastItsPages {
            at: 0,
            found: Some(0)
        })
    ));
    let mut unread = Memory::of(0);
    lay(&mut unread);
    unread.readable = false;
    assert!(matches!(
        held(&unread),
        Err(Why::StackPastItsPages { at: 0, found: None })
    ));
}
