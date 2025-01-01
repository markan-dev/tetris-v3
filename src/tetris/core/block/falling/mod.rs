use super::name::BlockName;
use crate::tetris::core::vector2i::Vector2I;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct FallingBlock<const N: usize> {
    pub points: [Vector2I; N],
    pub name: BlockName,
    pub position: Vector2I,
    pub rotation: usize,
}

impl<const N: usize> FallingBlock<N> {
    #[must_use]
    pub const fn new(
        name: BlockName,
        points: [Vector2I; N],
        position: Vector2I,
    ) -> Self {
        Self {
            name,
            points,
            position,
            rotation: 0,
        }
    }
}

impl<const N: usize> Default for FallingBlock<N> {
    fn default() -> Self {
        Self {
            name: BlockName::default(),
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
    use crate::tetris::core::utils::create_points;

    #[test]
    fn test_new() {
        let name = BlockName::Z;
        let points = create_points([(1, 2), (3, 4)]);
        let position = Vector2I::new(2, 7);
        let falling_block = FallingBlock::new(name, points, position);

        let expected_falling_block = FallingBlock {
            points,
            name,
            position,
            rotation: 0,
        };
        assert_eq!(falling_block, expected_falling_block);
    }
}
