use thiserror::Error;

use super::BlockShape;
use crate::core::Vec2I;
use crate::core::block::{BlockId, BlockYRange};

pub const MAX_BLOCK_ROTATION: usize = 4;

#[derive(Error, Debug, PartialEq, Eq)]
pub enum BlockPointsError {
    #[error("Points of brick with id {0:?} and rotation {1} do not exist")]
    GetPoints(BlockId, usize),
    #[error("YRange of brick with id {0:?} does not exist")]
    GetYRange(BlockId),
}

pub struct BlockPoints<const S: usize, const N: usize> {
    points: [[[Vec2I; S]; MAX_BLOCK_ROTATION]; N],
    y_ranges: [BlockYRange; N],
}

#[must_use]
const fn rotate<const N: usize>(
    points: &[Vec2I; N],
    offset: Vec2I,
) -> [Vec2I; N] {
    let mut rotated = [Vec2I::ZERO; N];
    let mut i = 0;
    while i < N {
        rotated[i] = points[i].rotated(offset);
        i += 1;
    }
    rotated
}

impl<const S: usize, const N: usize> BlockPoints<S, N> {
    #[must_use]
    pub const fn new(block_shapes: &[BlockShape<S>; N]) -> Self {
        Self {
            points: Self::create_points(block_shapes),
            y_ranges: Self::create_y_ranges(block_shapes),
        }
    }

    pub fn points(
        &self,
        id: BlockId,
        rotation: usize,
    ) -> Result<&[Vec2I; S], BlockPointsError> {
        self.optional_points(id.0, rotation)
            .ok_or(BlockPointsError::GetPoints(id, rotation))
    }

    fn optional_points(
        &self,
        index: usize,
        rotation: usize,
    ) -> Option<&[Vec2I; S]> {
        self.points.get(index)?.get(rotation)
    }

    pub fn y_range(
        &self,
        id: BlockId,
    ) -> Result<&BlockYRange, BlockPointsError> {
        self.y_ranges
            .get(id.0)
            .ok_or(BlockPointsError::GetYRange(id))
    }

    const fn create_y_ranges(
        block_shapes: &[BlockShape<S>; N],
    ) -> [BlockYRange; N] {
        let mut y_ranges = [BlockYRange::ZERO; N];
        let mut i = 0;
        while i < N {
            y_ranges[i] = BlockYRange::from_points(&block_shapes[i].points);
            i += 1;
        }
        y_ranges
    }

    const fn create_points(
        block_shapes: &[BlockShape<S>; N],
    ) -> [[[Vec2I; S]; MAX_BLOCK_ROTATION]; N] {
        let mut points = [[[Vec2I::ZERO; S]; MAX_BLOCK_ROTATION]; N];
        let mut i = 0;
        while i < N {
            points[i] = Self::create_all_rotations(&block_shapes[i]);
            i += 1;
        }
        points
    }

    const fn create_all_rotations(
        shape: &BlockShape<S>,
    ) -> [[Vec2I; S]; MAX_BLOCK_ROTATION] {
        let mut all_rotations = [[Vec2I::ZERO; S]; MAX_BLOCK_ROTATION];
        let mut points = shape.points;
        let mut i = 0;
        while i < MAX_BLOCK_ROTATION {
            all_rotations[i] = points;
            points = rotate(&points, shape.rotation_offset);
            i += 1;
        }
        all_rotations
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;
    use crate::core::block::BlockId;
    use crate::points;

    #[test_case(BlockId(1), 0, &Ok(points![(3, 4)]); "id_1_rotation_0")]
    #[test_case(BlockId(1), 1, &Ok(points![(-3, 3)]); "id_1_rotation_1")]
    #[test_case(BlockId(1), 2, &Ok(points![(-2, -3)]); "id_1_rotation_2")]
    #[test_case(BlockId(1), 3, &Ok(points![(4, -2)]); "id_1_rotation_3")]
    #[test_case(
        BlockId(1),
        4,
        &Err(BlockPointsError::GetPoints(BlockId(1), 4));
        "id_1_rotation_4"
    )]
    #[test_case(
        BlockId(2),
        0,
        &Err(BlockPointsError::GetPoints(BlockId(2), 0));
        "id_2_rotation_0"
    )]
    fn test_points(
        id: BlockId,
        rotation: usize,
        expected: &Result<[Vec2I; 1], BlockPointsError>,
    ) {
        let blocks = BlockPoints::new(&[
            BlockShape::new(points![(1, 2)], None),
            BlockShape::new(points![(3, 4)], Some(Vec2I::new(1, 0))),
        ]);

        assert_eq!(&blocks.points(id, rotation).cloned(), expected);
    }

    #[test_case(BlockId(0), &Ok(BlockYRange { min: 0, max: 2 }); "first")]
    #[test_case(BlockId(1), &Ok(BlockYRange { min: 1, max: 3 }); "second")]
    #[test_case(BlockId(2), &Err(BlockPointsError::GetYRange(BlockId(2))); "non existing")]
    fn test_y_range(
        id: BlockId,
        expected: &Result<BlockYRange, BlockPointsError>,
    ) {
        let blocks = BlockPoints::new(&[
            BlockShape::new(points![(1, 2), (3, 0)], None),
            BlockShape::new(points![(6, 3), (6, 1)], Some(Vec2I::new(1, 0))),
        ]);

        assert_eq!(blocks.y_range(id).cloned(), *expected);
    }

    #[test]
    fn test_rotate() {
        let rotated_points =
            rotate(&points![(1, 2), (3, 4), (5, 6)], Vec2I::new(0, 1));

        let expected = points![(-2, 2), (-4, 4), (-6, 6)];

        assert_eq!(rotated_points, expected);
    }
}
