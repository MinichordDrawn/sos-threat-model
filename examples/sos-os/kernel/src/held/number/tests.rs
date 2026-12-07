//! Tests of the number of an image: over every byte of small images, every value each can
//! take, and their counts.

extern crate alloc;

use super::*;
use alloc::vec::Vec;

/// A small image whose bytes are not all alike: 21 bytes, two whole words and five past them.
fn small() -> Vec<u8> {
    (0..21u8)
        .map(|at| at.wrapping_mul(37).wrapping_add(11))
        .collect()
}

#[test]
fn every_byte_of_a_small_image_changed_to_every_other_value_changes_its_number() {
    for image in [small(), alloc::vec![0; 24], alloc::vec![0xFF; 17]] {
        let number = of(&image);
        for at in 0..image.len() {
            for value in 0..=u8::MAX {
                if value == image[at] {
                    continue;
                }
                let mut changed = image.clone();
                changed[at] = value;
                assert_ne!(of(&changed), number, "byte {at} made {value:#x}");
            }
        }
    }
}

#[test]
fn the_same_bytes_give_the_same_number() {
    assert_eq!(of(&small()), of(&small()));
    assert_eq!(of(&[]), of(&[]));
}

#[test]
fn zeros_after_an_image_change_its_number_by_their_count() {
    let image = small();
    for zeros in 1..=16 {
        let longer: Vec<u8> = image
            .iter()
            .copied()
            .chain(core::iter::repeat_n(0, zeros))
            .collect();
        assert_ne!(of(&longer), of(&image), "{zeros} zeros");
    }
    assert_ne!(of(&[]), of(&[0]));
    assert_ne!(of(&[0; 8]), of(&[0; 16]));
}

#[test]
fn two_bytes_swapped_change_its_number() {
    let image = small();
    let mut swapped = image.clone();
    swapped.swap(0, 8);
    assert_ne!(of(&swapped), of(&image));
}
