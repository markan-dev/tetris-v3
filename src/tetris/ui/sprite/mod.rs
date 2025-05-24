mod shape;

pub use shape::*;

use crate::core::Vector2I;

pub struct Sprite {
    pub position: Vector2I,
    pub shapes: Vec<Shape>,
}

impl Sprite {
    #[must_use]
    pub fn new(position: Option<Vector2I>) -> Self {
        Self {
            position: position.unwrap_or(Vector2I::ZERO),
            shapes: Vec::new(),
        }
    }
}
