use crate::app::ui::ColorId;
use crate::features::bitmap::font::Font;

#[derive(Clone, Debug)]
pub struct FontStyle<
    'a,
    const CHAR_X: usize,
    const CHAR_Y: usize,
    const N: usize,
> {
    pub font: &'a Font<CHAR_X, CHAR_Y, N>,
    pub letter_spacing: usize,
    pub color: ColorId,
}
