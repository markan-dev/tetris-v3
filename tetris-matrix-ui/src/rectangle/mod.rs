use tetris_core::{Vec2I, Vec2U};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rectangle {
    pub position: Vec2U,
    pub size: Vec2U,
}

impl Rectangle {
    pub const EMPTY: Self = Self::new(Vec2U::ZERO, Vec2U::ZERO);

    #[must_use]
    pub const fn new(position: Vec2U, size: Vec2U) -> Self {
        Self { position, size }
    }

    #[must_use]
    pub const fn full(size: Vec2U) -> Self {
        Self::new(Vec2U::ZERO, size)
    }

    #[must_use]
    pub const fn translated(self, position: Vec2I) -> Self {
        Self::new(self.position.translated(position), self.size)
    }

    #[must_use]
    pub const fn scaled(self, scale: usize) -> Self {
        Self::new(self.position.scaled(scale), self.size.scaled(scale))
    }
}
