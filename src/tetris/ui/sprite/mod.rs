mod shape;

pub use shape::*;

use crate::core::Vec2I;

#[derive(Clone)]
pub struct Sprite {
    pub position: Vec2I,
    pub shapes: Vec<Shape>,
}

impl Sprite {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            position: Vec2I::ZERO,
            shapes: Vec::new(),
        }
    }
}

impl Default for Sprite {
    fn default() -> Self {
        Self::new()
    }
}
