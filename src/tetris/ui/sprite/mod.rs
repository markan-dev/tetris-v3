mod bitmap;
mod colored;
mod renderer;

pub use bitmap::*;
pub use colored::*;
pub use renderer::*;

use crate::core::utils::Translate;
use crate::core::{Vec2I, Vec2U};
use crate::ui::Rectangle;

#[derive(Default, Clone)]
pub struct Sprite {
    pub position: Vec2I,
    pub bitmap: Bitmap,
}

impl Sprite {
    #[must_use]
    pub const fn new(position: Vec2I, bitmap: Bitmap) -> Self {
        Self { position, bitmap }
    }

    #[must_use]
    pub fn pixels(self) -> Vec<Vec2I> {
        self.bitmap.pixels.translated(self.position)
    }

    #[must_use]
    pub fn centered(rectangle: &Rectangle, bitmap: Bitmap) -> Self {
        let position = Vec2I::from(Vec2U::new(
            (bitmap.size.x - rectangle.size.x) / 2,
            (bitmap.size.y - rectangle.size.y) / 2,
        )) + rectangle.position;
        Self::new(position, Bitmap::new(rectangle.size, bitmap.pixels))
    }
}

impl From<Vec2U> for Sprite {
    fn from(value: Vec2U) -> Self {
        Self::new(Vec2I::ZERO, Bitmap::from(value))
    }
}

impl From<Rectangle> for Sprite {
    fn from(value: Rectangle) -> Self {
        Self::new(value.position, Bitmap::from(value.size))
    }
}
