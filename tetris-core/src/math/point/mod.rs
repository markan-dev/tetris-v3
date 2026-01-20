use core::ops::{Add, AddAssign, Index, IndexMut, Neg, Sub, SubAssign};

use super::Size;

#[derive_const(PartialEq, Eq)]
#[derive(Debug, Clone, Copy, Hash, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const DOWN: Self = Self::new(0, 1);
    pub const LEFT: Self = Self::new(-1, 0);
    pub const MAX: Self = Self::from_scalar(i32::MAX);
    pub const MIN: Self = Self::from_scalar(i32::MIN);
    pub const ONE: Self = Self::from_scalar(1);
    pub const RIGHT: Self = Self::new(1, 0);
    pub const UP: Self = Self::new(0, -1);
    pub const ZERO: Self = Self::from_scalar(0);

    #[must_use]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub const fn from_scalar(size: i32) -> Self {
        Self::new(size, size)
    }

    #[must_use]
    pub const fn rotated(self, offset: Self) -> Self {
        Self::new(-self.y + offset.x, self.x + offset.y)
    }

    #[must_use]
    pub const fn scaled(self, scale: usize) -> Self {
        Self::new(self.x * scale as i32, self.y * scale as i32)
    }

    #[must_use]
    pub const fn min(self, other: Self) -> Self {
        Self::new(self.x.min(other.x), self.y.min(other.y))
    }

    #[must_use]
    pub const fn max(self, other: Self) -> Self {
        Self::new(self.x.max(other.x), self.y.max(other.y))
    }

    #[must_use]
    pub const fn is_in_bounds(&self, size: Size) -> bool {
        self.x >= 0
            && self.y >= 0
            && (self.x as usize) < size.x
            && (self.y as usize) < size.y
    }

    #[must_use]
    pub const fn positive_part(self) -> Self {
        self.max(Self::ZERO)
    }

    #[must_use]
    pub const fn negative_part(self) -> Self {
        self.min(Self::ZERO)
    }
}

impl const Neg for Point {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::new(-self.x, -self.y)
    }
}

impl const Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl const AddAssign for Point {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl const Sub for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl const SubAssign for Point {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl const From<Size> for Point {
    fn from(value: Size) -> Self {
        Self::new(value.x as i32, value.y as i32)
    }
}

impl const From<(i32, i32)> for Point {
    fn from(value: (i32, i32)) -> Self {
        Self::new(value.0, value.1)
    }
}

impl<const X: usize, const Y: usize, T> const IndexMut<Point> for [[T; Y]; X] {
    fn index_mut(&mut self, index: Point) -> &mut Self::Output {
        &mut self[index.y as usize][index.x as usize]
    }
}

impl<const X: usize, const Y: usize, T> const Index<Point> for [[T; Y]; X] {
    type Output = T;

    fn index(&self, index: Point) -> &Self::Output {
        &self[index.y as usize][index.x as usize]
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;

    #[test]
    fn test_new() {
        let point = Point::new(1, 2);

        assert_eq!(point, Point { x: 1, y: 2 });
    }

    #[test]
    fn test_rotated() {
        let point = Point::new(2, 4);
        let offset = Point::new(0, 1);
        let rotated = point.rotated(offset);

        assert_eq!(rotated, Point::new(-4, 3));
    }

    #[test]
    fn test_scaled() {
        let point = Point::new(4, 3);
        let scaled = point.scaled(2);

        assert_eq!(scaled, Point::new(8, 6));
    }

    #[test_case(Point::new(-1, 0), Size::new(3, 2), false)]
    #[test_case(Point::new(0, -1),Size::new(1, 2), false)]
    #[test_case(Point::new(4, 3), Size::new(5, 3), false)]
    #[test_case(Point::new(3, 6), Size::new(3, 7), false)]
    #[test_case(Point::new(0, 0), Size::new(1, 3), true)]
    #[test_case(Point::new(3, 4), Size::new(4, 5), true)]
    fn test_is_in_bounds(pos: Point, size: Size, valid: bool) {
        assert_eq!(pos.is_in_bounds(size), valid);
    }

    #[test]
    fn test_neg() {
        let point = Point::new(1, -1);

        assert_eq!(-point, Point::new(-1, 1));
    }

    #[test]
    fn test_add() {
        let point1 = Point::new(1, 2);
        let point2 = Point::new(7, 5);

        assert_eq!(point1 + point2, Point::new(8, 7));
    }

    #[test]
    fn test_add_assign() {
        let mut point1 = Point::new(1, 2);
        let point2 = Point::new(7, 5);
        point1 += point2;

        assert_eq!(point1, Point::new(8, 7));
    }

    #[test]
    fn test_sub() {
        let point1 = Point::new(5, 9);
        let point2 = Point::new(1, 3);

        assert_eq!(point1 - point2, Point::new(4, 6));
    }

    #[test]
    fn test_sub_assign() {
        let mut point1 = Point::new(5, 9);
        let point2 = Point::new(1, 3);
        point1 -= point2;

        assert_eq!(point1, Point::new(4, 6));
    }
}
