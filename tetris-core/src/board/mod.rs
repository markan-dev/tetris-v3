use arrayvec::ArrayVec;
use thiserror::Error;

use crate::block::BlockId;
use crate::{Vec2I, Vec2U};

#[derive(Debug, Error)]
pub enum BoardError {
    #[error("Index out of range: {0:?}")]
    IndexOutOfRange(Vec2U),
}

pub trait Board<const X: usize, const Y: usize> {
    fn points(&self) -> &[[Option<BlockId>; X]; Y];
    fn is_empty(&self) -> bool;
    fn points_valid(&self, points: &[Vec2I]) -> bool;
    fn insert_block(&mut self, points: &[Vec2I], block_id: BlockId);
    fn collapse_lines(&mut self) -> ArrayVec<usize, Y>;
}
