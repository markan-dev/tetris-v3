use const_for::const_for;

use crate::core::math::Point;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockShape<const POINT_C: usize> {
    pub points: [Point; POINT_C],
    pub rotation_offset: Point,
}

impl<const POINT_C: usize> BlockShape<POINT_C> {
    #[must_use]
    pub const fn new(
        shape: [(i32, i32); POINT_C],
        rotation_offset: Point,
    ) -> Self {
        let mut points = [Point::ZERO; POINT_C];
        const_for!(i in 0..POINT_C => {
            points[i] = Point::from(shape[i]);
        });
        Self {
            points,
            rotation_offset,
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn test_new() {
        let shape = [(1, 2), (3, 4)];
        let rotation_offset = Point::new(0, 1);
        let block_shape = BlockShape::new(shape, rotation_offset);

        let points = shape.map(Point::from);
        let expected = BlockShape {
            points,
            rotation_offset,
        };

        assert_eq!(block_shape, expected);
    }
}
