use crate::Translate;
use crate::math::{Point, Size};

#[derive_const(Clone)]
#[derive(Debug, Copy, PartialEq, Eq)]
pub struct Rect {
    pub origin: Point,
    pub size: Size,
}

impl Rect {
    pub const EMPTY: Self = Self {
        origin: Point::ZERO,
        size: Size::ZERO,
    };

    #[must_use]
    pub const fn new(position: Point, size: Size) -> Self {
        Self {
            origin: position,
            size,
        }
    }

    #[must_use]
    pub const fn resized(&mut self, size: Size) -> Self {
        Self::new(self.origin, self.size + size)
    }

    #[must_use]
    pub const fn valid_pos(&self, position: Point) -> bool {
        (position - self.origin).is_in_bounds(self.size)
    }

    #[must_use]
    pub const fn cut(self, other: Self) -> Self {
        let position = other.origin.max(self.origin);
        let end = self.origin + Point::from(self.size);
        let other_end = other.origin + Point::from(other.size);
        let size = (end.min(other_end) - position).max(Point::ZERO);
        Self::new(position, Size::from(size))
    }

    #[must_use]
    pub const fn merge(self, other: Self) -> Self {
        if !other.size.is_positive() {
            return self;
        }
        if !self.size.is_positive() {
            return other;
        }

        let position = self.origin.min(other.origin);
        let end = self.origin + Point::from(self.size);
        let other_end = other.origin + Point::from(other.size);
        let size = end.max(other_end) - position;
        Self::new(position, Size::from(size))
    }
}

impl const Translate for Rect {
    fn translated(self, offset: Point) -> Self {
        Self::new(self.origin + offset, self.size)
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    pub use super::*;

    #[test_case(Point::ZERO, Size::ZERO, Rect::EMPTY)]
    #[test_case(
        Point::new(5, 5),
        Size::new(0, 1),
        Rect{ origin: Point::new(5, 5), size: Size::new(0, 1) }
    )]
    #[test_case(
        Point::new(1, 2),
        Size::new(3, 4),
        Rect{ origin: Point::new(1, 2), size: Size::new(3, 4) }
    )]
    fn test_new(position: Point, size: Size, expected: Rect) {
        assert_eq!(Rect::new(position, size), expected);
    }

    #[test_case(
        Rect::new(Point::new(1, 1), Size::new(3, 3)),
        Point::new(2, 2),
        true
    )]
    #[test_case(
        Rect::new(Point::new(1, 1), Size::new(3, 3)),
        Point::new(4, 4),
        false
    )]
    #[test_case(
        Rect::new(Point::new(0, 0), Size::new(2, 2)),
        Point::new(1, 1),
        true
    )]
    fn test_valid_pos(rect: Rect, position: Point, expected: bool) {
        assert_eq!(rect.valid_pos(position), expected);
    }

    #[test_case(
        Rect::new(Point::new(1, 1), Size::new(3, 3)),
        Point::new(2, 0),
        Rect::new(Point::new(3, 1), Size::new(3, 3))
    )]
    #[test_case(
        Rect::new(Point::new(0, 0), Size::new(0, 2)),
        Point::new(-1, -1),
        Rect::new(Point::new(-1, -1), Size::new(0, 2))
    )]
    #[test_case(
        Rect::EMPTY,
        Point::new(2, 5),
        Rect::new(Point::new(2, 5), Size::ZERO)
    )]
    fn test_translated(rect: Rect, offset: Point, expected: Rect) {
        assert_eq!(rect.translated(offset), expected);
    }
}
