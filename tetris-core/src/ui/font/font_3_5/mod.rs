use crate::glyph;
use crate::ui::bitmap::Glyph;
use crate::ui::font::Font;

pub struct Font3_5;

const impl Font<3, 5> for Font3_5 {
    const LETTER_SPACING: usize = 1;

    fn get(&self, c: char) -> Option<Glyph<3, 5>> {
        Some(match c {
            'L' => glyph!(
                [0 . .]
                [0 . .]
                [0 . .]
                [0 . .]
                [0 0 0]
            ),
            'V' => glyph!(
                [0 . 0]
                [0 . 0]
                [0 . 0]
                [0 . 0]
                [. 0 .]
            ),
            'S' => glyph!(
                [0 0 0]
                [0 . .]
                [0 0 0]
                [. . 0]
                [0 0 0]
            ),
            'C' => glyph!(
                [0 0 0]
                [0 . .]
                [0 . .]
                [0 . .]
                [0 0 0]
            ),
            'O' => glyph!(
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
