mod digits_3_5;

pub use digits_3_5::*;

use crate::constants::DIGIT_C;
use crate::features::ui::bitmap::Bitmap;
use crate::features::ui::bitmap::options::FillType;
use crate::range_for;
use crate::ui::ColorId;

#[derive(Debug, Clone)]
pub struct DigitBitmaps<const X: usize, const Y: usize> {
    bitmaps: [Bitmap<X, Y>; DIGIT_C],
}

impl<const X: usize, const Y: usize> DigitBitmaps<X, Y> {
    #[must_use]
    pub const fn new(
        color_id: ColorId,
        mut bitmaps: [Bitmap<X, Y>; DIGIT_C],
    ) -> Self {
        range_for!(i in 0..DIGIT_C => {
            bitmaps[i] = bitmaps[i]
                .cloned()
                .colored(color_id)
                .filled(FillType::Fill(ColorId::BLACK));
        });
        Self { bitmaps }
    }

    #[must_use]
    pub const fn get(&self, digit: u8) -> &Bitmap<X, Y> {
        &self.bitmaps[digit as usize % DIGIT_C]
    }
}
