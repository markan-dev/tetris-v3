use crate::constants::DIGIT_COUNT;
use crate::features::bitmap::Bitmap;
use crate::features::bitmap::options::FillType;
use crate::range_for;
use crate::ui::ColorId;

#[derive(Debug, Clone)]
pub struct DigitBitmaps<const X: usize, const Y: usize> {
    bitmaps: [Bitmap<X, Y>; DIGIT_COUNT],
}

impl<const X: usize, const Y: usize> DigitBitmaps<X, Y> {
    #[must_use]
    pub const fn new(
        color_id: ColorId,
        mut bitmaps: [Bitmap<X, Y>; DIGIT_COUNT],
    ) -> Self {
        range_for!(i in 0..DIGIT_COUNT => {
            bitmaps[i].colorize(color_id);
            bitmaps[i].fill(FillType::Keep(ColorId::BLACK));
        });
        Self { bitmaps }
    }

    #[must_use]
    pub const fn get(&self, digit: u8) -> &Bitmap<X, Y> {
        &self.bitmaps[digit as usize % DIGIT_COUNT]
    }
}
