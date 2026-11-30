use arrayvec::ArrayVec;

use crate::block::BlockId;
use crate::math::Point;

pub trait Board<const X: usize, const Y: usize, const BLOCK_CUBE_C: usize> {
    #[must_use]
    fn is_empty(&self, buf: &[[Option<BlockId>; X]; Y]) -> bool;

    #[must_use]
    fn points_valid(
        &self,
        buf: &[[Option<BlockId>; X]; Y],
        points: &[Point],
    ) -> bool;

    #[must_use]
    fn insert(
        &self,
        buf: &mut [[Option<BlockId>; X]; Y],
        points: [Point; BLOCK_CUBE_C],
        id: BlockId,
    ) -> ArrayVec<usize, BLOCK_CUBE_C>;
}
