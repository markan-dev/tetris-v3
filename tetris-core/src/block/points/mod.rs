use const_for::const_for;

use super::BlockShape;
use crate::Vec2I;
use crate::block::BlockId;
use crate::constants::MAX_BLOCK_ROTATION;

pub struct BlockPoints<const S: usize, const N: usize> {
    points: [[[Vec2I; S]; MAX_BLOCK_ROTATION]; N],
}

const fn rotate<const N: usize>(
    mut points: [Vec2I; N],
    offset: Vec2I,
) -> [Vec2I; N] {
    const_for!(i in 0..N => {
        points[i] = points[i].rotated(offset);
    });
    points
}

impl<const S: usize, const N: usize> BlockPoints<S, N> {
    #[must_use]
    pub const fn new(shapes: &[BlockShape<S>; N]) -> Self {
        Self {
            points: Self::create_points(shapes),
        }
    }

    #[must_use]
    pub const fn points(&self, id: BlockId, rotation: usize) -> &[Vec2I; S] {
        &self.points[id.0][rotation]
    }

    const fn create_points(
        shapes: &[BlockShape<S>; N],
    ) -> [[[Vec2I; S]; MAX_BLOCK_ROTATION]; N] {
        let mut points = [[[Vec2I::ZERO; S]; MAX_BLOCK_ROTATION]; N];
        const_for!(i in 0..N => {
            let mut shape_points = shapes[i].points;
            points[i][0] = shape_points;
            const_for!(rotation in 1..MAX_BLOCK_ROTATION => {
                shape_points = rotate(shape_points, shapes[i].rotation_offset);
                points[i][rotation] = shape_points;
            });
        });
        points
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
}
