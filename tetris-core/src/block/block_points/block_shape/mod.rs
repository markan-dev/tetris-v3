use crate::const_for;
use crate::math::Vec2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockShape<const POINT_C: usize> {
    pub points: [Vec2; POINT_C],
    pub rotation_offset: Vec2,
}

impl<const POINT_C: usize> BlockShape<POINT_C> {
    #[must_use]
    pub const fn new(
        shape: [(i32, i32); POINT_C],
        rotation_offset: Vec2,
    ) -> Self {
        let mut points = [Vec2::ZERO; POINT_C];
        const_for!(i in 0..POINT_C => {
            points[i] = Vec2::from(shape[i]);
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
        let rotation_offset = Vec2::new(0, 1);
        let block_shape = BlockShape::new(shape, rotation_offset);

        let points = shape.map(Vec2::from);
        let expected = BlockShape {
            points,
            rotation_offset,
        };

        assert_eq!(block_shape, expected);
    }
}
