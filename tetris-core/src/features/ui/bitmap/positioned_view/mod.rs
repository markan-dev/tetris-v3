use crate::features::ui::bitmap::Bitmap;
use crate::math::Vec2I;

#[derive(Debug, Clone)]
pub struct PositionedBitmapView<'a, const X: usize, const Y: usize = X> {
    pub bitmap: &'a Bitmap<X, Y>,
    pub position: Vec2I,
}

impl<'a, const X: usize, const Y: usize> PositionedBitmapView<'a, X, Y> {
    #[must_use]
    pub const fn new(bitmap: &'a Bitmap<X, Y>, position: Vec2I) -> Self {
        Self { bitmap, position }
    }
}
