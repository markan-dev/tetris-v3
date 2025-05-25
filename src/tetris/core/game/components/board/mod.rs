mod r#impl;

pub use r#impl::*;
use thiserror::Error;

use crate::core::Vec2I;
use crate::core::game::block::BlockId;

#[derive(Error, Debug, PartialEq, Eq)]
pub enum BoardError {
    #[error("Trying to insert block which is out of bounds (at: {0:?})")]
    OutOfBounds(Vec2I),
}

pub trait Board<const X: usize, const Y: usize> {
    fn fields(&self) -> &[[Option<BlockId>; X]; Y];
    fn is_empty(&self) -> bool;
    fn points_valid(&self, points: &[Vec2I]) -> bool;
    fn insert_block(
        &mut self,
        points: &[Vec2I],
        block_id: BlockId,
    ) -> Result<(), BoardError>;
    fn collapse_lines(&mut self) -> Vec<usize>;
}
