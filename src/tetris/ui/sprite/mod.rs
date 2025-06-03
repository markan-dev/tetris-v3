mod bitmap;
mod colored;
mod renderer;
mod wrap;

pub use bitmap::*;
pub use colored::*;
pub use renderer::*;
pub use wrap::*;

use crate::core::Vec2I;
use crate::core::utils::Translate;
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
}

impl From<Rectangle> for Sprite {
    fn from(value: Rectangle) -> Self {
        Self::new(value.position, Bitmap::from(value.size))
    }
}

impl From<Bitmap> for Sprite {
    fn from(value: Bitmap) -> Self {
        Self::new(Vec2I::ZERO, value)
    }
}
