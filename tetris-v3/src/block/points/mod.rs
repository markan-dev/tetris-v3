mod block_id;
mod block_shape;

pub use block_id::*;
pub use block_shape::*;
use const_for::const_for;

use crate::math::Point;

pub const ROTATION_C: usize = 4;

#[derive(Debug, Clone)]
pub struct BlockPoints<const CUBE_C: usize, const BLOCK_C: usize> {
    points: [[[Point; CUBE_C]; ROTATION_C]; BLOCK_C],
}

#[must_use]
const fn rotate_points<const N: usize>(
    mut points: [Point; N],
    offset: Point,
) -> [Point; N] {
    const_for!(i in 0..N => {
        points[i] = points[i].rotated(offset);
    });
    points
}

impl<const CUBE_C: usize, const BLOCK_C: usize> BlockPoints<CUBE_C, BLOCK_C> {
    #[allow(clippy::needless_pass_by_value)]
    #[must_use]
    pub const fn new(shapes: [BlockShape<CUBE_C>; BLOCK_C]) -> Self {
        let mut points = [[[Point::ZERO; _]; _]; _];
        const_for!(i in 0..BLOCK_C => {
            let mut shape_points = shapes[i].points;
            points[i][0] = shape_points;
            const_for!(rotation in 1..ROTATION_C => {
                shape_points = rotate_points(shape_points, shapes[i].rotation_offset);
                points[i][rotation] = shape_points;
            });
        });
        Self { points }
    }

    #[must_use]
    pub const fn get(&self, id: BlockId, rotation: usize) -> &[Point; CUBE_C] {
        &self.points[id.0][rotation]
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;
    use crate::points;

    #[test_case(BlockId(1), 0, points![(3, 4)]; "id_1_rotation_0")]
    #[test_case(BlockId(1), 1, points![(-3, 3)]; "id_1_rotation_1")]
    #[test_case(BlockId(1), 2, points![(-2, -3)]; "id_1_rotation_2")]
    #[test_case(BlockId(1), 3, points![(4, -2)]; "id_1_rotation_3")]
    fn test_points(id: BlockId, rotation: usize, expected: [Point; 1]) {
        let blocks = BlockPoints::new([
            BlockShape::new([(1, 2)], Point::ZERO),
            BlockShape::new([(3, 4)], Point::new(1, 0)),
        ]);

        assert_eq!(blocks.get(id, rotation), &expected);
    }
}
