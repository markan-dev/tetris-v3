use crate::features::bitmap::digits::DigitBitmaps;
use crate::{ColorId, bitmap};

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
