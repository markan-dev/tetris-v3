mod r#impl;
mod mock;

pub(crate) use mock::*;
pub(crate) use r#impl::*;

use super::{BlockName, Vector2I};

pub trait Board<const X: usize, const Y: usize> {
    fn get_points(&self) -> &[[Option<BlockName>; X]; Y];

    fn points_are_valid(&self, points: &[Vector2I]) -> bool;

    fn insert_block(
        &mut self,
        points: &[Vector2I],
        block_name: &BlockName,
    ) -> Result<(), BoardError>;

    fn collapse_lines(&mut self) -> Vec<usize>;
}
