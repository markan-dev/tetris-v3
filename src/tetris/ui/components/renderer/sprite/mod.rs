use crate::core::utils::Translate;
use crate::core::{Vec2I, Vec2U};
use crate::ui::color::ColorId;
use crate::ui::components::renderer::Shape;
use crate::ui::components::renderer::utils::rectangle_pixels;

#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct Sprite {
    pub size: Vec2U,
    pub pixels: Vec<Vec2I>,
    pub color_id: ColorId,
}

impl Sprite {
    #[must_use]
    pub fn new(shape: Shape, color_id: ColorId) -> Self {
        Self {
            size: shape.size,
            pixels: shape.pixels,
            color_id,
        }
    }

    #[must_use]
    #[allow(clippy::cast_possible_wrap)]
    pub fn centered(self, container_size: Vec2U) -> Self {
        let position = Vec2I::new(
            (i16::from(container_size.x) - i16::from(self.size.x)) / 2,
            (i16::from(container_size.y) - i16::from(self.size.y) + 1) / 2,
        );
        let size = container_size;
        Self { size, ..self }.translated(position)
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
        .into_iter()
        .filter(|p| *p != pixel)
        .all(|p| pixels.contains(&p))
}
