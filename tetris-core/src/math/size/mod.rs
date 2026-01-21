use core::ops::{Add, AddAssign, Sub, SubAssign};

use crate::math::Point;

#[derive_const(PartialEq, Eq)]
#[derive(Debug, Clone, Copy, Hash, Default)]
pub struct Size {
    pub x: usize,
    pub y: usize,
}

impl Size {
    pub const MAX: Self = Self::from(usize::MAX);
    pub const MIN: Self = Self::from(usize::MIN);
    pub const ZERO: Self = Self::from(0);

    #[must_use]
    pub const fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub const fn is_positive(&self) -> bool {
        self.x > 0 && self.y > 0
    }
}

impl const From<Point> for Size {
    fn from(value: Point) -> Self {
        Self::new(value.x as usize, value.y as usize)
    }
}

impl const From<usize> for Size {
    fn from(value: usize) -> Self {
        Self::new(value, value)
    }
}

impl const Add for Size {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl const AddAssign for Size {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl const Sub for Size {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl const SubAssign for Size {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;

    #[test_case(1, 2, Size::new(1, 2))]
    #[test_case(0, 0, Size::new(0, 0))]
    #[test_case(5, 7, Size::new(5, 7))]
    fn test_new(x: usize, y: usize, expected: Size) {
        assert_eq!(Size::new(x, y), expected);
    }

    #[test_case(Point::new(1, 2), Size::new(1, 2))]
    #[test_case(Point::new(0, 0), Size::new(0, 0))]
    #[test_case(Point::new(5, 7), Size::new(5, 7))]
    fn test_from_point(point: Point, expected: Size) {
        assert_eq!(Size::from(point), expected);
    }

    #[test_case(1, Size::new(1, 1))]
    #[test_case(0, Size::new(0, 0))]
    #[test_case(10, Size::new(10, 10))]
    fn test_from_usize(u: usize, expected: Size) {
        assert_eq!(Size::from(u), expected);
    }

    #[test_case(Size::new(1, 1), true)]
    #[test_case(Size::new(0, 1), false)]
    #[test_case(Size::new(5, 0), false)]
    #[test_case(Size::new(3, 4), true)]
    fn test_is_positive(size: Size, expected: bool) {
        assert_eq!(size.is_positive(), expected);
    }

    #[test_case(Size::new(1, 2), Size::new(3, 4), Size::new(4, 6))]
    #[test_case(Size::new(0, 0), Size::new(5, 5), Size::new(5, 5))]
    #[test_case(Size::new(7, 1), Size::new(2, 3), Size::new(9, 4))]
    fn test_add(size1: Size, size2: Size, expected: Size) {
        assert_eq!(size1 + size2, expected);
    }

    #[test_case(Size::new(1, 2), Size::new(3, 4), Size::new(4, 6))]
    #[test_case(Size::new(0, 0), Size::new(5, 5), Size::new(5, 5))]
    #[test_case(Size::new(7, 1), Size::new(2, 3), Size::new(9, 4))]
    fn test_add_assign(mut size1: Size, size2: Size, expected: Size) {
        size1 += size2;
        assert_eq!(size1, expected);
    }

    #[test_case(Size::new(5, 6), Size::new(1, 2), Size::new(4, 4))]
    #[test_case(Size::new(7, 5), Size::new(2, 3), Size::new(5, 2))]
    #[test_case(Size::new(3, 3), Size::new(0, 1), Size::new(3, 2))]
    fn test_sub(size1: Size, size2: Size, expected: Size) {
        assert_eq!(size1 - size2, expected);
    }

    #[test_case(Size::new(5, 6), Size::new(1, 2), Size::new(4, 4))]
    #[test_case(Size::new(7, 5), Size::new(2, 3), Size::new(5, 2))]
    #[test_case(Size::new(3, 3), Size::new(0, 1), Size::new(3, 2))]
    fn test_sub_assign(mut size1: Size, size2: Size, expected: Size) {
        size1 -= size2;
        assert_eq!(size1, expected);
    }
}
