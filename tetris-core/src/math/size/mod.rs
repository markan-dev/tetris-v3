use core::ops::{Add, AddAssign, Sub, SubAssign};

use crate::math::Point;

#[derive_const(PartialEq, Eq)]
#[derive(Debug, Clone, Copy, Hash, Default)]
pub struct Size {
    pub x: usize,
    pub y: usize,
}

impl Size {
    pub const MAX: Self = Self::square(usize::MAX);
    pub const MIN: Self = Self::square(usize::MIN);
    pub const ZERO: Self = Self::square(0);

    #[must_use]
    pub const fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub const fn square(size: usize) -> Self {
        Self::new(size, size)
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

    use super::*;

    #[test]
    fn test_new() {
        let size = Size::new(1, 2);

        assert_eq!(size, Size { x: 1, y: 2 });
    }

    #[test]
    fn test_add() {
        let size1 = Size::new(1, 2);
        let size2 = Size::new(7, 5);

        assert_eq!(size1 + size2, Size::new(8, 7));
    }

    #[test]
    fn test_add_assign() {
        let mut size1 = Size::new(1, 2);
        let size2 = Size::new(7, 5);
        size1 += size2;

        assert_eq!(size1, Size::new(8, 7));
    }

    #[test]
    fn test_sub() {
        let size1 = Size::new(5, 9);
        let size2 = Size::new(1, 3);

        assert_eq!(size1 - size2, Size::new(4, 6));
    }

    #[test]
    fn test_sub_assign() {
        let mut size1 = Size::new(5, 9);
        let size2 = Size::new(1, 3);
        size1 -= size2;

        assert_eq!(size1, Size::new(4, 6));
    }
}
