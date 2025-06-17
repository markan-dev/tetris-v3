use thiserror::Error;

use super::BlockShape;
use crate::core::Vec2I;
use crate::core::block::{BlockId, BlockRange};
use crate::core::constants::MAX_BLOCK_ROTATION;
use crate::core::utils::RangeUsize;

#[derive(Error, Debug, PartialEq, Eq)]
pub enum BlockPointsError {
    #[error("Points with id {0:?} and rotation {1} not found")]
    PointsNotFound(BlockId, usize),
    #[error("BlockRange with id {0:?} not found")]
    RangeNotFound(BlockId),
}

pub struct GameBlockPointsConfig<const S: usize, const N: usize> {
    points: [[[Vec2I; S]; MAX_BLOCK_ROTATION]; N],
    ranges: [BlockRange; N],
}

#[must_use]
const fn rotate<const N: usize>(
    points: &[Vec2I; N],
    offset: Vec2I,
) -> [Vec2I; N] {
    let mut rotated = [Vec2I::ZERO; N];
    let mut range = RangeUsize(0, N);
    while let Some(i) = range.next() {
        rotated[i] = points[i].rotated(offset);
    }
    rotated
}

impl<const S: usize, const N: usize> GameBlockPointsConfig<S, N> {
    #[must_use]
    pub const fn new(block_shapes: &[BlockShape<S>; N]) -> Self {
        Self {
            points: Self::create_points(block_shapes),
            ranges: Self::create_ranges(block_shapes),
        }
    }

    pub fn points(
        &self,
        id: BlockId,
        rotation: usize,
    ) -> Result<&[Vec2I; S], BlockPointsError> {
        self.points
            .get(id.0 as usize)
            .and_then(|r| r.get(rotation))
            .ok_or(BlockPointsError::PointsNotFound(id, rotation))
    }

    pub fn range(&self, id: BlockId) -> Result<&BlockRange, BlockPointsError> {
        self.ranges
            .get(id.0 as usize)
            .ok_or(BlockPointsError::RangeNotFound(id))
    }

    const fn create_ranges(
        block_shapes: &[BlockShape<S>; N],
    ) -> [BlockRange; N] {
        let mut ranges = [BlockRange::ZERO; N];
        let mut range = RangeUsize(0, N);
        while let Some(i) = range.next() {
            ranges[i] = BlockRange::new(&block_shapes[i].points);
        }
        ranges
    }

    const fn create_points(
        block_shapes: &[BlockShape<S>; N],
    ) -> [[[Vec2I; S]; MAX_BLOCK_ROTATION]; N] {
        let mut points = [[[Vec2I::ZERO; S]; MAX_BLOCK_ROTATION]; N];
        let mut range = RangeUsize(0, N);
        while let Some(i) = range.next() {
            points[i] = Self::create_all_rotations(&block_shapes[i]);
        }
        points
    }

    const fn create_all_rotations(
        shape: &BlockShape<S>,
    ) -> [[Vec2I; S]; MAX_BLOCK_ROTATION] {
        let mut all_rotations = [[Vec2I::ZERO; S]; MAX_BLOCK_ROTATION];
        let mut points = shape.points;
        let mut range = RangeUsize(0, MAX_BLOCK_ROTATION);
        while let Some(i) = range.next() {
            all_rotations[i] = points;
            points = rotate(&points, shape.rotation_offset);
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
        &Err(BlockPointsError::PointsNotFound(BlockId(1), 4));
        "id_1_rotation_4"
    )]
    #[test_case(
        BlockId(2),
        0,
        &Err(BlockPointsError::PointsNotFound(BlockId(2), 0));
        "id_2_rotation_0"
    )]
    fn test_points(
        id: BlockId,
        rotation: usize,
        expected: &Result<[Vec2I; 1], BlockPointsError>,
    ) {
        let blocks = GameBlockPointsConfig::new(&[
            BlockShape::new(points![(1, 2)], None),
            BlockShape::new(points![(3, 4)], Some(Vec2I::new(1, 0))),
        ]);

        assert_eq!(&blocks.points(id, rotation).cloned(), expected);
    }

    #[test_case(
        BlockId(0),
        &Ok(BlockRange {
            min: Vec2I::new(1, 0),
            max: Vec2I::new(3, 2),
        });
        "first"
    )]
    #[test_case(
        BlockId(1),
        &Ok(BlockRange {
            min: Vec2I::new(6, 1),
            max: Vec2I::new(6, 3),
        });
        "second"
    )]
    #[test_case(
        BlockId(2),
        &Err(BlockPointsError::RangeNotFound(BlockId(2)));
        "non existing"
    )]
    fn test_range(
        id: BlockId,
        expected: &Result<BlockRange, BlockPointsError>,
    ) {
        let blocks = GameBlockPointsConfig::new(&[
            BlockShape::new(points![(1, 2), (3, 0)], None),
            BlockShape::new(points![(6, 3), (6, 1)], Some(Vec2I::new(1, 0))),
        ]);

        assert_eq!(blocks.range(id).cloned(), *expected);
    }

    #[test]
    fn test_rotate() {
        let rotated_points =
            rotate(&points![(1, 2), (3, 4), (5, 6)], Vec2I::new(0, 1));

        let expected = points![(-2, 2), (-4, 4), (-6, 6)];

        assert_eq!(rotated_points, expected);
    }
}
