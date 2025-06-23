use core::ops::{Add, AddAssign, Sub, SubAssign};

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
    pub const fn translated(self, position: Vec2I) -> Self {
        self.as_vec2i().translated(position).as_vec2u()
    }

    #[must_use]
    pub const fn scaled(self, scale: usize) -> Self {
        Self::new(self.x * scale, self.y * scale)
    }

    #[must_use]
    pub const fn valid_position(&self, position: Vec2I) -> bool {
        position.x >= 0
            && position.y >= 0
            && (position.x as usize) < self.x
            && (position.y as usize) < self.y
    }

    #[must_use]
    pub const fn as_vec2i(self) -> Vec2I {
        Vec2I::new(self.x as i16, self.y as i16)
    }
}

impl Add for Vec2U {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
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
        Self::new(self.x - rhs.x, self.y - rhs.y)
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
    use test_case::test_case;

    use super::*;

    #[test]
    fn test_new() {
        let vec = Vec2U::new(1, 2);

        assert_eq!(vec, Vec2U { x: 1, y: 2 });
    }

    #[test]
    fn test_translated() {
        let vec = Vec2U::new(5, 2);
        let translated = vec.translated(Vec2I::new(2, 3));

        assert_eq!(translated, Vec2U::new(7, 5));
    }

    #[test]
    fn test_scaled() {
        let vec = Vec2U::new(4, 3);
        let scaled = vec.scaled(2);

        assert_eq!(scaled, Vec2U::new(8, 6));
    }

    #[test_case(Vec2I::new(-1, 0), false)]
    #[test_case(Vec2I::new(0, -1), false)]
    #[test_case(Vec2I::new(4, 3), false)]
    #[test_case(Vec2I::new(3, 6), false)]
    #[test_case(Vec2I::new(10, 12), false)]
    #[test_case(Vec2I::new(0, 0), true)]
    #[test_case(Vec2I::new(3, 4), true)]
    fn test_valid_position(position: Vec2I, valid: bool) {
        let vec = Vec2U::new(4, 6);

        assert_eq!(vec.valid_position(position), valid);
    }

    #[test]
    fn test_as_vec2i() {
        let vec = Vec2U::new(2, 3).as_vec2i();

        assert_eq!(vec, Vec2I::new(2, 3));
    }

    #[test]
    fn test_add() {
        let vec1 = Vec2U::new(1, 2);
        let vec2 = Vec2U::new(7, 5);

        assert_eq!(vec1 + vec2, Vec2U::new(8, 7));
    }

    #[test]
    fn test_add_assign() {
        let mut vec1 = Vec2U::new(1, 2);
        let vec2 = Vec2U::new(7, 5);
        vec1 += vec2;

        assert_eq!(vec1, Vec2U::new(8, 7));
    }

    #[test]
    fn test_sub() {
        let vec1 = Vec2U::new(5, 9);
        let vec2 = Vec2U::new(1, 3);

        assert_eq!(vec1 - vec2, Vec2U::new(4, 6));
    }

    #[test]
    fn test_sub_assign() {
        let mut vec1 = Vec2U::new(5, 9);
        let vec2 = Vec2U::new(1, 3);
        vec1 -= vec2;

        assert_eq!(vec1, Vec2U::new(4, 6));
    }
}
