use crate::math::{RectI, Vec2I, Vec2U};
use crate::utils::Translate;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RectU {
    pub position: Vec2U,
    pub size: Vec2U,
}

impl RectU {
    pub const EMPTY: Self = Self {
        position: Vec2U::ZERO,
        size: Vec2U::ZERO,
    };

    #[must_use]
    pub const fn new(position: Vec2U, size: Vec2U) -> Self {
        Self { position, size }.valid()
    }

    #[must_use]
    pub const fn as_rect_i(self) -> RectI {
        RectI::new(self.position.as_vec2i(), self.size)
    }

    #[must_use]
    pub const fn full(size: Vec2U) -> Self {
        Self::new(Vec2U::ZERO, size)
    }

    #[must_use]
    pub const fn valid_pos(&self, position: Vec2I) -> bool {
        let rect_pos = position - self.position.as_vec2i();
        self.size.valid_pos(rect_pos)
    }

    #[must_use]
    pub const fn scaled(self, scale: usize) -> Self {
        Self::new(self.position, self.size.scaled(scale))
    }

    #[must_use]
    const fn valid(self) -> Self {
        if self.size.is_positive() {
            self
        } else {
            Self::EMPTY
        }
    }

    #[must_use]
    pub const fn clamp(self, other: Self) -> Self {
        let position = other.position.max(self.position);
        let end = self.position + self.size;
        let other_end = other.position + other.size;
        let size = end.min(other_end) - position;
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
        let end = self.position + self.size;
        let other_end = other.position + other.size;
        let size = end.max(other_end) - position;
        Self::new(position, size)
    }
}

impl const Translate for RectU {
    fn translated(self, offset: Vec2I) -> Self {
        Self::new((self.position.as_vec2i() + offset).as_vec2u(), self.size)
    }
}
