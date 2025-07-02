use tetris_core::Vec2I;
use tetris_core::const_for::const_for;
use tetris_core::ui::ColorId;

use crate::bitmap_types::DigitBitmap;

pub struct Digits {
    bitmaps: [DigitBitmap; 10],
}

impl Digits {
    #[must_use]
    pub const fn new(
        color_id: ColorId,
        mut bitmaps: [DigitBitmap; 10],
    ) -> Self {
        const_for!(i in 0..10 => {
            let colored_bitmap = bitmaps[i].copy().colorize(color_id);
            bitmaps[i] = DigitBitmap::filled(ColorId::BLACK)
                .insert(&colored_bitmap, Vec2I::ZERO);
        });
        Self { bitmaps }
    }

    #[must_use]
    pub const fn get(&self, digit: u8) -> &DigitBitmap {
        &self.bitmaps[digit as usize % 10]
    }
}
