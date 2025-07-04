use crate::features::bitmap::Bitmap;
use crate::range_for;

#[derive(Debug, Clone)]
pub struct Font<const X: usize, const Y: usize, const N: usize> {
    letter_spacing: u8,
    bitmaps: [(char, Bitmap<X, Y>); N],
}

impl<const X: usize, const Y: usize, const N: usize> Font<X, Y, N> {
    #[must_use]
    pub const fn new(
        letter_spacing: u8,
        bitmaps: [(char, Bitmap<X, Y>); N],
    ) -> Self {
        Self {
            letter_spacing,
            bitmaps,
        }
    }

    #[must_use]
    pub const fn letter_spacing(&self) -> u8 {
        self.letter_spacing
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
