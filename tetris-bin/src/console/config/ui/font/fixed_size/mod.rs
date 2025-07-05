use tetris_backend::core::bitmap;
use tetris_backend::core::features::bitmap::font::{Font, FontMetrics};

pub const FIXED_SIZE_FONT: Font<3, 5, 5> = Font::new(
    FontMetrics {
        letter_spacing: 1,
        space_width: 1,
    },
    [
        (
            'L',
            bitmap!(
                [0 . .]
                [0 . .]
                [0 . .]
                [0 . .]
                [0 0 0]
            ),
        ),
        (
            'V',
            bitmap!(
                [0 . 0]
                [0 . 0]
                [0 . 0]
                [0 . 0]
                [. 0 .]
            ),
        ),
        (
            'S',
            bitmap!(
                [0 0 0]
                [0 . .]
                [0 0 0]
                [. . 0]
                [0 0 0]
            ),
        ),
        (
            'C',
            bitmap!(
                [0 0 0]
                [0 . .]
                [0 . .]
                [0 . .]
                [0 0 0]
            ),
        ),
        (
            'O',
            bitmap!(
                [0 0 0]
                [0 . 0]
                [0 . 0]
                [0 . 0]
                [0 0 0]
            ),
        ),
    ],
);
