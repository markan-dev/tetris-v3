use crate::app::ui::ColorId;
use crate::bitmap;
use crate::features::bitmap::digits::DigitBitmaps;

pub const DIGITS_3_5: DigitBitmaps<3, 5> = DigitBitmaps::new(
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
