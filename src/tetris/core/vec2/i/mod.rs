use std::ops::{Add, AddAssign, Sub, SubAssign};

use super::Vec2U;

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash, Default)]
pub struct Vec2I {
    pub x: i32,
    pub y: i32,
}

impl Vec2I {
    pub const DOWN: Self = Self::new(0, 1);
    pub const LEFT: Self = Self::new(-1, 0);
    pub const RIGHT: Self = Self::new(1, 0);
    pub const ZERO: Self = Self::new(0, 0);

    #[must_use]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub const fn rotated(self, offset: Self) -> Self {
        Self {
            x: -self.y + offset.x,
            y: self.x + offset.y,
        }
    }

    #[must_use]
    pub const fn scaled(self, scale: Self) -> Self {
        Self {
            x: self.x * scale.x,
            y: self.y * scale.y,
        }
    }
}

impl From<i32> for Vec2I {
    fn from(value: i32) -> Self {
        Self { x: value, y: value }
    }
}

#[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
impl From<Vec2U> for Vec2I {
    fn from(value: Vec2U) -> Self {
        Self {
            x: value.x as i32,
            y: value.y as i32,
        }
    }
}

impl Add for Vec2I {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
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
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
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
        let scale = Vec2I::new(2, 4);
        let scaled = vector.scaled(scale);

        assert_eq!(scaled, Vec2I::new(8, 12));
    }

    #[test]
    fn test_from_i32() {
        let vector = Vec2I::from(5);

        assert_eq!(vector, Vec2I { x: 5, y: 5 });
    }

    #[test]
    fn test_from_vec2u() {
        let vector = Vec2I::from(Vec2U::new(2, 3));

        assert_eq!(vector, Vec2I { x: 2, y: 3 });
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
