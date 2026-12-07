//! Tests of boot's hold of every laid image: over the tests' double of the fifteen images, each
//! changed by a byte where a file lies, where its middle is and in its zeros, and over
//! numbers changed as boot holds them.

use super::double::Images;
use super::*;
use crate::boot::fill;
use crate::description::where_1280_mib_puts_it;
use crate::table::build;
use sos_pages::fake::Fake;

/// What building every page table gives, over memory of its own.
fn built() -> Built {
    let mut pages = Fake::filled(0);
    let filled = fill(&mut pages, where_1280_mib_puts_it().unwrap()).unwrap();
    build(&mut pages, filled).unwrap()
}

/// Images that lend nothing.
struct Nowhere;

impl Lent for Nowhere {
    fn with<R>(&self, _: &Image, _: impl FnOnce(&[u8]) -> R) -> Option<R> {
        None
    }
}

#[test]
fn every_image_as_its_build_laid_it_is_held() {
    let images = Images::laid();
    assert_eq!(
        hold(&images, &images.numbers(), built()).ok(),
        Some(Held(()))
    );
}

#[test]
fn a_byte_changed_in_any_image_where_its_file_lies_in_its_middle_or_in_its_zeros_stops_boot_naming_it_and_both_numbers(
) {
    let laid = Images::laid();
    let numbers = laid.numbers();
    for (k, image) in LAID.into_iter().enumerate() {
        let length = laid.bytes[k].len();
        for at in [0, length / 2, length - 1] {
            let mut changed = Images::laid();
            changed.bytes[k][at] ^= 0x40;
            let found = number::of(&changed.bytes[k]);
            assert_ne!(found, numbers[k]);
            assert_eq!(
                hold(&changed, &numbers, built()).err().map(Stop::of),
                Some(Stop::of(Why::ImageNotAsBuilt {
                    image,
                    built: numbers[k],
                    found: Some(found),
                })),
                "{image:?} at {at:#x}"
            );
        }
    }
}

#[test]
fn of_two_images_changed_the_first_laid_is_named() {
    let mut changed = Images::laid();
    let numbers = changed.numbers();
    changed.bytes[8][0x1000] ^= 1;
    changed.bytes[2][0x10] ^= 1;
    let named = match hold(&changed, &numbers, built()) {
        Err(Why::ImageNotAsBuilt { image, .. }) => Some(image),
        _ => None,
    };
    assert_eq!(named, Some(LAID[2]));
}

#[test]
fn a_number_of_boot_s_changed_stops_boot_naming_its_image() {
    let images = Images::laid();
    for k in 0..IMAGES {
        let mut numbers = images.numbers();
        let right = numbers[k];
        numbers[k] ^= 1 << 40;
        assert_eq!(
            hold(&images, &numbers, built()).err().map(Stop::of),
            Some(Stop::of(Why::ImageNotAsBuilt {
                image: LAID[k],
                built: numbers[k],
                found: Some(right),
            }))
        );
    }
}

#[test]
fn images_that_cannot_be_lent_stop_boot_at_the_first() {
    let numbers = Images::laid().numbers();
    assert_eq!(
        hold(&Nowhere, &numbers, built()).err().map(Stop::of),
        Some(Stop::of(Why::ImageNotAsBuilt {
            image: LAID[0],
            built: numbers[0],
            found: None,
        }))
    );
}

#[test]
fn every_image_is_lent_as_long_as_its_domain_s_code_pages() {
    let images = Images::laid();
    for image in Image::all() {
        let image = image.unwrap();
        assert_eq!(images.with(&image, <[u8]>::len), Some(image.end - image.at));
    }
    assert_eq!(images.bytes[0].len(), 16 * 4096);
    assert_eq!(images.bytes[10].len(), 16 * 4096);
    assert_eq!(images.bytes[11].len(), 128 * 4096);
}

/// A stop of the hold, compared by its parts: `Why` is not compared as a whole.
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    /// The image named, the build's number, and the one found.
    Image(Laid, u64, Option<u64>),
    /// Any other.
    Other,
}

impl Stop {
    fn of(why: Why) -> Stop {
        match why {
            Why::ImageNotAsBuilt {
                image,
                built,
                found,
            } => Stop::Image(image, built, found),
            _ => Stop::Other,
        }
    }
}
