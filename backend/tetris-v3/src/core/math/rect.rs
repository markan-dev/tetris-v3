use crate::core::math::{Point, Size, Translate};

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
        let clamped_size = Size::from(size.max(Point::ZERO));
        if clamped_size.is_empty() {
            return Self::EMPTY;
        }
        Self::new(position, clamped_size)
    }

    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        if self.size.is_empty() {
            return other;
        }
        if other.size.is_empty() {
            return self;
        }
        let position = self.origin.min(other.origin);
        let size = self.bottom_right().max(other.bottom_right()) - position;
        Self::new(position, Size::from(size))
    }
}

const impl Translate for Rect {
    fn translated(self, offset: Point) -> Self {
        Self::new(self.origin + offset, self.size)
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    pub use super::*;

    #[test_case(
        Rect::new(Point::ZERO, Size::from(5)),
        Point::new(5, 5);
        "origin"
    )]
    #[test_case(
        Rect::new(Point::new(2, 3), Size::new(4, 6)),
        Point::new(6, 9);
        "non-zero"
    )]
    #[test_case(
        Rect::new(Point::new(1, 1), Size::ZERO),
        Point::new(1, 1);
        "zero"
    )]
    #[test_case(
        Rect::new(Point::new(10, 20), Size::new(30, 40)),
        Point::new(40, 60);
        "large"
    )]
    fn test_bottom_right(rect: Rect, expected: Point) {
        assert_eq!(rect.bottom_right(), expected);
    }

    #[test_case(
        Rect::new(Point::new(1, 1), Size::from(5)),
        Point::new(3, 3),
        true;
        "inside"
    )]
    #[test_case(
        Rect::new(Point::new(1, 1), Size::from(5)),
        Point::new(0, 3),
        false;
        "left"
    )]
    #[test_case(
        Rect::new(Point::new(1, 1), Size::from(5)),
        Point::new(6, 3),
        false;
        "right"
    )]
    #[test_case(
        Rect::new(Point::new(1, 1), Size::from(5)),
        Point::new(1, 1),
        true;
        "origin"
    )]
    fn test_contains(rect: Rect, point: Point, expected: bool) {
        assert_eq!(rect.contains(point), expected);
    }

    #[test_case(
        Rect::new(Point::new(0, 0), Size::from(4)),
        Rect::new(Point::new(2, 2), Size::from(4)),
        Rect::new(Point::new(2, 2), Size::from(2));
        "overlapping"
    )]
    #[test_case(
        Rect::new(Point::new(0, 0), Size::from(10)),
        Rect::new(Point::new(2, 2), Size::from(4)),
        Rect::new(Point::new(2, 2), Size::from(4));
        "inside"
    )]
    #[test_case(
        Rect::new(Point::new(0, 0), Size::from(2)),
        Rect::new(Point::new(5, 5), Size::from(2)),
        Rect::EMPTY;
        "non-overlaping"
    )]
    #[test_case(
        Rect::new(Point::new(1, 1), Size::from(3)),
        Rect::new(Point::new(1, 1), Size::from(3)),
        Rect::new(Point::new(1, 1), Size::from(3));
        "identical"
    )]
    fn test_intersection(a: Rect, b: Rect, expected: Rect) {
        assert_eq!(a.intersection(b), expected);
    }

    #[test_case(
        Rect::new(Point::new(0, 0), Size::from(3)),
        Rect::new(Point::new(2, 2), Size::from(3)),
        Rect::new(Point::new(0, 0), Size::from(5));
        "overlapping"
    )]
    #[test_case(
        Rect::new(Point::new(0, 0), Size::from(2)),
        Rect::new(Point::new(5, 5), Size::from(2)),
        Rect::new(Point::new(0, 0), Size::from(7));
        "non-overlapping"
    )]
    #[test_case(
        Rect::EMPTY,
        Rect::new(Point::new(1, 1), Size::from(4)),
        Rect::new(Point::new(1, 1), Size::from(4));
        "empty"
    )]
    #[test_case(
        Rect::new(Point::new(2, 3), Size::new(5, 4)),
        Rect::new(Point::new(2, 3), Size::new(5, 4)),
        Rect::new(Point::new(2, 3), Size::new(5, 4));
        "identical"
    )]
    fn test_union(a: Rect, b: Rect, expected: Rect) {
        assert_eq!(a.union(b), expected);
    }

    #[test_case(
        Rect::new(Point::new(1, 1), Size::from(3)),
        Point::new(2, 0),
        Rect::new(Point::new(3, 1), Size::from(3));
        "positive"
    )]
    #[test_case(
        Rect::new(Point::new(0, 0), Size::new(0, 2)),
        Point::new(-1, -1),
        Rect::new(Point::new(-1, -1), Size::new(0, 2));
        "negative"
    )]
    #[test_case(
        Rect::EMPTY,
        Point::new(2, 5),
        Rect::new(Point::new(2, 5), Size::ZERO);
        "empty"
    )]
    #[test_case(
        Rect::new(Point::new(5, 5), Size::from(10)),
        Point::new(-5, -5),
        Rect::new(Point::ZERO, Size::from(10));
        "origin"
    )]
    fn test_translated(rect: Rect, offset: Point, expected: Rect) {
        assert_eq!(rect.translated(offset), expected);
    }
}
