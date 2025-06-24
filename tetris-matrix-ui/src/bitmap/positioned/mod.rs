use tetris_engine::Vec2I;

use crate::bitmap::Bitmap;

pub struct PositionedBitmap<const X: usize, const Y: usize = X> {
    pub bitmap: Bitmap<X, Y>,
    pub position: Vec2I,
}

impl<const X: usize, const Y: usize> PositionedBitmap<X, Y> {
    #[must_use]
    pub const fn new(bitmap: Bitmap<X, Y>, position: Vec2I) -> Self {
        Self { bitmap, position }
    }
}
