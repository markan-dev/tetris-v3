use core::ops::{Add, AddAssign, Neg, Sub, SubAssign};

use super::Vec2U;

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash, Default)]
pub struct Vec2I {
    pub x: i16,
    pub y: i16,
}

impl Vec2I {
    pub const DOWN: Self = Self::new(0, 1);
    pub const LEFT: Self = Self::new(-1, 0);
    pub const RIGHT: Self = Self::new(1, 0);
    pub const ZERO: Self = Self::new(0, 0);

    #[must_use]
    pub const fn new(x: i16, y: i16) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub const fn rotated(self, offset: Self) -> Self {
        Self::new(-self.y + offset.x, self.x + offset.y)
    }

    #[must_use]
    pub const fn translated(self, position: Self) -> Self {
        Self::new(self.x + position.x, self.y + position.y)
    }

    #[must_use]
    pub const fn scaled(self, scale: usize) -> Self {
        self.as_vec2u().scaled(scale).as_vec2i()
    }

    #[must_use]
    pub const fn as_vec2u(self) -> Vec2U {
        assert!(
            (self.x >= 0 && self.y >= 0),
            "Coordinates must be non-negative"
        );
        Vec2U::new(self.x as usize, self.y as usize)
    }
}

impl From<i16> for Vec2I {
    fn from(value: i16) -> Self {
        Self { x: value, y: value }
    }
}

impl Neg for Vec2I {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::new(-self.x, -self.y)
    }
}

impl Add for Vec2I {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl AddAssign for Vec2I {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Vec2I {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl SubAssign for Vec2I {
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
        let vector = Vec2I::new(1, 2);

        assert_eq!(vector, Vec2I { x: 1, y: 2 });
    }

    #[test]
    fn test_rotated() {
        let vector = Vec2I::new(2, 4);
        let offset = Vec2I::new(0, 1);
        let rotated = vector.rotated(offset);

        assert_eq!(rotated, Vec2I::new(-4, 3));
    }

    #[test]
    fn test_scaled() {
        let vector = Vec2I::new(4, 3);
        let scaled = vector.scaled(2);

        assert_eq!(scaled, Vec2I::new(8, 6));
    }

    #[test]
    fn test_from_i16() {
        let vector = Vec2I::from(5);

        assert_eq!(vector, Vec2I { x: 5, y: 5 });
    }

    #[test]
    fn test_as_vec2u() {
        let vector = Vec2I::new(2, 3).as_vec2u();

        assert_eq!(vector, Vec2U::new(2, 3));
    }

    #[test]
    fn test_add_vector() {
        let vec1 = Vec2I::new(1, 2);
        let vec2 = Vec2I::new(7, 5);

        assert_eq!(vec1 + vec2, Vec2I::new(8, 7));
    }

    #[test]
    fn test_add_assign_vector() {
        let mut vec1 = Vec2I::new(1, 2);
        let vec2 = Vec2I::new(7, 5);
        vec1 += vec2;

        assert_eq!(vec1, Vec2I::new(8, 7));
    }

    #[test]
    fn test_sub_vector() {
        let vec1 = Vec2I::new(5, 9);
        let vec2 = Vec2I::new(1, 3);

        assert_eq!(vec1 - vec2, Vec2I::new(4, 6));
    }

    #[test]
    fn test_sub_assign_vector() {
        let mut vec1 = Vec2I::new(5, 9);
        let vec2 = Vec2I::new(1, 3);
        vec1 -= vec2;

        assert_eq!(vec1, Vec2I::new(4, 6));
    }
}
