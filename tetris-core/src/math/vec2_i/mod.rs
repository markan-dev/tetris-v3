use core::ops::{Add, AddAssign, Neg, Sub, SubAssign};

use super::Vec2U;

#[derive_const(PartialEq, Eq)]
#[derive(Debug, Clone, Copy, Hash, Default)]
pub struct Vec2I {
    pub x: i32,
    pub y: i32,
}

impl Vec2I {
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
    pub const fn positive_part(self) -> Self {
        self.max(Self::ZERO)
    }

    #[must_use]
    pub const fn negative_part(self) -> Self {
        self.min(Self::ZERO)
    }

    #[must_use]
    pub const fn as_vec2u(self) -> Vec2U {
        assert!(
            self.x >= 0 && self.y >= 0,
            "Coordinates must be non-negative"
        );
        Vec2U::new(self.x as usize, self.y as usize)
    }
}

impl const Neg for Vec2I {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::new(-self.x, -self.y)
    }
}

impl const Add for Vec2I {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl const AddAssign for Vec2I {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl const Sub for Vec2I {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl const SubAssign for Vec2I {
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
        let vec = Vec2I::new(1, 2);

        assert_eq!(vec, Vec2I { x: 1, y: 2 });
    }

    #[test]
    fn test_rotated() {
        let vec = Vec2I::new(2, 4);
        let offset = Vec2I::new(0, 1);
        let rotated = vec.rotated(offset);

        assert_eq!(rotated, Vec2I::new(-4, 3));
    }

    #[test]
    fn test_scaled() {
        let vec = Vec2I::new(4, 3);
        let scaled = vec.scaled(2);

        assert_eq!(scaled, Vec2I::new(8, 6));
    }

    #[test]
    fn test_as_vec2u() {
        let vec = Vec2I::new(2, 3).as_vec2u();

        assert_eq!(vec, Vec2U::new(2, 3));
    }

    #[test]
    fn test_neg() {
        let vec = Vec2I::new(1, -1);

        assert_eq!(-vec, Vec2I::new(-1, 1));
    }

    #[test]
    fn test_add() {
        let vec1 = Vec2I::new(1, 2);
        let vec2 = Vec2I::new(7, 5);

        assert_eq!(vec1 + vec2, Vec2I::new(8, 7));
    }

    #[test]
    fn test_add_assign() {
        let mut vec1 = Vec2I::new(1, 2);
        let vec2 = Vec2I::new(7, 5);
        vec1 += vec2;

        assert_eq!(vec1, Vec2I::new(8, 7));
    }

    #[test]
    fn test_sub() {
        let vec1 = Vec2I::new(5, 9);
        let vec2 = Vec2I::new(1, 3);

        assert_eq!(vec1 - vec2, Vec2I::new(4, 6));
    }

    #[test]
    fn test_sub_assign() {
        let mut vec1 = Vec2I::new(5, 9);
        let vec2 = Vec2I::new(1, 3);
        vec1 -= vec2;

        assert_eq!(vec1, Vec2I::new(4, 6));
    }
}
