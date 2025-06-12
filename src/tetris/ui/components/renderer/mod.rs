pub mod config;
mod r#impl;
mod rectangle;
mod shape;
mod sprite;
pub mod utils;

pub use r#impl::*;
pub use rectangle::*;
pub use shape::*;
pub use sprite::*;

use crate::core::Vec2I;
use crate::core::block::BlockId;
use crate::core::game::components::score_computer::Points;
use crate::ui::UiBlock;

pub trait SpriteRenderer<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BORDERS: usize,
    const BLOCK_QUEUE_SIZE: usize,
>
{
    fn render_bg(&self) -> Vec<Sprite>;
    fn render_board(
        &self,
        points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) -> Vec<Sprite>;
    fn render_falling_block(&self, block: UiBlock<BLOCK_SIZE>) -> Sprite;
    fn render_ghost_block(&self, block: UiBlock<BLOCK_SIZE>) -> Sprite;
    fn render_blocks_queue(
        &self,
        points: [UiBlock<BLOCK_SIZE>; BLOCK_QUEUE_SIZE],
    ) -> Vec<Sprite>;
    fn render_score(&self, score: u32) -> Sprite;
    fn render_level(&self, level: u32) -> Sprite;
    fn render_modal(&self, text: &str) -> Vec<Sprite>;
    fn render_hold_block(&self, block: UiBlock<BLOCK_SIZE>) -> Sprite;
    fn render_lines_animation_frames(&self, indices: &[usize]) -> Vec<Sprite>;
    fn render_points_animation_frames(&self, points: &[Points]) -> Vec<Sprite>;
    fn board_cube_position(&self, position: Vec2I) -> Vec2I;
}
