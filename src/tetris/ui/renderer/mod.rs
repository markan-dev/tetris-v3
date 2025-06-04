mod config;
mod r#impl;

pub use config::*;
pub use r#impl::*;

use crate::core::block::BlockId;
use crate::core::{Vec2I, Vec2U};
use crate::ui::UiBlock;
use crate::ui::sprite::Sprite;

pub trait SpriteRenderer<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BORDERS: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const SCORE_TEXT_LENGTH: usize,
    const LEVEL_TEXT_LENGTH: usize,
>
{
    fn render_bg(&self, size: Vec2U) -> Vec<Sprite>;
    fn render_board(
        &self,
        points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) -> Vec<Sprite>;
    fn render_falling_block(&self, block: UiBlock<BLOCK_SIZE>) -> Sprite;
    fn render_ghost_block(&self, block: UiBlock<BLOCK_SIZE>) -> Sprite;
    fn render_blocks_queue(
        &self,
        points: [UiBlock<BLOCK_SIZE>; BLOCK_QUEUE_SIZE],
    ) -> [Sprite; BLOCK_QUEUE_SIZE];
    fn render_score(&self, score: u32) -> [Sprite; SCORE_TEXT_LENGTH];
    fn render_level(&self, level: u32) -> [Sprite; LEVEL_TEXT_LENGTH];
    fn render_modal(&self, text: &str) -> Sprite;
    fn render_hold_block(&self, block: UiBlock<BLOCK_SIZE>) -> Sprite;
    fn board_cube_position(&self, position: Vec2I) -> Vec2I;
    fn covering_sprite(&self, sprite: Sprite) -> Sprite;
}
