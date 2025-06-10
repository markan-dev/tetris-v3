use crate::core::{Vec2I, Vec2U};

#[derive(Clone, Copy, Debug, Default)]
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
