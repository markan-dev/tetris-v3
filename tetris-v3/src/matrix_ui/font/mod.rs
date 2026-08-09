mod font_3_5;
mod font_5_7;

pub use font_3_5::*;
pub use font_5_7::*;

use crate::matrix_ui::bitmap::Glyph;

pub const trait Font<const X: usize, const Y: usize> {
    #[must_use]
    fn get(&self, c: char) -> Option<Glyph<X, Y>>;
}
