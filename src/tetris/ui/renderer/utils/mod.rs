mod position;
mod size;
mod wrap;

pub use position::*;
pub use size::*;
pub use wrap::*;

use crate::core::{Vec2I, Vec2U};

#[must_use]
pub fn rectangle_pixels(size: Vec2U) -> Vec<Vec2I> {
    let coords = Vec2I::from(size);
    (0..coords.y)
        .flat_map(|y| (0..coords.x).map(move |x| Vec2I::new(x, y)))
        .collect()
}
