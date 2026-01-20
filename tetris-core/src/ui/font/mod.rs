mod font_3_5;
mod font_5_7;

pub use font_3_5::*;
pub use font_5_7::*;

use crate::ui::bitmap::Bitmap;

pub const trait Font<const X: usize, const Y: usize> {
    const LETTER_SPACING: usize;

    fn get(&self, c: char) -> Option<Bitmap<X, Y>>;
    fn letter_spacing(&self) -> usize {
        Self::LETTER_SPACING
    }
}
