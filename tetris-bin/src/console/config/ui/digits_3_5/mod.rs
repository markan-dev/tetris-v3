use tetris_64x64_matrix_ui::constants::{UI_DIGIT_HEIGHT, UI_DIGIT_WIDTH};
use tetris_backend::core::bitmap;
use tetris_backend::core::features::bitmap::DigitBitmaps;
use tetris_backend::core::ui::ColorId;

pub const DIGITS_3_5: DigitBitmaps<UI_DIGIT_WIDTH, UI_DIGIT_HEIGHT> =
    DigitBitmaps::new(
        ColorId(3),
        [
            bitmap!(
                [0 0 0]
                [0 . 0]
                [0 . 0]
                [0 . 0]
                [0 0 0]
            ),
            bitmap!(
                [. . 0]
                [. . 0]
                [. . 0]
                [. . 0]
                [. . 0]
            ),
            bitmap!(
                [0 0 0]
                [. . 0]
                [0 0 0]
                [0 . .]
                [0 0 0]
            ),
            bitmap!(
                [0 0 0]
                [. . 0]
                [0 0 0]
                [. . 0]
                [0 0 0]
            ),
            bitmap!(
                [0 . 0]
                [0 . 0]
                [0 0 0]
                [. . 0]
                [. . 0]
            ),
            bitmap!(
                [0 0 0]
                [0 . .]
                [0 0 0]
                [. . 0]
                [0 0 0]
            ),
            bitmap!(
                [0 0 0]
                [0 . .]
                [0 0 0]
                [0 . 0]
                [0 0 0]
            ),
            bitmap!(
                [0 0 0]
                [. . 0]
                [. . 0]
                [. . 0]
                [. . 0]
            ),
            bitmap!(
                [0 0 0]
                [0 . 0]
                [0 0 0]
                [0 . 0]
                [0 0 0]
            ),
            bitmap!(
                [0 0 0]
                [0 . 0]
                [0 0 0]
                [. . 0]
                [0 0 0]
            ),
        ],
    );
