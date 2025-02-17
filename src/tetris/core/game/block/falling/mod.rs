use super::BlockId;
use crate::core::vector2i::Vector2I;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct FallingBlock<const N: usize> {
    pub points: [Vector2I; N],
    pub id: BlockId,
    pub position: Vector2I,
    pub rotation: usize,
}

impl<const N: usize> FallingBlock<N> {
    #[must_use]
    pub const fn new(
        id: BlockId,
        points: [Vector2I; N],
        position: Vector2I,
    ) -> Self {
        Self {
            id,
            points,
            position,
            rotation: 0,
        }
    }
}

impl<const N: usize> Default for FallingBlock<N> {
    fn default() -> Self {
        Self {
            id: BlockId::default(),
            points: [Vector2I::default(); N],
            position: Vector2I::default(),
            rotation: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::core::utils::create_points;

    #[test]
    fn test_new() {
        let id = BlockId(2);
        let points = create_points([(1, 2), (3, 4)]);
        let position = (2, 7).into();
        let falling_block = FallingBlock::new(id, points, position);

        let expected_falling_block = FallingBlock {
            points,
            id,
            position,
            rotation: 0,
        };
        assert_eq!(falling_block, expected_falling_block);
    }
}
