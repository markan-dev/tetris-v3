use std::ops::{Add, AddAssign, Div, Mul, Sub, SubAssign};

#[derive(Debug, PartialEq, Eq, Clone, Copy, Default, PartialOrd, Ord)]
pub struct Vector2I {
    pub x: i32,
    pub y: i32,
}

impl Vector2I {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub const fn from_tuple(tuple: (i32, i32)) -> Self {
        Self {
            x: tuple.0,
            y: tuple.1,
        }
    }

    pub const fn get_rotated_clockwise(&self, offset: &Vector2I) -> Self {
        Self {
            x: -self.y + offset.x,
            y: self.x + offset.y,
        }
    }

    pub const ZERO: Vector2I = Self::new(0, 0);
    pub const LEFT: Vector2I = Self::new(-1, 0);
    pub const RIGHT: Vector2I = Self::new(1, 0);
    pub const TOP: Vector2I = Self::new(0, 1);
    pub const BOTTOM: Vector2I = Self::new(0, -1);
}

impl Add for Vector2I {
    type Output = Vector2I;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl AddAssign for Vector2I {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Vector2I {
    type Output = Vector2I;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl SubAssign for Vector2I {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_create_vector() {
        const VECTOR: Vector2I = Vector2I::new(1, 2);

        assert_eq!(VECTOR, Vector2I { x: 1, y: 2 });
    }

    #[test]
    fn test_add_vector() {
        let vec1 = Vector2I::new(1, 2);
        let vec2 = Vector2I::new(7, 5);
        assert_eq!(vec1 + vec2, Vector2I::new(8, 7));
    }

    #[test]
    fn test_add_assign_vector() {
        let mut vec1 = Vector2I::new(1, 2);
        let vec2 = Vector2I::new(7, 5);
        vec1 += vec2;
        assert_eq!(vec1, Vector2I::new(8, 7));
    }

    #[test]
    fn test_sub_vector() {
        let vec1 = Vector2I::new(5, 9);
        let vec2 = Vector2I::new(1, 3);
        assert_eq!(vec1 - vec2, Vector2I::new(4, 6));
    }

    #[test]
    fn test_sub_assign_vector() {
        let mut vec1 = Vector2I::new(5, 9);
        let vec2 = Vector2I::new(1, 3);
        vec1 -= vec2;

        assert_eq!(vec1, Vector2I::new(4, 6));
    }

    #[test]
    fn test_rotate_clockwise() {
        const VECTOR: Vector2I = Vector2I::new(2, 4);
        const OFFSET: &Vector2I = &Vector2I::new(0, 1);
        const ROTATED_VEC: Vector2I = VECTOR.get_rotated_clockwise(OFFSET);

        assert_eq!(ROTATED_VEC, Vector2I::new(-4, 3));
    }

    #[test]
    fn test_from_tuple() {
        const VECTOR: Vector2I = Vector2I::from_tuple((5, 8));

        assert_eq!(VECTOR, Vector2I::new(5, 8));
    }
}
