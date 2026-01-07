use crate::features::ui::bitmap::Bitmap;
use crate::math::Vec2I;

#[derive(Debug, Clone)]
pub struct PositionedBitmap<const X: usize, const Y: usize = X> {
    pub bitmap: Bitmap<X, Y>,
    pub position: Vec2I,
}

impl<const X: usize, const Y: usize> PositionedBitmap<X, Y> {
    pub const EMPTY: Self = Self::new(Bitmap::EMPTY, Vec2I::ZERO);

    #[must_use]
    pub const fn new(bitmap: Bitmap<X, Y>, position: Vec2I) -> Self {
        Self { bitmap, position }
    }
}
