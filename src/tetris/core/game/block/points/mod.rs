use thiserror::Error;

use super::BlockId;
use super::shape::BlockShape;
use super::y_range::BlockYRange;
use crate::core::utils::{get_rotated_points, get_y_range};
use crate::core::vector2i::Vector2I;

pub const MAX_BLOCK_ROTATION: usize = 4;

#[derive(Error, Debug, PartialEq, Eq)]
pub enum BlockPointsError {
    #[error("Points of brick with id {0:?} and rotation {1} do not exist")]
    GetPoints(BlockId, usize),
    #[error("YRange of brick with id {0:?} does not exist")]
    GetYRange(BlockId),
}

pub struct BlockPoints<const S: usize, const N: usize> {
    points: [[[Vector2I; S]; MAX_BLOCK_ROTATION]; N],
    y_ranges: [BlockYRange; N],
}

impl<const S: usize, const N: usize> BlockPoints<S, N> {
    #[must_use]
    pub const fn new(block_shapes: &[BlockShape<S>; N]) -> Self {
        Self {
            points: Self::create_points(block_shapes),
            y_ranges: Self::create_y_ranges(block_shapes),
        }
    }

    pub fn get_points(
        &self,
        id: BlockId,
        rotation: usize,
    ) -> Result<&[Vector2I; S], BlockPointsError> {
        self.get_optional_points(id.0, rotation)
            .ok_or(BlockPointsError::GetPoints(id, rotation))
    }

    fn get_optional_points(
        &self,
        index: usize,
        rotation: usize,
    ) -> Option<&[Vector2I; S]> {
        self.points.get(index)?.get(rotation)
    }

    pub fn get_y_range(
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
            y_ranges[i] = get_y_range(&block_shapes[i].points);
            i += 1;
        }
        y_ranges
    }

    const fn create_points(
        block_shapes: &[BlockShape<S>; N],
    ) -> [[[Vector2I; S]; MAX_BLOCK_ROTATION]; N] {
        let mut points = [[[Vector2I::ZERO; S]; MAX_BLOCK_ROTATION]; N];
        let mut i = 0;
        while i < N {
            points[i] = Self::create_all_rotations(&block_shapes[i]);
            i += 1;
        }
        points
    }

    const fn create_all_rotations(
        shape: &BlockShape<S>,
    ) -> [[Vector2I; S]; MAX_BLOCK_ROTATION] {
        let mut all_rotations = [[Vector2I::ZERO; S]; MAX_BLOCK_ROTATION];
        let mut points = shape.points;
        let mut i = 0;
        while i < MAX_BLOCK_ROTATION {
            all_rotations[i] = points;
            points = get_rotated_points(&points, shape.rotation_offset);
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
    use crate::core::utils::create_points;

    #[test_case(BlockId(0), 0, &Ok(create_points([(1, 2)])))]
    #[test_case(BlockId(0), 1, &Ok(create_points([(-2, 1)])))]
    #[test_case(BlockId(0), 2, &Ok(create_points([(-1, -2)])))]
    #[test_case(BlockId(0), 3, &Ok(create_points([(2, -1)])))]
    #[test_case(
        BlockId(0), 4, &Err(BlockPointsError::GetPoints(BlockId(0), 4))
    )]
    #[test_case(BlockId(1), 0, &Ok(create_points([(3, 4)])))]
    #[test_case(BlockId(1), 1, &Ok(create_points([(-3, 3)])))]
    #[test_case(BlockId(1), 2, &Ok(create_points([(-2, -3)])))]
    #[test_case(BlockId(1), 3, &Ok(create_points([(4, -2)])))]
    #[test_case(
        BlockId(1), 4, &Err(BlockPointsError::GetPoints(BlockId(1), 4))
    )]
    #[test_case(
        BlockId(2), 0, &Err(BlockPointsError::GetPoints(BlockId(2), 0))
    )]
    fn test_get_points(
        id: BlockId,
        rotation: usize,
        expected: &Result<[Vector2I; 1], BlockPointsError>,
    ) {
        let blocks = BlockPoints::new(&[
            BlockShape::new(create_points([(1, 2)]), None),
            BlockShape::new(create_points([(3, 4)]), Some((1, 0).into())),
        ]);

        assert_eq!(&blocks.get_points(id, rotation).cloned(), expected);
    }

    #[test_case(BlockId(0), &Ok(BlockYRange { min: 0, max: 2 }); "first")]
    #[test_case(BlockId(1), &Ok(BlockYRange { min: 1, max: 3 }); "second")]
    #[test_case(BlockId(2), &Err(BlockPointsError::GetYRange(BlockId(2))); "non existing")]
    fn test_get_y_range(
        id: BlockId,
        expected: &Result<BlockYRange, BlockPointsError>,
    ) {
        let blocks = BlockPoints::new(&[
            BlockShape::new(create_points([(1, 2), (3, 0)]), None),
            BlockShape::new(
                create_points([(6, 3), (6, 1)]),
                Some((1, 0).into()),
            ),
        ]);

        assert_eq!(blocks.get_y_range(id).cloned(), *expected);
    }
}
