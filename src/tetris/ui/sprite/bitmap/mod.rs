use crate::core::utils::Translate;
use crate::core::{Vec2I, Vec2U};
use crate::ui::Rectangle;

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

    #[must_use]
    pub fn from_block(points: &[Vec2I], cube_size: u32) -> Self {
        let cube = Self::from(Vec2U::from(cube_size));
        let pixels = points
            .iter()
            .flat_map(|p| {
                let position = p.scaled(cube_size);
                cube.pixels.clone().translated(position)
            })
            .collect();
        Self::new(Vec2U::ZERO, pixels)
    }

    #[must_use]
    pub fn centered(self, rectangle: &Rectangle) -> Self {
        let position = Vec2I::from(Vec2U::new(
            (self.size.x - rectangle.size.x) / 2,
            (self.size.y - rectangle.size.y) / 2,
        )) + rectangle.position;
        Self::new(rectangle.size, self.pixels.translated(position))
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
