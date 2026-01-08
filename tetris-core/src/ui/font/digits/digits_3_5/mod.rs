use crate::bitmap;
use crate::ui::ColorId;
use crate::ui::font::digits::DigitBitmaps;

pub static DIGITS_3_5: DigitBitmaps<3, 5> = DigitBitmaps::new(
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
