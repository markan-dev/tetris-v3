use crate::tetris::Vector2I;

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

    use pretty_assertions::assert_eq;

    #[test]
    fn test_create_block_shape() {
        const POINTS: [Vector2I; 4] = [Vector2I::new(1, 2); 4];
        const ROTATION_OFFSET: Vector2I = Vector2I::new(0, 1);
        const SHAPE: BlockShape<4> =
            BlockShape::new(POINTS, Some(ROTATION_OFFSET));

        let expected = BlockShape {
            points: POINTS,
            rotation_offset: ROTATION_OFFSET,
        };
        assert_eq!(SHAPE, expected);
    }
}
