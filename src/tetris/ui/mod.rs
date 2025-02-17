mod r#impl;

pub use r#impl::*;

use super::core::Vector2I;
use crate::core::game::block::BlockName;
use crate::core::game::score_computer::Points;

pub trait Ui<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
>
{
    type PointsLabel;
    fn draw_board(
        &mut self,
        fields: &[[Option<BlockName>; BOARD_WIDTH]; BOARD_HEIGHT],
    );
    fn draw_falling_block(
        &mut self,
        points: &[Vector2I],
        name: Option<BlockName>,
    );
    fn draw_level(&mut self, level: usize);
    fn draw_score(
        &mut self,
        score: usize,
        points: &[Points<Self::PointsLabel>],
    );
    fn draw_next_blocks(&mut self, blocks: &[BlockName; BLOCK_QUEUE_SIZE]);
    fn render(&self);
}
