use crate::matrix_ui::bitmap::Glyph;

pub const trait Font<const X: usize, const Y: usize> {
    #[must_use]
    fn get(&self, c: char) -> Option<Glyph<X, Y>>;
}
