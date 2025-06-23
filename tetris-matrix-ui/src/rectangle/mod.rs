use tetris_engine::{Vec2I, Vec2U};

#[derive(Debug)]
pub struct Rectangle {
    pub position: Vec2I,
    pub size: Vec2U,
}

impl Rectangle {
    pub const EMPTY: Self = Self::new(Vec2I::ZERO, Vec2U::ZERO);

    #[must_use]
    pub const fn new(position: Vec2I, size: Vec2U) -> Self {
        Self { position, size }
    }
}
