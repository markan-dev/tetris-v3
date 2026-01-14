use crate::math::Vec2;
use crate::ui::bitmap::Bitmap;

#[derive(Debug, Clone)]
pub struct PositionedBitmap<const X: usize, const Y: usize = X> {
    pub bitmap: Bitmap<X, Y>,
    pub position: Vec2,
}

impl<const X: usize, const Y: usize> PositionedBitmap<X, Y> {
    pub const EMPTY: Self = Self::new(Bitmap::EMPTY, Vec2::ZERO);

    #[must_use]
    pub const fn new(bitmap: Bitmap<X, Y>, position: Vec2) -> Self {
        Self { bitmap, position }
    }
}
