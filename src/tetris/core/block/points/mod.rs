use crate::tetris::Vector2I;

use super::BlockShape;

const MAX_BLOCK_ROTATION: usize = 4;

pub struct BlockPoints<const S: usize, const N: usize> {
    points: [[[Vector2I; S]; MAX_BLOCK_ROTATION]; N],
}

impl<const S: usize, const N: usize> BlockPoints<S, N> {
    pub const fn new(block_shapes: [BlockShape<S>; N]) -> Self {
        let mut points = [[[Vector2I::ZERO; S]; MAX_BLOCK_ROTATION]; N];
        let mut i = 0;
        while i < N {
            points[i] = Self::get_all_rotations(&block_shapes[i]);
            i += 1;
        }
        Self { points }
    }

    pub fn get_points(
        &self,
        index: usize,
        rotation: usize,
    ) -> Option<[Vector2I; S]> {
        self.points.get(index)?.get(rotation).cloned()
    }

    const fn get_rotated(
        points: &[Vector2I; S],
        offset: Vector2I,
    ) -> [Vector2I; S] {
        let mut rotated_points = [Vector2I::ZERO; S];
        let mut i = 0;
        while i < S {
            rotated_points[i] = points[i].get_rotated_clockwise(offset);
            i += 1;
        }
        rotated_points
    }

    const fn get_all_rotations(
        shape: &BlockShape<S>,
    ) -> [[Vector2I; S]; MAX_BLOCK_ROTATION] {
        let mut all_rotations = [[Vector2I::ZERO; S]; MAX_BLOCK_ROTATION];
        let mut points = shape.points;
        let mut i = 0;
        while i < MAX_BLOCK_ROTATION {
            all_rotations[i] = points;
            points = Self::get_rotated(&points, shape.rotation_offset);
            i += 1;
        }
        all_rotations
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    const fn some_points<const N: usize>(
        points: [(i32, i32); N],
    ) -> Option<[Vector2I; N]> {
        Some(Vector2I::create_points(points))
    }

    #[test]
    fn test_get_points() {
        const BLOCKS: BlockPoints<1, 2> = BlockPoints::new([
            BlockShape::new([Vector2I::new(1, 2)], None),
            BlockShape::new([Vector2I::new(3, 4)], Some(Vector2I::new(1, 0))),
        ]);

        assert_eq!(BLOCKS.get_points(0, 0), some_points([(1, 2)]));
        assert_eq!(BLOCKS.get_points(0, 1), some_points([(-2, 1)]));
        assert_eq!(BLOCKS.get_points(0, 2), some_points([(-1, -2)]));
        assert_eq!(BLOCKS.get_points(0, 3), some_points([(2, -1)]));
        assert_eq!(BLOCKS.get_points(0, 4), None);

        assert_eq!(BLOCKS.get_points(1, 0), some_points([(3, 4)]));
        assert_eq!(BLOCKS.get_points(1, 1), some_points([(-3, 3)]));
        assert_eq!(BLOCKS.get_points(1, 2), some_points([(-2, -3)]));
        assert_eq!(BLOCKS.get_points(1, 3), some_points([(4, -2)]));
        assert_eq!(BLOCKS.get_points(1, 4), None);

        assert_eq!(BLOCKS.get_points(2, 0), None);
    }
}
