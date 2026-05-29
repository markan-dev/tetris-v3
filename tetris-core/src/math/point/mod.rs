use core::ops::{Add, AddAssign, Index, IndexMut, Neg, Sub, SubAssign};

use super::Size;
use crate::math::Translate;

#[derive_const(Clone, PartialEq, Eq)]
#[derive(Debug, Copy, Hash, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const DOWN: Self = Self::new(0, 1);
    pub const LEFT: Self = Self::new(-1, 0);
    pub const MAX: Self = Self::from(i32::MAX);
    pub const MIN: Self = Self::from(i32::MIN);
    pub const ONE: Self = Self::from(1);
    pub const RIGHT: Self = Self::new(1, 0);
    pub const UP: Self = Self::new(0, -1);
    pub const ZERO: Self = Self::from(0);

    #[must_use]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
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
    pub const fn clamp(self, min: Self, max: Self) -> Self {
        self.max(min).min(max)
    }
}

impl const Translate for Point {
    fn translated(self, offset: Point) -> Self {
        self + offset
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
        Self::new(value.width as i32, value.height as i32)
    }
}

impl const From<i32> for Point {
    fn from(value: i32) -> Self {
        Self::new(value, value)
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

    #[test_case(1, 2, Point::new(1, 2); "both positive")]
    #[test_case(-3, 5, Point::new(-3, 5); "x negative")]
    #[test_case(2, -1, Point::new(2, -1); "y negative")]
    #[test_case(-4, -2, Point::new(-4, -2); "both negative")]
    #[test_case(0, 0, Point::new(0, 0); "zero")]
    fn test_new(x: i32, y: i32, expected: Point) {
        assert_eq!(Point::new(x, y), expected);
    }

    #[test_case(
        Point::new(2, 4),
        Point::new(0, 1),
        Point::new(-4, 3);
        "both positive"
    )]
    #[test_case(
        Point::new(-3, 1),
        Point::new(2, 3),
        Point::new(1, 0);
        "x negative"
    )]
    #[test_case(
        Point::new(5, -1),
        Point::new(-1, 0),
        Point::new(0, 5);
        "y negative"
    )]
    #[test_case(
        Point::new(-2, -3),
        Point::new(1, 2),
        Point::new(4, 0);
        "both negative"
    )]
    #[test_case(
        Point::new(0, 0),
        Point::new(0, 0),
        Point::new(0, 0);
        "zero"
    )]
    fn test_rotated(point: Point, offset: Point, expected: Point) {
        assert_eq!(point.rotated(offset), expected);
    }

    #[test_case(Point::new(4, 3), 2, Point::new(8, 6); "both positive")]
    #[test_case(Point::new(1, -5), 3, Point::new(3, -15); "y negative")]
    #[test_case(Point::new(-2, 7), 1, Point::new(-2, 7); "x negative")]
    #[test_case(Point::new(-6, -4), 2, Point::new(-12, -8); "both negative")]
    #[test_case(Point::new(0, 0), 1, Point::new(0, 0); "zero")]
    fn test_scaled(point: Point, scale: usize, expected: Point) {
        assert_eq!(point.scaled(scale), expected);
    }

    #[test_case(
        Point::new(3, -2),
        Point::new(1, 4),
        Point::new(1, -2)
    )]
    #[test_case(
        Point::new(1, 4),
        Point::new(3, -2),
        Point::new(1, -2)
    )]
    #[test_case(
        Point::new(-1, -1),
        Point::new(2, 0),
        Point::new(-1, -1)
    )]
    #[test_case(
        Point::new(5, 5),
        Point::new(5, -6),
        Point::new(5, -6)
    )]
    fn test_min(a: Point, b: Point, expected: Point) {
        assert_eq!(a.min(b), expected);
    }

    #[test_case(
        Point::new(3, -2),
        Point::new(1, 4),
        Point::new(3, 4)
    )]
    #[test_case(
        Point::new(1, 4),
        Point::new(3, -2),
        Point::new(3, 4)
    )]
    #[test_case(
        Point::new(-1, -1),
        Point::new(2, 0),
        Point::new(2, 0)
    )]
    #[test_case(
        Point::new(5, 5),
        Point::new(5, -6),
        Point::new(5, 5)
    )]
    fn test_max(a: Point, b: Point, expected: Point) {
        assert_eq!(a.max(b), expected);
    }

    #[test_case(
        Point::new(0, 0),
        Point::new(-5, -5),
        Point::new(5, 5),
        Point::new(0, 0);
        "within bounds"
    )]
    #[test_case(
        Point::new(-10, 2),
        Point::new(-5, 0),
        Point::new(5, 5),
        Point::new(-5, 2);
        "x low"
    )]
    #[test_case(
        Point::new(10, 2),
        Point::new(-5, 0),
        Point::new(5, 5),
        Point::new(5, 2);
        "x high"
    )]
    #[test_case(
        Point::new(2, -10),
        Point::new(0, -5),
        Point::new(5, 5),
        Point::new(2, -5);
        "y low"
    )]
    #[test_case(
        Point::new(2, 10),
        Point::new(0, -5),
        Point::new(5, 5),
        Point::new(2, 5);
        "y high"
    )]
    #[test_case(
        Point::new(-10, -10),
        Point::new(-5, -5),
        Point::new(5, 5),
        Point::new(-5, -5);
        "both low"
    )]
    #[test_case(
        Point::new(10, 10),
        Point::new(-5, -5),
        Point::new(5, 5),
        Point::new(5, 5);
        "both high"
    )]
    fn test_clamp(value: Point, min: Point, max: Point, expected: Point) {
        assert_eq!(value.clamp(min, max), expected);
    }

    #[test_case((3, -4), Point::new(3, -4); "y negative")]
    #[test_case((-4, -1), Point::new(-4, -1); "both negative")]
    #[test_case((-7, 8), Point::new(-7, 8); "x negative")]
    #[test_case((0, 0), Point::new(0, 0); "zero")]
    #[test_case((1, 2), Point::new(1, 2); "both positive")]
    fn test_from_tuple(tuple: (i32, i32), expected: Point) {
        assert_eq!(Point::from(tuple), expected);
    }

    #[test_case(Size::new(3, 4), Point::new(3, 4); "both positive")]
    #[test_case(Size::new(0, 0), Point::new(0, 0); "zero")]
    fn test_from_size(size: Size, expected: Point) {
        assert_eq!(Point::from(size), expected);
    }

    #[test_case(1, Point::new(1, 1); "positive")]
    #[test_case(-3, Point::new(-3, -3); "negative")]
    #[test_case(0, Point::new(0, 0); "zero")]
    fn test_from_i32(i: i32, expected: Point) {
        assert_eq!(Point::from(i), expected);
    }

    #[test_case(Point::new(1, -1), Point::new(-1, 1); "y negative")]
    #[test_case(Point::new(-5, 4), Point::new(5, -4); "x negative")]
    #[test_case(Point::new(-2, -3), Point::new(2, 3); "both negative")]
    #[test_case(Point::new(0, 0), Point::new(0, 0); "zero")]
    #[test_case(Point::new(5, 2), Point::new(-5, -2); "positive")]
    fn test_neg(point: Point, expected: Point) {
        assert_eq!(-point, expected);
    }

    #[test_case(
        Point::new(1, 2),
        Point::new(7, 5),
        Point::new(8, 7);
        "both positive"
    )]
    #[test_case(
        Point::new(0, 0),
        Point::new(0, 0),
        Point::new(0, 0);
        "zero"
    )]
    #[test_case(
        Point::new(-3, 4),
        Point::new(-8, 2),
        Point::new(-11, 6);
        "x negative"
    )]
    #[test_case(
        Point::new(10, -2),
        Point::new(3, -4),
        Point::new(13, -6);
        "y negative"
    )]
    #[test_case(
        Point::new(-5, -7),
        Point::new(-2, -1),
        Point::new(-7, -8);
        "both negative"
    )]
    fn test_add(a: Point, b: Point, expected: Point) {
        assert_eq!(a + b, expected);
    }

    #[test_case(
        Point::new(1, 2),
        Point::new(7, 5),
        Point::new(8, 7);
        "both positive"
    )]
    #[test_case(
        Point::new(0, 0),
        Point::new(0, 0),
        Point::new(0, 0);
        "zero"
    )]
    #[test_case(
        Point::new(-3, 4),
        Point::new(-8, 2),
        Point::new(-11, 6);
        "x negative"
    )]
    #[test_case(
        Point::new(10, -2),
        Point::new(3, -4),
        Point::new(13, -6);
        "y negative"
    )]
    #[test_case(
        Point::new(-5, -7),
        Point::new(-2, -1),
        Point::new(-7, -8);
        "both negative"
    )]
    fn test_translated(point: Point, offset: Point, expected: Point) {
        assert_eq!(point.translated(offset), expected);
    }

    #[test_case(
        Point::new(1, 2),
        Point::new(7, 5),
        Point::new(8, 7);
        "both positive"
    )]
    #[test_case(
        Point::new(0, 0),
        Point::new(0, 0),
        Point::new(0, 0);
        "zero"
    )]
    #[test_case(
        Point::new(-3, 4),
        Point::new(-8, 2),
        Point::new(-11, 6);
        "x negative"
    )]
    #[test_case(
        Point::new(10, -2),
        Point::new(3, -4),
        Point::new(13, -6);
        "y negative"
    )]
    #[test_case(
        Point::new(-5, -7),
        Point::new(-2, -1),
        Point::new(-7, -8);
        "both negative"
    )]
    fn test_add_assign(mut a: Point, b: Point, expected: Point) {
        a += b;
        assert_eq!(a, expected);
    }

    #[test_case(
        Point::new(5, 9),
        Point::new(1, 3),
        Point::new(4, 6);
        "both positive"
    )]
    #[test_case(
        Point::new(0, 0),
        Point::new(0, 0),
        Point::new(0, 0);
        "zero"
    )]
    #[test_case(
        Point::new(-1, 4),
        Point::new(-2, 1),
        Point::new(1, 3);
        "x negative"
    )]
    #[test_case(
        Point::new(3, -6),
        Point::new(2, -7),
        Point::new(1, 1);
        "y negative"
    )]
    #[test_case(
        Point::new(-7, -2),
        Point::new(-3, -4),
        Point::new(-4, 2);
        "both negative"
    )]
    fn test_sub(a: Point, b: Point, expected: Point) {
        assert_eq!(a - b, expected);
    }

    #[test_case(
        Point::new(5, 9),
        Point::new(1, 3),
        Point::new(4, 6);
        "both positive"
    )]
    #[test_case(
        Point::new(0, 0),
        Point::new(0, 0),
        Point::new(0, 0);
        "zero"
    )]
    #[test_case(
        Point::new(-1, 4),
        Point::new(-2, 1),
        Point::new(1, 3);
        "x negative"
    )]
    #[test_case(
        Point::new(3, -6),
        Point::new(2, -7),
        Point::new(1, 1);
        "y negative"
    )]
    #[test_case(
        Point::new(-7, -2),
        Point::new(-3, -4),
        Point::new(-4, 2);
        "both negative"
    )]
    fn test_sub_assign(mut a: Point, b: Point, expected: Point) {
        a -= b;
        assert_eq!(a, expected);
    }

    #[test]
    fn test_index() {
        const GRID_SIZE: usize = 3;
        let mut grid = [[Point::ZERO; GRID_SIZE]; GRID_SIZE];
        for (y, row) in grid.iter_mut().enumerate() {
            for (x, cell) in row.iter_mut().enumerate() {
                *cell = Point::new(x as i32, y as i32);
            }
        }
        for y in 0..GRID_SIZE {
            for x in 0..GRID_SIZE {
                let position = Point::new(x as i32, y as i32);
                assert_eq!(grid[position], position);
            }
        }
    }
}
