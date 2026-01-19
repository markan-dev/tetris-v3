use core::ops::Index;

use crate::math::Vec2;

#[derive(Clone, PartialEq, Eq)]
pub struct Glyph<const X: usize, const Y: usize = X> {
    buf: [[bool; X]; Y],
}

impl<const X: usize, const Y: usize> Glyph<X, Y> {
    #[must_use]
    pub const fn new(buf: [[bool; X]; Y]) -> Self {
        Self { buf }
    }
}

impl<const X: usize, const Y: usize> const Index<Vec2> for Glyph<X, Y> {
    type Output = bool;

    fn index(&self, index: Vec2) -> &Self::Output {
        &self.buf[index]
    }
}
