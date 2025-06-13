mod r#impl;

use arrayvec::ArrayVec;
pub use r#impl::*;

use crate::core::Vec2I;
use crate::core::block::BlockId;

pub trait Board<const X: usize, const Y: usize> {
    fn points(&self) -> &[[Option<BlockId>; X]; Y];
    fn is_empty(&self) -> bool;
    fn points_valid(&self, points: &[Vec2I]) -> bool;
    fn insert_block(&mut self, points: &[Vec2I], block_id: BlockId);
    fn collapse_lines(&mut self) -> ArrayVec<usize, Y>;
}
