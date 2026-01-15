use crate::math::{Size, Vec2};
use crate::utils::Translate;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub position: Vec2,
    pub size: Size,
}

impl Rect {
    pub const EMPTY: Self = Self {
        position: Vec2::ZERO,
        size: Size::ZERO,
    };

    #[must_use]
    pub const fn new(position: Vec2, size: Size) -> Self {
        Self { position, size }.valid()
    }

    #[must_use]
    pub const fn valid_pos(&self, position: Vec2) -> bool {
        (position - self.position).is_in_bounds(self.size)
    }

    #[must_use]
    pub const fn clamp(self, other: Self) -> Self {
        let position = other.position.max(self.position);
        let end = self.position + Vec2::from(self.size);
        let other_end = other.position + Vec2::from(other.size);
        let size = (end.min(other_end) - position).positive_part();
        Self::new(position, size.as_vec2u()).valid()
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
        let end = self.position + Vec2::from(self.size);
        let other_end = other.position + Vec2::from(other.size);
        let size = end.max(other_end) - position;
        Self::new(position, size.as_vec2u())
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

impl const Translate for Rect {
    fn translated(self, offset: Vec2) -> Self {
        Self::new(self.position + offset, self.size)
    }
}
