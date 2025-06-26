use const_for::const_for;

use super::BlockShape;
use crate::Vec2I;
use crate::block::BlockId;
use crate::constants::MAX_BLOCK_ROTATION;

pub struct BlockPoints<const S: usize, const N: usize> {
    points: [[[Vec2I; S]; MAX_BLOCK_ROTATION]; N],
}

#[must_use]
const fn rotate<const N: usize>(
    points: &[Vec2I; N],
    offset: Vec2I,
) -> [Vec2I; N] {
    let mut rotated = [Vec2I::ZERO; N];
    const_for!(i in 0..N => {
        rotated[i] = points[i].rotated(offset);
    });
    rotated
}

impl<const S: usize, const N: usize> BlockPoints<S, N> {
    #[must_use]
    pub const fn new(block_shapes: &[BlockShape<S>; N]) -> Self {
        Self {
            points: Self::create_points(block_shapes),
        }
    }

    #[must_use]
    pub const fn points(&self, id: BlockId, rotation: usize) -> &[Vec2I; S] {
        &self.points[id.0][rotation]
    }

    const fn create_points(
        block_shapes: &[BlockShape<S>; N],
    ) -> [[[Vec2I; S]; MAX_BLOCK_ROTATION]; N] {
        let mut points = [[[Vec2I::ZERO; S]; MAX_BLOCK_ROTATION]; N];
        const_for!(i in 0..N => {
            points[i] = Self::create_all_rotations(&block_shapes[i]);
        });
        points
    }

    const fn create_all_rotations(
        shape: &BlockShape<S>,
    ) -> [[Vec2I; S]; MAX_BLOCK_ROTATION] {
        let mut all_rotations = [[Vec2I::ZERO; S]; MAX_BLOCK_ROTATION];
        let mut points = shape.points;
        const_for!(i in 0..MAX_BLOCK_ROTATION => {
            all_rotations[i] = points;
            points = rotate(&points, shape.rotation_offset);
        });
        all_rotations
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;
    use crate::block::BlockId;
    use crate::points;

    #[test_case(BlockId(1), 0, points![(3, 4)]; "id_1_rotation_0")]
    #[test_case(BlockId(1), 1, points![(-3, 3)]; "id_1_rotation_1")]
    #[test_case(BlockId(1), 2, points![(-2, -3)]; "id_1_rotation_2")]
    #[test_case(BlockId(1), 3, points![(4, -2)]; "id_1_rotation_3")]
    fn test_points(id: BlockId, rotation: usize, expected: [Vec2I; 1]) {
        let blocks = BlockPoints::new(&[
            BlockShape::new(points![(1, 2)], None),
            BlockShape::new(points![(3, 4)], Some(Vec2I::new(1, 0))),
        ]);

        assert_eq!(blocks.points(id, rotation), &expected);
    }

    #[test]
    fn test_rotate() {
        let rotated_points =
            rotate(&points![(1, 2), (3, 4), (5, 6)], Vec2I::new(0, 1));

        let expected = points![(-2, 2), (-4, 4), (-6, 6)];

        assert_eq!(rotated_points, expected);
    }
}
