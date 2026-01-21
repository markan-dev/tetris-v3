use crate::Translate;
use crate::math::{Point, Size};

#[derive_const(Clone)]
#[derive(Debug, Copy, PartialEq, Eq)]
pub struct Rect {
    pub position: Point,
    pub size: Size,
}
impl Rect {
    pub const EMPTY: Self = Self {
        position: Point::ZERO,
        size: Size::ZERO,
    };

    #[must_use]
    pub const fn new(position: Point, size: Size) -> Self {
        Self { position, size }.valid()
    }

    #[must_use]
    pub const fn valid_pos(&self, position: Point) -> bool {
        (position - self.position).is_in_bounds(self.size)
    }

    #[must_use]
    pub const fn clamp(self, other: Self) -> Self {
        let position = other.position.max(self.position);
        let end = self.position + Point::from(self.size);
        let other_end = other.position + Point::from(other.size);
        let size = (end.min(other_end) - position).positive_part();
        Self::new(position, Size::from(size)).valid()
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
        let end = self.position + Point::from(self.size);
        let other_end = other.position + Point::from(other.size);
        let size = end.max(other_end) - position;
        Self::new(position, Size::from(size))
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
    fn translated(self, offset: Point) -> Self {
        Self::new(self.position + offset, self.size)
    }
}
