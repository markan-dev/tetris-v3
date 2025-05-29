mod bitmap;
pub mod color;
mod r#impl;
pub mod matrix;
mod rectangle;
pub mod sprite;

pub use bitmap::*;
pub use r#impl::*;
pub use rectangle::*;

use super::core::Vec2I;
use crate::core::block::BlockId;
use crate::core::game::components::score_computer::Points;

pub trait Ui<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BLOCK_QUEUE_SIZE: usize,
>
{
    fn update_hold_block(&mut self, points: &[Vec2I], id: BlockId);
    fn update_board(
        &mut self,
        fields: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    );
    fn update_block_points(&mut self, points: &[Vec2I], id: BlockId);
    fn update_block_position(
        &mut self,
        position: Vec2I,
        ghost_y_offset: Option<u32>,
    );
    fn update_blocks_queue(
        &mut self,
        blocks: [[Vec2I; BLOCK_SIZE]; BLOCK_QUEUE_SIZE],
    );
    fn update_score(&mut self, score: u32, points: &[Points]);
    fn update_level(&mut self, level: u32);
    fn play(&mut self);
    fn pause(&mut self);
    fn resume(&mut self);
    fn remove_lines(&mut self, indices: &[usize]);
    fn game_over(&mut self);
    fn refresh(&mut self);
}
