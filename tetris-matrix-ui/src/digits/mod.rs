use tetris_core::arrayvec::ArrayVec;
use tetris_core::const_for::const_for;
use tetris_core::ui::ColorId;

use crate::bitmap::DigitBitmap;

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
            bitmaps[i] = bitmaps[i].colored(color_id).fill(ColorId::BLACK);
        });
        Self { bitmaps }
    }

    #[must_use]
    pub fn get<const N: usize>(
        &self,
        mut number: u64,
    ) -> ArrayVec<(usize, &DigitBitmap), N> {
        let digits = if number >= 10u64.pow(N as u32) {
            ArrayVec::from([&self.bitmaps[9]; N])
        } else {
            let mut digits = ArrayVec::new();
            for _ in 0..N {
                let digit = (number % 10) as usize;
                digits.push(&self.bitmaps[digit]);
                number /= 10;
                if number == 0 {
                    break;
                }
            }
            digits
        };
        digits
            .into_iter()
            .enumerate()
            .map(|(i, bitmap)| (N - 1 - i, bitmap))
            .collect()
    }
}
