use crate::tetris::core::Vector2I;

#[derive(Debug, PartialEq, Eq)]
pub struct BlockShape<const S: usize> {
    pub points: [Vector2I; S],
    pub rotation_offset: Vector2I,
}

impl<const S: usize> BlockShape<S> {
    pub const fn new(
        points: [Vector2I; S],
        rotation_offset: Option<Vector2I>,
    ) -> Self {
        Self {
            points,
            rotation_offset: match rotation_offset {
                Some(offset) => offset,
                None => Vector2I::ZERO,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::tetris::core::create_points;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_new() {
        const POINTS: [Vector2I; 2] = create_points([(1, 2), (3, 4)]);
        const ROTATION_OFFSET: Vector2I = Vector2I::new(0, 1);
        const SHAPE: BlockShape<2> =
            BlockShape::new(POINTS, Some(ROTATION_OFFSET));

        let expected = BlockShape {
            points: POINTS,
            rotation_offset: ROTATION_OFFSET,
        };
        assert_eq!(SHAPE, expected);
    }
}
