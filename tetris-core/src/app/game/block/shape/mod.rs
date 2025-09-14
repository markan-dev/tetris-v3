use crate::math::Vec2I;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockShape<const POINT_C: usize> {
    pub points: [Vec2I; POINT_C],
    pub rotation_offset: Vec2I,
}

impl<const POINT_C: usize> BlockShape<POINT_C> {
    #[must_use]
    pub const fn new(points: [Vec2I; POINT_C], rotation_offset: Vec2I) -> Self {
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
    use crate::points;

    #[test]
    fn test_new() {
        let points = points![(1, 2), (3, 4)];
        let rotation_offset = Vec2I::new(0, 1);
        let shape = BlockShape::new(points, rotation_offset);

        let expected = BlockShape {
            points,
            rotation_offset,
        };

        assert_eq!(shape, expected);
    }
}
