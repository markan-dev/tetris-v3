pub mod color;
mod r#impl;
mod matrix;
mod sprite;
mod state;

pub use r#impl::*;
pub use matrix::*;
pub use sprite::*;
pub use state::*;

use super::core::Vector2I;
use crate::core::game::block::BlockId;
use crate::core::game::score_computer::Points;

pub trait Ui<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
>
{
    fn update_board(
        &mut self,
        fields: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    );
    fn update_block_points(&mut self, points: &[Vector2I], id: BlockId);
    fn update_block_position(
        &mut self,
        position: Vector2I,
        ghost_y_offset: Option<usize>,
    );
    fn update_blocks_queue(&mut self, blocks: &[BlockId; BLOCK_QUEUE_SIZE]);
    fn update_score(&mut self, score: usize, points: &[Points]);
    fn update_level(&mut self, level: usize);
    fn remove_lines(&mut self, indices: &[usize]);
    fn refresh(&mut self);
}
