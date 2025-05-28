use crate::core::{Vec2I, Vec2U};

#[derive(Clone)]
pub struct Rectangle {
    pub position: Vec2I,
    pub size: Vec2U,
}

impl Rectangle {
    #[must_use]
    pub const fn new(position: Vec2I, size: Vec2U) -> Self {
        Self { position, size }
    }
}

impl From<Vec2U> for Rectangle {
    fn from(value: Vec2U) -> Self {
        Self::new(Vec2I::ZERO, value)
    }
}
