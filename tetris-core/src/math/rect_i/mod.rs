use crate::math::{RectU, Vec2I, Vec2U};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RectI {
    pub position: Vec2I,
    pub size: Vec2U,
}

impl RectI {
    pub const EMPTY: Self = Self {
        position: Vec2I::ZERO,
        size: Vec2U::ZERO,
    };

    #[must_use]
    pub const fn new(position: Vec2I, size: Vec2U) -> Self {
        Self { position, size }.valid()
    }

    #[must_use]
    pub const fn as_rect_u(self) -> RectU {
        RectU::new(self.position.as_vec2u(), self.size)
    }

    #[must_use]
    pub const fn translated(self, position: Vec2I) -> Self {
        Self::new(self.position.translated(position), self.size)
    }

    #[must_use]
    pub const fn scaled(self, scale: usize) -> Self {
        Self::new(self.position, self.size.scaled(scale))
    }

    #[must_use]
    pub const fn valid_position(&self, position: Vec2I) -> bool {
        self.size.valid_position(position.sub(self.position))
    }

    #[must_use]
    pub const fn clamp(self, other: Self) -> Self {
        let position = other.position.max(self.position);
        let end = self.position.translated(self.size.as_vec2i());
        let other_end = other.position.translated(other.size.as_vec2i());
        let size = end.min(other_end).sub(position).positive_part().as_vec2u();
        Self::new(position, size).valid()
    }

    #[must_use]
    pub const fn merge(self, other: Self) -> Self {
        if !other.size.is_positive() {
            return self;
        }
        if !self.size.is_positive() {
            return other;
        }

        let position = self.position.min(other.position);
        let end = self.position.translated(self.size.as_vec2i());
        let other_end = other.position.translated(other.size.as_vec2i());
        let size = end.max(other_end).sub(position).as_vec2u();
        Self::new(position, size)
    }

    #[must_use]
    const fn valid(self) -> Self {
        if self.size.is_positive() {
            self
        } else {
            Self::EMPTY
        }
    }
}
