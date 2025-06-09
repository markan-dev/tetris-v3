use crate::core::{Vec2I, Vec2U};
use crate::prelude::ColorId;
use crate::ui::Sprite;

#[allow(clippy::cast_possible_wrap)]
#[allow(clippy::cast_possible_truncation)]
#[must_use]
pub fn letter<const N: usize>(shape: [&'static str; N]) -> Sprite {
    let width = shape.first().map(|r| r.len()).unwrap_or_default();
    let size = Vec2U::new(width as u32, shape.len() as u32);
    let pixels = shape
        .iter()
        .enumerate()
        .flat_map(|(y, l)| {
            l.chars().enumerate().filter_map(move |(x, c)| {
                (c != ' ').then_some(Vec2I::new(x as i32, y as i32))
            })
        })
        .collect();
    Sprite::new(size, pixels, ColorId::BLACK)
}
