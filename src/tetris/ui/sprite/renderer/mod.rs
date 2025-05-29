mod r#impl;

pub use r#impl::*;

use super::ColoredSprite;
use crate::core::Vec2I;
use crate::prelude::BlockId;

pub trait SpriteRenderer<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BLOCK_QUEUE_SIZE: usize,
>
{
    fn render_background(&self) -> ColoredSprite;
    fn render_border(&self) -> Vec<ColoredSprite>;
    fn render_board(
        &self,
        fields: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) -> Vec<ColoredSprite>;
    fn render_block(
        &self,
        points: &[Vec2I],
        id: BlockId,
        position: Vec2I,
    ) -> ColoredSprite;
    fn render_blocks_queue(
        &self,
        points: [[Vec2I; BLOCK_SIZE]; BLOCK_QUEUE_SIZE],
    ) -> Vec<ColoredSprite>;
    fn render_score(&self, score: u32) -> ColoredSprite;
    fn render_level(&self, level: u32) -> ColoredSprite;
    fn render_modal(&self, text: &str) -> ColoredSprite;
    fn render_hold_block(&self, points: &[Vec2I], id: BlockId)
    -> ColoredSprite;
    fn compute_block_position(
        &self,
        position: Vec2I,
        ghost_y_offset: Option<u32>,
    ) -> (Vec2I, Option<Vec2I>);
}
