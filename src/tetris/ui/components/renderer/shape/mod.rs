mod concat;

pub use concat::*;

use crate::core::utils::{Scale, Translate};
use crate::core::{Vec2I, Vec2U};
use crate::ui::components::renderer::utils::rectangle_pixels;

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
            .translated(Vec2I::new(0, i16::from(size.y)));
        let pixels = [
            h_pixels.clone(),
            h_pixels
                .translated(Vec2I::new(0, i16::from(size.y + sprite_size.y))),
            v_pixels.clone(),
            v_pixels
                .translated(Vec2I::new(i16::from(size.x + sprite_size.x), 0)),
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

#[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
impl<const N: usize> From<[&'static str; N]> for Shape {
    fn from(value: [&'static str; N]) -> Self {
        let width = value.first().map_or(0, |r| r.len());
        let size = Vec2U::new(width as u8, value.len() as u8);
        let pixels = value
            .iter()
            .enumerate()
            .flat_map(|(y, l)| {
                l.chars().enumerate().filter_map(move |(x, c)| {
                    (c != ' ').then_some(Vec2I::new(x as i16, y as i16))
                })
            })
            .collect();
        Self::new(size, pixels)
    }
}
