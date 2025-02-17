mod r#impl;

pub use r#impl::*;
use thiserror::Error;

use crate::core::Vector2I;
use crate::core::game::block::BlockName;

#[derive(Error, Debug, PartialEq, Eq)]
pub enum BoardError {
    #[error("Trying to insert block which is out of bounds (at: {0:?})")]
    OutOfBounds(Vector2I),
}

pub trait Board<const X: usize, const Y: usize> {
    fn get_fields(&self) -> &[[Option<BlockName>; X]; Y];
    fn is_empty(&self) -> bool;
    fn points_are_valid(&self, points: &[Vector2I]) -> bool;
    fn insert_block(
        &mut self,
        points: &[Vector2I],
        block_name: BlockName,
    ) -> Result<(), BoardError>;
    fn collapse_lines(&mut self) -> Vec<usize>;
}
