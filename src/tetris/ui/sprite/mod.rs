pub mod renderer;
mod wrap;

pub use wrap::*;

use crate::core::utils::Translate;
use crate::core::{Vec2I, Vec2U};
use crate::prelude::ColorId;
use crate::ui::Rectangle;
use crate::ui::utils::rectangle_pixels;

#[derive(Default, Clone)]
pub struct Sprite {
    pub size: Vec2U,
    pub pixels: Vec<Vec2I>,
    pub color_id: ColorId,
}

impl Sprite {
    #[must_use]
    pub const fn new(
        size: Vec2U,
        pixels: Vec<Vec2I>,
        color_id: ColorId,
    ) -> Self {
        Self {
            size,
            pixels,
            color_id,
        }
    }

    #[must_use]
    pub fn from_rect(rectangle: &Rectangle, color_id: ColorId) -> Self {
        Self::new(rectangle.size, rectangle_pixels(rectangle.size), color_id)
            .positioned(rectangle.position)
    }

    #[must_use]
    pub fn centered(self, rectangle: &Rectangle) -> Self {
        let position = Vec2I::from(Vec2U::new(
            (self.size.x - rectangle.size.x) / 2,
            (self.size.y - rectangle.size.y) / 2,
        )) + rectangle.position;
        Self::new(rectangle.size, self.pixels, self.color_id)
            .positioned(position)
    }

    #[must_use]
    pub fn positioned(self, position: Vec2I) -> Self {
        Self::new(self.size, self.pixels.translated(position), self.color_id)
    }
}
