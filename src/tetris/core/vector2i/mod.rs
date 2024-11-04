use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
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

    pub const fn create_points<const N: usize>(
        points: [(i32, i32); N],
    ) -> [Self; N] {
        let mut result = [Self::ZERO; N];
        let mut i = 0;
        while i < N {
            result[i] = Self::from_tuple(points[i]);
            i += 1;
        }
        result
    }

    pub const fn get_rotated_clockwise(self, offset: Vector2I) -> Self {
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

impl Sub for Vector2I {
    type Output = Vector2I;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Mul for Vector2I {
    type Output = Vector2I;

    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
        }
    }
}

impl Div for Vector2I {
    type Output = Vector2I;

    fn div(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x / rhs.x,
            y: self.y / rhs.y,
        }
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
    fn test_subtract_vector() {
        let vec1 = Vector2I::new(5, 9);
        let vec2 = Vector2I::new(1, 3);
        assert_eq!(vec1 - vec2, Vector2I::new(4, 6));
    }

    #[test]
    fn test_multiply_vector() {
        let vec1 = Vector2I::new(3, 4);
        let vec2 = Vector2I::new(0, 6);
        assert_eq!(vec1 * vec2, Vector2I::new(0, 24));
    }

    #[test]
    fn test_divide_vector() {
        let vec1 = Vector2I::new(6, 8);
        let vec2 = Vector2I::new(4, 2);
        assert_eq!(vec1 / vec2, Vector2I::new(1, 4));
    }

    #[test]
    fn test_rotate_clockwise() {
        const VECTOR: Vector2I = Vector2I::new(2, 4);
        const OFFSET: Vector2I = Vector2I::new(0, 1);
        const ROTATED_VEC: Vector2I = VECTOR.get_rotated_clockwise(OFFSET);

        assert_eq!(ROTATED_VEC, Vector2I::new(-4, 3));
    }

    #[test]
    fn test_from_tuple() {
        const VECTOR: Vector2I = Vector2I::from_tuple((5, 8));

        assert_eq!(VECTOR, Vector2I::new(5, 8));
    }

    #[test]
    fn test_create_points() {
        const POINTS: [Vector2I; 3] =
            Vector2I::create_points([(1, 2), (3, 4), (5, 6)]);

        let expected = [
            Vector2I::new(1, 2),
            Vector2I::new(3, 4),
            Vector2I::new(5, 6),
        ];
        assert_eq!(POINTS, expected);
    }
}
