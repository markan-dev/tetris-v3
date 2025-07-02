use crate::Vec2I;
use crate::const_for::const_for;
use crate::constants::DIGIT_COUNT;
use crate::features::bitmap::Bitmap;
use crate::ui::ColorId;

pub struct Digits<const X: usize, const Y: usize> {
    bitmaps: [Bitmap<X, Y>; DIGIT_COUNT],
}

impl<const X: usize, const Y: usize> Digits<X, Y> {
    #[must_use]
    pub const fn new(
        color_id: ColorId,
        mut bitmaps: [Bitmap<X, Y>; DIGIT_COUNT],
    ) -> Self {
        const_for!(i in 0..DIGIT_COUNT => {
            let colored_bitmap = &bitmaps[i].copy().colorize(color_id);
            bitmaps[i] = Bitmap::filled(ColorId::BLACK)
                .insert(Vec2I::ZERO, colored_bitmap);
        });
        Self { bitmaps }
    }

    #[must_use]
    pub const fn get(&self, digit: u8) -> &Bitmap<X, Y> {
        &self.bitmaps[digit as usize % DIGIT_COUNT]
    }
}
