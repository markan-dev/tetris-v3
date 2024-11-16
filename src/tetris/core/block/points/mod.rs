use crate::tetris::core::{get_rotated_points, get_y_range, Vector2I};

use super::{shape::BlockShape, BlockYRange};

pub const MAX_BLOCK_ROTATION: usize = 4;

#[derive(Debug, PartialEq, Eq)]
pub enum BlockPointsError {
    GetPoints(usize, usize),
    GetYRange(usize),
}

pub struct BlockPoints<const S: usize, const N: usize> {
    points: [[[Vector2I; S]; MAX_BLOCK_ROTATION]; N],
    y_ranges: [BlockYRange; N],
}

impl<const S: usize, const N: usize> BlockPoints<S, N> {
    pub const fn new(block_shapes: [BlockShape<S>; N]) -> Self {
        Self {
            points: Self::create_points(&block_shapes),
            y_ranges: Self::create_y_ranges(&block_shapes),
        }
    }

    pub fn get_points(
        &self,
        index: usize,
        rotation: usize,
    ) -> Result<[Vector2I; S], BlockPointsError> {
        self.get_optional_points(index, rotation)
            .ok_or(BlockPointsError::GetPoints(index, rotation))
    }

    fn get_optional_points(
        &self,
        index: usize,
        rotation: usize,
    ) -> Option<[Vector2I; S]> {
        self.points.get(index)?.get(rotation).cloned()
    }

    pub fn get_y_range(
        &self,
        index: usize,
    ) -> Result<BlockYRange, BlockPointsError> {
        self.y_ranges
            .get(index)
            .cloned()
            .ok_or(BlockPointsError::GetYRange(index))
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
            points = get_rotated_points(&points, &shape.rotation_offset);
            i += 1;
        }
        all_rotations
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::tetris::core::create_points;

    use pretty_assertions::assert_eq;
    use test_case::test_case;

    const fn ok_points<const N: usize>(
        points: [(i32, i32); N],
    ) -> Result<[Vector2I; N], BlockPointsError> {
        Ok(create_points(points))
    }

    const fn ok_y_range(
        min: i32,
        max: i32,
    ) -> Result<BlockYRange, BlockPointsError> {
        Ok(BlockYRange { min, max })
    }

    #[test_case(
        0,
        [
            (0, ok_points([(1, 2)])),
            (1, ok_points([(-2, 1)])),
            (2, ok_points([(-1, -2)])),
            (3, ok_points([(2, -1)])),
            (4, Err(BlockPointsError::GetPoints(0, 4))),
        ];
        "first"
    )]
    #[test_case(
        1,
        [
            (0, ok_points([(3, 4)])),
            (1, ok_points([(-3, 3)])),
            (2, ok_points([(-2, -3)])),
            (3, ok_points([(4, -2)])),
            (4, Err(BlockPointsError::GetPoints(1, 4))),
        ];
        "second"
    )]
    #[test_case(
        2,
        [
            (0, Err(BlockPointsError::GetPoints(2, 0))),
        ];
        "non existing"
    )]
    fn test_get_points<const N: usize>(
        index: usize,
        rotation_and_expected: [(usize, Result<[Vector2I; 1], BlockPointsError>);
            N],
    ) {
        const BLOCKS: BlockPoints<1, 2> = BlockPoints::new([
            BlockShape::new([Vector2I::new(1, 2)], None),
            BlockShape::new([Vector2I::new(3, 4)], Some(Vector2I::new(1, 0))),
        ]);

        for (rotation, expected) in rotation_and_expected {
            assert_eq!(BLOCKS.get_points(index, rotation), expected);
        }
    }

    #[test_case(0, ok_y_range(0, 2); "first")]
    #[test_case(1, ok_y_range(1, 3); "second")]
    #[test_case(2, Err(BlockPointsError::GetYRange(2)); "non existing")]
    fn test_get_y_range(
        index: usize,
        expected: Result<BlockYRange, BlockPointsError>,
    ) {
        const BLOCKS: BlockPoints<2, 2> = BlockPoints::new([
            BlockShape::new(create_points([(1, 2), (3, 0)]), None),
            BlockShape::new(
                create_points([(6, 3), (6, 1)]),
                Some(Vector2I::new(1, 0)),
            ),
        ]);

        assert_eq!(BLOCKS.get_y_range(index), expected);
    }
}
