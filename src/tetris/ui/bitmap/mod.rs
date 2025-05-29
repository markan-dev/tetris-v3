use crate::core::{Vec2I, Vec2U};

#[derive(Default, Clone)]
pub struct Bitmap {
    pub size: Vec2U,
    pub pixels: Vec<Vec2I>,
}

impl Bitmap {
    #[must_use]
    pub const fn new(size: Vec2U, pixels: Vec<Vec2I>) -> Self {
        Self { size, pixels }
    }
}

impl From<Vec2U> for Bitmap {
    fn from(value: Vec2U) -> Self {
        let size = Vec2I::from(value);
        let pixels = (0..size.y)
            .flat_map(|y| (0..size.x).map(move |x| Vec2I::new(x, y)))
            .collect();
        Self::new(value, pixels)
    }
}

impl From<char> for Bitmap {
    fn from(value: char) -> Self {
        Self::default()
    }
}
