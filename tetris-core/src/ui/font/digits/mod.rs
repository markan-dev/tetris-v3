mod digits_3_5;

use core::ops::Index;

pub use digits_3_5::*;

use crate::constants::DIGIT_C;
use crate::range_for;
use crate::ui::ColorId;
use crate::ui::bitmap::Bitmap;
use crate::ui::bitmap::options::FillType;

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
}

impl<const X: usize, const Y: usize> Index<usize> for DigitBitmaps<X, Y> {
    type Output = Bitmap<X, Y>;

    fn index(&self, index: usize) -> &Self::Output {
        &self.bitmaps[index % DIGIT_C]
    }
}
