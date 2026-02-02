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
    pub const fn bottom_right(&self) -> Point {
        self.origin + Point::from(self.size)
    }

    #[must_use]
    pub const fn contains(&self, point: Point) -> bool {
        let bottom_right = self.bottom_right();
        point.x >= self.origin.x
            && point.y >= self.origin.y
            && point.x < bottom_right.x
            && point.y < bottom_right.y
    }

    #[must_use]
    pub const fn intersection(self, other: Self) -> Self {
        let position = other.origin.max(self.origin);
        let size = self.bottom_right().min(other.bottom_right()) - position;
        Self::new(position, Size::from(size.max(Point::ZERO)))
    }

    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        if self.size.is_empty() {
            return other;
        }
        let position = self.origin.min(other.origin);
        let size = self.bottom_right().max(other.bottom_right()) - position;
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
