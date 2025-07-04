use tetris_backend::core::bitmap;
use tetris_backend::core::features::bitmap::font::Font;

pub const FIXED_SIZE_FONT: Font<3, 5, 5> = Font::new(
    1,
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
