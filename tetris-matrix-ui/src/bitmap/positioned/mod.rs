use tetris_core::Vec2I;
use tetris_core::ui::ColorId;

use crate::bitmap::Bitmap;

pub struct PositionedBitmap<const X: usize, const Y: usize> {
    pub buf: [[Option<ColorId>; X]; Y],
    pub position: Vec2I,
}

impl<const X: usize, const Y: usize> Default for PositionedBitmap<X, Y> {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl<const X: usize, const Y: usize> PositionedBitmap<X, Y> {
    pub const EMPTY: Self = Self::new(Bitmap::EMPTY, Vec2I::ZERO);

    #[must_use]
    pub const fn new(Bitmap { buf }: Bitmap<X, Y>, position: Vec2I) -> Self {
        Self { buf, position }
    }
}
