mod font_3_5;
mod font_5_7;

pub use font_3_5::*;
pub use font_5_7::*;

use crate::const_for;
use crate::ui::bitmap::Glyph;

pub const trait Font<const X: usize, const Y: usize> {
    const LETTER_SPACING: usize;

    #[must_use]
    fn get(&self, c: char) -> Option<Glyph<X, Y>>;

    #[must_use]
    fn char_widths<const TEXT_L: usize>(
        &self,
        chars: &[char; TEXT_L],
    ) -> [usize; TEXT_L] {
        let mut widths = [0; _];
        const_for!(i in 0..TEXT_L => {
            let c = chars[i];
            widths[i] = match self.get(c) {
                Some(glyph) => {
                    let letter_width = glyph.content().size.width;
                    if i < TEXT_L - 1 {
                        letter_width + Self::LETTER_SPACING
                    } else {
                        letter_width
                    }
                }
                None => match c {
                    ' ' => X.saturating_sub(Self::LETTER_SPACING),
                    _ => 0,
                },
            }
        });

        widths
    }
}
