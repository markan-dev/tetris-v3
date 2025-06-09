mod wrap;

pub use wrap::*;

use crate::core::utils::Translate;
use crate::core::{Vec2I, Vec2U};
use crate::ui::Rectangle;
use crate::ui::color::ColorId;
use crate::ui::utils::rectangle_pixels;

#[derive(Default, Clone, Debug)]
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
    #[allow(clippy::cast_possible_wrap)]
    pub fn centered(self, rectangle: &Rectangle) -> Self {
        let position = Vec2I::new(
            (rectangle.size.x as i32 - self.size.x as i32) / 2,
            (rectangle.size.y as i32 - self.size.y as i32 + 1) / 2,
        ) + rectangle.position;
        let size = rectangle.size;
        Self { size, ..self }.positioned(position)
    }

    #[must_use]
    pub fn positioned(self, position: Vec2I) -> Self {
        let pixels = self.pixels.translated(position);
        Self { pixels, ..self }
    }

    #[must_use]
    pub fn colored(self, color_id: ColorId) -> Self {
        Self { color_id, ..self }
    }

    #[must_use]
    pub fn border(self) -> Self {
        let pixels = border_pixels(&self.pixels);
        Self { pixels, ..self }
    }
}

fn border_pixels(pixels: &[Vec2I]) -> Vec<Vec2I> {
    pixels
        .iter()
        .map(|&p| (p, !pixel_is_surrounded(p, pixels)))
        .filter_map(|(p, keep)| keep.then_some(p))
        .collect()
}

fn pixel_is_surrounded(pixel: Vec2I, pixels: &[Vec2I]) -> bool {
    rectangle_pixels(Vec2U::from(3))
        .translated(pixel - Vec2I::from(1))
        .iter()
        .filter(|p| **p != pixel)
        .all(|p| pixels.contains(p))
}
