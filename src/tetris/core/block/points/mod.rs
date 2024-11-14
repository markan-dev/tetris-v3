use crate::tetris::core::{get_rotated_points, get_y_range, Vector2I};

use super::{shape::BlockShape, BlockYRange};

const MAX_BLOCK_ROTATION: usize = 4;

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
    ) -> Option<[Vector2I; S]> {
        self.points.get(index)?.get(rotation).cloned()
    }

    pub fn get_y_range(&self, index: usize) -> Option<BlockYRange> {
        self.y_ranges.get(index).cloned()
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

    const fn some_points<const N: usize>(
        points: [(i32, i32); N],
    ) -> Option<[Vector2I; N]> {
        Some(create_points(points))
    }

    const fn some_y_range(min: i32, max: i32) -> Option<BlockYRange> {
        Some(BlockYRange { min, max })
    }

    #[test_case(
        0,
        [
            (0, some_points([(1, 2)])),
            (1, some_points([(-2, 1)])),
            (2, some_points([(-1, -2)])),
            (3, some_points([(2, -1)])),
            (4, None),
        ];
        "first"
    )]
    #[test_case(
        1,
        [
            (0, some_points([(3, 4)])),
            (1, some_points([(-3, 3)])),
            (2, some_points([(-2, -3)])),
            (3, some_points([(4, -2)])),
            (4, None),
        ];
        "second"
    )]
    #[test_case(
        2,
        [
            (0, None),
        ];
        "non existing"
    )]
    fn test_get_points<const N: usize>(
        index: usize,
        rotation_and_expected: [(usize, Option<[Vector2I; 1]>); N],
    ) {
        const BLOCKS: BlockPoints<1, 2> = BlockPoints::new([
            BlockShape::new([Vector2I::new(1, 2)], None),
            BlockShape::new([Vector2I::new(3, 4)], Some(Vector2I::new(1, 0))),
        ]);

        for (rotation, expected) in rotation_and_expected {
            assert_eq!(BLOCKS.get_points(index, rotation), expected);
        }
    }

    #[test_case(0, some_y_range(0, 2); "first")]
    #[test_case(1, some_y_range(1, 3); "second")]
    #[test_case(2, None; "non existing")]
    fn test_get_y_range(index: usize, expected: Option<BlockYRange>) {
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
