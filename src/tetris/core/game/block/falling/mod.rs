use super::BlockId;
use crate::core::Vec2I;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct FallingBlock<const N: usize> {
    pub points: [Vec2I; N],
    pub id: BlockId,
    pub position: Vec2I,
    pub rotation: usize,
}

impl<const N: usize> FallingBlock<N> {
    #[must_use]
    pub const fn new(id: BlockId, points: [Vec2I; N], position: Vec2I) -> Self {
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
            points: [Vec2I::default(); N],
            position: Vec2I::default(),
            rotation: 0,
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
        let id = BlockId(2);
        let points = points![(1, 2), (3, 4)];
        let position = Vec2I::new(2, 7);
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
