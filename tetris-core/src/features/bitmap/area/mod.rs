use crate::{Vec2I, Vec2U};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub position: Vec2U,
    pub size: Vec2U,
}

impl Area {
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
    pub const fn is_empty(&self) -> bool {
        self.size.x == 0 || self.size.y == 0
    }

    #[must_use]
    pub const fn translated(self, position: Vec2U) -> Self {
        Self::new(self.position.translated(position), self.size)
    }

    #[must_use]
    pub const fn scaled(self, scale: usize) -> Self {
        Self::new(self.position.scaled(scale), self.size.scaled(scale))
    }

    #[must_use]
    pub const fn last_point_position(&self) -> Vec2U {
        self.position.translated(self.size)
    }

    #[must_use]
    pub const fn centered_position(&self, size: Vec2U) -> Vec2I {
        let margin = size.as_vec2i().sub(self.size.as_vec2i());
        Vec2I::new(margin.x / 2, (margin.y + 1) / 2)
    }

    #[must_use]
    pub const fn visible(&self, position: Vec2I, size: Vec2U) -> Self {
        let position_offset = position
            .translated(self.position.as_vec2i())
            .min(Vec2I::ZERO)
            .neg();
        let size_offset = position
            .translated(self.last_point_position().as_vec2i())
            .sub(size.as_vec2i())
            .max(Vec2I::ZERO);
        Self::new(
            self.position.translated(position_offset.as_vec2u()),
            self.size
                .as_vec2i()
                .sub(position_offset)
                .sub(size_offset)
                .max(Vec2I::ZERO)
                .as_vec2u(),
        )
    }

    #[must_use]
    pub const fn merged(self, other: Self) -> Self {
        if other.is_empty() {
            return self;
        }
        if self.is_empty() {
            return other;
        }
        let position = self.position.min(other.position);
        let self_last_point = self.last_point_position();
        let other_last_point = other.last_point_position();
        let size = self_last_point.max(other_last_point).sub(position);
        Self::new(position, size)
    }
}
