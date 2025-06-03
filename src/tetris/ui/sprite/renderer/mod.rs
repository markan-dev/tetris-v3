mod config;
mod r#impl;

pub use config::*;
pub use r#impl::*;

use super::ColoredSprite;
use crate::core::block::BlockId;
use crate::core::{Vec2I, Vec2U};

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
    fn render_background(&self, size: Vec2U) -> ColoredSprite;
    fn render_border(&self) -> [ColoredSprite; BORDERS];
    fn render_board(
        &self,
        points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) -> Vec<ColoredSprite>;
    fn render_falling_block(
        &self,
        points: &[Vec2I],
        id: BlockId,
        position: Vec2I,
    ) -> ColoredSprite;
    fn render_blocks_queue(
        &self,
        points: [[Vec2I; BLOCK_SIZE]; BLOCK_QUEUE_SIZE],
    ) -> [ColoredSprite; BLOCK_QUEUE_SIZE];
    fn render_score(&self, score: u32) -> [ColoredSprite; SCORE_TEXT_LENGTH];
    fn render_level(&self, level: u32) -> [ColoredSprite; LEVEL_TEXT_LENGTH];
    fn render_modal(&self, text: &str) -> ColoredSprite;
    fn render_hold_block(&self, points: &[Vec2I], id: BlockId)
    -> ColoredSprite;
    fn board_cube_position(&self, position: Vec2I) -> Vec2I;
}
