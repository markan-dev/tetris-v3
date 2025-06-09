use crate::core::utils::Translate;
use crate::core::{Vec2I, Vec2U};
use crate::ui::color::ColorId;
use crate::ui::renderer::utils::{Position, rectangle_pixels};
use crate::ui::renderer::{Rectangle, Shape};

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
    pub fn from_shape(shape: Shape, color_id: ColorId) -> Self {
        Self::new(shape.size, shape.pixels, color_id)
    }

    #[must_use]
    #[allow(clippy::cast_possible_wrap)]
    pub fn centered(self, container_size: Vec2U) -> Self {
        let position = Vec2I::new(
            (container_size.x as i32 - self.size.x as i32) / 2,
            (container_size.y as i32 - self.size.y as i32 + 1) / 2,
        );
        let size = container_size;
        Self { size, ..self }.positioned(position)
    }

    #[must_use]
    pub fn colored(self, color_id: ColorId) -> Self {
        Self { color_id, ..self }
    }

    #[must_use]
    pub fn outline(self) -> Self {
        let pixels = outline_pixels(&self.pixels);
        Self { pixels, ..self }
    }
}

fn outline_pixels(pixels: &[Vec2I]) -> Vec<Vec2I> {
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
