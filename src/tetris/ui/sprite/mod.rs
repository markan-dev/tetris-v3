mod shape;

pub use shape::*;

use super::color::ColorId;
use crate::core::Vec2I;
use crate::core::utils::Translate;

#[derive(Default, Clone)]
pub struct Sprite {
    pub position: Vec2I,
    pub shape: Shape,
    pub color_id: ColorId,
}

impl Sprite {
    #[must_use]
    pub const fn new(position: Vec2I, shape: Shape, color_id: ColorId) -> Self {
        Self {
            position,
            shape,
            color_id,
        }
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

impl From<char> for Sprite {
    fn from(value: char) -> Self {
        Self::default()
    }
}
