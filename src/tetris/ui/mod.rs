mod block;
pub mod color;
mod r#impl;
pub mod matrix;
mod rectangle;
pub mod renderer;
mod sprite;
pub mod utils;

pub use block::*;
pub use r#impl::*;
pub use rectangle::*;
pub use sprite::*;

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
    fn hold_block_changed(&mut self, block: UiBlock<BLOCK_SIZE>);
    fn board_points_changed(
        &mut self,
        points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    );
    fn block_points_changed(&mut self, block: UiBlock<BLOCK_SIZE>);
    fn block_position_changed(
        &mut self,
        position: Vec2I,
        ghost_y_offset: Option<u32>,
    );
    fn blocks_queue_changed(
        &mut self,
        blocks: [UiBlock<BLOCK_SIZE>; BLOCK_QUEUE_SIZE],
    );
    fn score_changed(&mut self, score: u32, points: &[Points]);
    fn level_changed(&mut self, level: u32);
    fn play_pressed(&mut self);
    fn pause_pressed(&mut self);
    fn resume_pressed(&mut self);
    fn lines_removed(&mut self, indices: &[usize]);
    fn game_over(&mut self);
    fn refresh(&mut self);
}
