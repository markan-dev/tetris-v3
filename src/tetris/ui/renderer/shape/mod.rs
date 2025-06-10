mod concat;

pub use concat::*;

use crate::core::utils::{Scale, Translate};
use crate::core::{Vec2I, Vec2U};
use crate::ui::renderer::utils::rectangle_pixels;

#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct Shape {
    pub size: Vec2U,
    pub pixels: Vec<Vec2I>,
}

impl Shape {
    #[must_use]
    pub const fn new(size: Vec2U, pixels: Vec<Vec2I>) -> Self {
        Self { size, pixels }
    }

    #[must_use]
    #[allow(clippy::cast_possible_wrap)]
    pub fn border(sprite_size: Vec2U, size: Vec2U) -> Self {
        let full_size = sprite_size + size.scaled(2);
        let h_pixels = rectangle_pixels(Vec2U::new(full_size.x, size.y));
        let v_pixels = rectangle_pixels(Vec2U::new(size.x, sprite_size.y))
            .translated(Vec2I::new(0, size.y as i32));
        let pixels = [
            h_pixels.clone(),
            h_pixels.translated(Vec2I::new(0, (size.y + sprite_size.y) as i32)),
            v_pixels.clone(),
            v_pixels.translated(Vec2I::new((size.x + sprite_size.x) as i32, 0)),
        ]
        .concat();
        Self::new(full_size, pixels)
    }
}

impl From<Vec2U> for Shape {
    fn from(size: Vec2U) -> Self {
        let pixels = rectangle_pixels(size);
        Self::new(size, pixels)
    }
}
