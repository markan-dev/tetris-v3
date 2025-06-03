use crate::core::Vec2I;

#[derive(Debug, PartialEq, Eq)]
pub struct BlockShape<const S: usize> {
    pub points: [Vec2I; S],
    pub rotation_offset: Vec2I,
}

impl<const S: usize> BlockShape<S> {
    #[must_use]
    pub const fn new(
        points: [Vec2I; S],
        rotation_offset: Option<Vec2I>,
    ) -> Self {
        Self {
            points,
            rotation_offset: match rotation_offset {
                Some(offset) => offset,
                None => Vec2I::ZERO,
            },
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
        let shape = BlockShape::new(points, Some(rotation_offset));

        let expected = BlockShape {
            points,
            rotation_offset,
        };

        assert_eq!(shape, expected);
    }
}
