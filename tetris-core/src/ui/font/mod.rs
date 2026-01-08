mod font_style;

pub use font_style::*;

pub mod chars;
pub mod digits;

use crate::range_for;
use crate::ui::bitmap::Bitmap;

#[derive(Debug, Clone)]
pub struct Font<const X: usize, const Y: usize, const N: usize> {
    bitmaps: [(char, Bitmap<X, Y>); N],
}

impl<const X: usize, const Y: usize, const N: usize> Font<X, Y, N> {
    #[must_use]
    pub const fn new(bitmaps: [(char, Bitmap<X, Y>); N]) -> Self {
        Self { bitmaps }
    }

    #[must_use]
    pub const fn get(&self, key: char) -> Option<&Bitmap<X, Y>> {
        range_for!(i in 0..self.bitmaps.len() => {
            if key == self.bitmaps[i].0 {
                return Some(&self.bitmaps[i].1);
            }
        });
        None
    }
}
