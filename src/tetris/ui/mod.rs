mod r#impl;

pub use r#impl::*;

use super::core::Vector2I;
use crate::core::game::block::BlockId;
use crate::core::game::score_computer::Points;

pub trait Ui<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
>
{
    fn draw_board(
        &mut self,
        fields: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    );
    fn draw_falling_block(
        &mut self,
        points: &[Vector2I],
        id: BlockId,
        ghost_y_offset: Option<usize>,
    );
    fn draw_level(&mut self, level: usize);
    fn draw_score(&mut self, score: usize, points: &[Points]);
    fn draw_next_blocks(&mut self, blocks: &[BlockId; BLOCK_QUEUE_SIZE]);
    fn render(&self);
}
