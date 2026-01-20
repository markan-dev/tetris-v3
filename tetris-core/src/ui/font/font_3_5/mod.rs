use crate::bitmap;
use crate::ui::bitmap::Bitmap;
use crate::ui::font::Font;

pub struct Font3_5;

impl const Font<3, 5> for Font3_5 {
    const LETTER_SPACING: usize = 1;

    fn get(&self, c: char) -> Option<Bitmap<3, 5>> {
        Some(match c {
            'L' => bitmap!(
                [0 . .]
                [0 . .]
                [0 . .]
                [0 . .]
                [0 0 0]
            ),
            'V' => bitmap!(
                [0 . 0]
                [0 . 0]
                [0 . 0]
                [0 . 0]
                [. 0 .]
            ),
            'S' => bitmap!(
                [0 0 0]
                [0 . .]
                [0 0 0]
                [. . 0]
                [0 0 0]
            ),
            'C' => bitmap!(
                [0 0 0]
                [0 . .]
                [0 . .]
                [0 . .]
                [0 0 0]
            ),
            'O' => bitmap!(
                [0 0 0]
                [0 . 0]
                [0 . 0]
                [0 . 0]
                [0 0 0]
            ),
            _ => return None,
        })
    }
}
