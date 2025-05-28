mod bitmap;

pub use bitmap::*;

use super::Rectangle;
use crate::core::utils::Translate;
use crate::core::{Vec2I, Vec2U};

#[derive(Default, Clone)]
pub struct Sprite {
    pub position: Vec2I,
    pub shape: Bitmap,
}

impl Sprite {
    #[must_use]
    pub const fn new(position: Vec2I, shape: Bitmap) -> Self {
        Self { position, shape }
    }

    #[must_use]
    pub fn positioned(self, position: Vec2I) -> Self {
        Self { position, ..self }
    }

    #[must_use]
    pub fn pixels(&self) -> Vec<Vec2I> {
        self.shape.pixels.clone().translated(self.position)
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
