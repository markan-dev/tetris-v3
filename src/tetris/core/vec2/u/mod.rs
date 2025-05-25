use std::ops::{Add, AddAssign, Sub, SubAssign};

use super::Vec2I;

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash, Default)]
pub struct Vec2U {
    pub x: usize,
    pub y: usize,
}

impl Vec2U {
    pub const ZERO: Self = Self::new(0, 0);

    #[must_use]
    pub const fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub const fn scaled(self, scale: Self) -> Self {
        Self {
            x: self.x * scale.x,
            y: self.y * scale.y,
        }
    }
}

impl From<usize> for Vec2U {
    fn from(value: usize) -> Self {
        Self { x: value, y: value }
    }
}

#[allow(clippy::cast_sign_loss)]
impl From<Vec2I> for Vec2U {
    fn from(value: Vec2I) -> Self {
        Self {
            x: value.x as usize,
            y: value.y as usize,
        }
    }
}

impl Add for Vec2U {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl AddAssign for Vec2U {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Vec2U {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl SubAssign for Vec2U {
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
        let vector = Vec2U::new(1, 2);

        assert_eq!(vector, Vec2U { x: 1, y: 2 });
    }

    #[test]
    fn test_scaled() {
        let vector = Vec2U::new(4, 3);
        let scale = Vec2U::new(2, 4);
        let scaled = vector.scaled(scale);

        assert_eq!(scaled, Vec2U::new(8, 12));
    }

    #[test]
    fn test_from_usize() {
        let vector = Vec2U::from(5);

        assert_eq!(vector, Vec2U { x: 5, y: 5 });
    }

    #[test]
    fn test_from_vec2i() {
        let vector = Vec2U::from(Vec2I::new(2, 3));

        assert_eq!(vector, Vec2U { x: 2, y: 3 });
    }

    #[test]
    fn test_add_vector() {
        let vec1 = Vec2U::new(1, 2);
        let vec2 = Vec2U::new(7, 5);

        assert_eq!(vec1 + vec2, Vec2U::new(8, 7));
    }

    #[test]
    fn test_add_assign_vector() {
        let mut vec1 = Vec2U::new(1, 2);
        let vec2 = Vec2U::new(7, 5);
        vec1 += vec2;

        assert_eq!(vec1, Vec2U::new(8, 7));
    }

    #[test]
    fn test_sub_vector() {
        let vec1 = Vec2U::new(5, 9);
        let vec2 = Vec2U::new(1, 3);

        assert_eq!(vec1 - vec2, Vec2U::new(4, 6));
    }

    #[test]
    fn test_sub_assign_vector() {
        let mut vec1 = Vec2U::new(5, 9);
        let vec2 = Vec2U::new(1, 3);
        vec1 -= vec2;

        assert_eq!(vec1, Vec2U::new(4, 6));
    }
}
