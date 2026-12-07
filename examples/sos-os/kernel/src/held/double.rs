//! The tests' double of the images as they lie: fifteen images of bytes of their own, each as
//! long as its domain's code pages, lent whole as boot lends its pages, and the numbers a
//! build would work out from them. Built for the tests alone.

extern crate alloc;

use super::{number, Lent};
use crate::images::{Image, IMAGES};
use alloc::vec::Vec;

/// Ten images, by their number in the link, each its pages' bytes.
pub(crate) struct Images {
    /// Each image's bytes, in the order of `images::LAID`.
    pub(crate) bytes: Vec<Vec<u8>>,
}

impl Images {
    /// Every image laid, each with bytes of its own: a program's or a kernel's file, and
    /// zeros to the end of its pages.
    pub(crate) fn laid() -> Images {
        let bytes = Image::all()
            .into_iter()
            .map(|image| {
                let image = image.unwrap();
                let length = image.end - image.at;
                let file = length / 3 + image.number * 8;
                (0..length)
                    .map(|at| {
                        if at < file {
                            u8::try_from((at * 7 + image.number * 13) % 251).unwrap() | 1
                        } else {
                            0
                        }
                    })
                    .collect()
            })
            .collect();
        Images { bytes }
    }

    /// What a build would work out from the images as they are now: the number of each.
    pub(crate) fn numbers(&self) -> [u64; IMAGES] {
        let mut numbers = [0; IMAGES];
        for (into, bytes) in numbers.iter_mut().zip(&self.bytes) {
            *into = number::of(bytes);
        }
        numbers
    }
}

impl Lent for Images {
    fn with<R>(&self, image: &Image, work: impl FnOnce(&[u8]) -> R) -> Option<R> {
        self.bytes.get(image.number).map(|bytes| work(bytes))
    }
}
