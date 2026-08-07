use core::ops::{Add, AddAssign, Sub, SubAssign};

use crate::math::Point;

#[derive_const(Clone, PartialEq, Eq)]
#[derive(Debug, Copy, Hash, Default)]
pub struct Size {
    pub width: usize,
    pub height: usize,
}

impl Size {
    pub const MAX: Self = Self::from(usize::MAX);
    pub const MIN: Self = Self::from(usize::MIN);
    pub const ZERO: Self = Self::from(0);

    #[must_use]
    pub const fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }

    #[must_use]
    pub const fn min(self, other: Self) -> Self {
        Self::new(self.width.min(other.width), self.height.min(other.height))
    }

    #[must_use]
    pub const fn max(self, other: Self) -> Self {
        Self::new(self.width.max(other.width), self.height.max(other.height))
    }

    #[must_use]
    pub const fn clamp(self, min: Self, max: Self) -> Self {
        self.max(min).min(max)
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }
}

const impl From<Point> for Size {
    fn from(value: Point) -> Self {
        Self::new(value.x as usize, value.y as usize)
    }
}

const impl From<usize> for Size {
    fn from(value: usize) -> Self {
        Self::new(value, value)
    }
}

const impl From<(usize, usize)> for Size {
    fn from(value: (usize, usize)) -> Self {
        Self::new(value.0, value.1)
    }
}

const impl Add for Size {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.width + rhs.width, self.height + rhs.height)
    }
}

const impl AddAssign for Size {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

const impl Sub for Size {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.width - rhs.width, self.height - rhs.height)
    }
}

const impl SubAssign for Size {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;

    #[test_case(
        Size::new(3, 2),
        Size::new(1, 4),
        Size::new(1, 2);
        "x: b, y: a"
    )]
    #[test_case(
        Size::new(1, 4),
        Size::new(3, 2),
        Size::new(1, 2);
        "x: a, y: b"
    )]
    #[test_case(
        Size::new(0, 1),
        Size::new(1, 2),
        Size::new(0, 1);
        "x: a, y: a"
    )]
    #[test_case(
        Size::new(6, 6),
        Size::new(5, 5),
        Size::new(5, 5);
        "x: b, y: b"
    )]
    fn test_min(a: Size, b: Size, expected: Size) {
        assert_eq!(a.min(b), expected);
    }

    #[test_case(
        Size::new(3, 2),
        Size::new(1, 4),
        Size::new(3, 4);
        "x: a, y: b"
    )]
    #[test_case(
        Size::new(1, 4),
        Size::new(3, 2),
        Size::new(3, 4);
        "x: b, y: a"
    )]
    #[test_case(
        Size::new(1, 0),
        Size::new(2, 1),
        Size::new(2, 1);
        "x: b, y: b"
    )]
    #[test_case(
        Size::new(5, 6),
        Size::new(4, 5),
        Size::new(5, 6);
        "x: a, y: a"
    )]
    fn test_max(a: Size, b: Size, expected: Size) {
        assert_eq!(a.max(b), expected);
    }

    #[test_case(
        Size::new(3, 4),
        Size::new(1, 2),
        Size::new(5, 6),
        Size::new(3, 4);
        "within bounds"
    )]
    #[test_case(
        Size::new(0, 4),
        Size::new(1, 2),
        Size::new(5, 6),
        Size::new(1, 4);
        "x low"
    )]
    #[test_case(
        Size::new(6, 4),
        Size::new(1, 2),
        Size::new(5, 6),
        Size::new(5, 4);
        "x high"
    )]
    #[test_case(
        Size::new(3, 0),
        Size::new(1, 2),
        Size::new(5, 6),
        Size::new(3, 2);
        "y low"
    )]
    #[test_case(
        Size::new(3, 7),
        Size::new(1, 2),
        Size::new(5, 6),
        Size::new(3, 6);
        "y high"
    )]
    #[test_case(
        Size::new(0, 0),
        Size::new(1, 2),
        Size::new(5, 6),
        Size::new(1, 2);
        "both low"
    )]
    #[test_case(
        Size::new(9, 9),
        Size::new(1, 2),
        Size::new(5, 6),
        Size::new(5, 6);
        "both high"
    )]
    fn test_clamp(value: Size, min: Size, max: Size, expected: Size) {
        assert_eq!(value.clamp(min, max), expected);
    }

    #[test_case(Size::new(1, 1), false; "non-zero")]
    #[test_case(Size::new(0, 1), true; "x zero")]
    #[test_case(Size::new(5, 0), true; "y zero")]
    #[test_case(Size::new(3, 4), false; "both non-zero")]
    fn test_is_empty(size: Size, expected: bool) {
        assert_eq!(size.is_empty(), expected);
    }

    #[test_case(Point::new(1, 2), Size::new(1, 2); "normal")]
    #[test_case(Point::new(0, 0), Size::new(0, 0); "zero")]
    #[test_case(Point::new(5, 7), Size::new(5, 7); "larger")]
    fn test_from_point(point: Point, expected: Size) {
        assert_eq!(Size::from(point), expected);
    }

    #[test_case(1, Size::new(1, 1); "normal")]
    #[test_case(0, Size::new(0, 0); "zero")]
    #[test_case(10, Size::new(10, 10); "larger")]
    fn test_from_usize(u: usize, expected: Size) {
        assert_eq!(Size::from(u), expected);
    }

    #[test_case(Size::new(1, 2), Size::new(3, 4), Size::new(4, 6); "normal")]
    #[test_case(Size::new(0, 0), Size::new(5, 5), Size::new(5, 5); "zero operand")]
    #[test_case(Size::new(7, 1), Size::new(2, 3), Size::new(9, 4); "larger values")]
    fn test_add(a: Size, b: Size, expected: Size) {
        assert_eq!(a + b, expected);
    }

    #[test_case(Size::new(1, 2), Size::new(3, 4), Size::new(4, 6); "normal")]
    #[test_case(Size::new(0, 0), Size::new(5, 5), Size::new(5, 5); "zero operand")]
    #[test_case(Size::new(7, 1), Size::new(2, 3), Size::new(9, 4); "larger values")]
    fn test_add_assign(mut a: Size, b: Size, expected: Size) {
        a += b;
        assert_eq!(a, expected);
    }

    #[test_case(Size::new(5, 6), Size::new(1, 2), Size::new(4, 4); "normal")]
    #[test_case(Size::new(7, 5), Size::new(2, 3), Size::new(5, 2); "larger values")]
    #[test_case(Size::new(3, 3), Size::new(0, 1), Size::new(3, 2); "with zero")]
    fn test_sub(a: Size, b: Size, expected: Size) {
        assert_eq!(a - b, expected);
    }

    #[test_case(Size::new(5, 6), Size::new(1, 2), Size::new(4, 4); "normal")]
    #[test_case(Size::new(7, 5), Size::new(2, 3), Size::new(5, 2); "larger values")]
    #[test_case(Size::new(3, 3), Size::new(0, 1), Size::new(3, 2); "with zero")]
    fn test_sub_assign(mut a: Size, b: Size, expected: Size) {
        a -= b;
        assert_eq!(a, expected);
    }
}
