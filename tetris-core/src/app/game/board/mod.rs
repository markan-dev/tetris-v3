use arrayvec::ArrayVec;

use crate::app::game::block::BlockId;
use crate::math::Vec2I;

pub trait Board<const X: usize, const Y: usize, const BLOCK_CUBE_C: usize> {
    #[must_use]
    fn is_empty(&self, buf: &[[Option<BlockId>; X]; Y]) -> bool;

    #[must_use]
    fn points_valid(
        &self,
        buf: &[[Option<BlockId>; X]; Y],
        points: &[Vec2I],
    ) -> bool;

    #[must_use]
    fn insert(
        &self,
        buf: &mut [[Option<BlockId>; X]; Y],
        points: [Vec2I; BLOCK_CUBE_C],
        id: BlockId,
    ) -> ArrayVec<usize, BLOCK_CUBE_C>;
}
