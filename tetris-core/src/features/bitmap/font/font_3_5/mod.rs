use crate::bitmap;
use crate::features::bitmap::font::Font;

pub static FONT_3_5: Font<3, 5, 5> = Font::new([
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
]);
