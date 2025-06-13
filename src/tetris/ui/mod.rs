pub mod animation;
mod block;
mod color;
pub mod components;
pub mod options;
pub mod state;

pub use animation::*;
pub use block::*;
pub use color::*;

mod r#impl;

use std::time::Duration;

pub use r#impl::*;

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
    fn board_changed(
        &mut self,
        points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    );
    fn falling_block_changed(
        &mut self,
        block: UiBlock<BLOCK_SIZE>,
        ghost_y_offset: Option<u8>,
        cover_previous: bool,
    );
    fn blocks_queue_changed(
        &mut self,
        blocks: [UiBlock<BLOCK_SIZE>; BLOCK_QUEUE_SIZE],
    );
    fn score_changed(&mut self, score: u64, points: &[Points]);
    fn level_changed(&mut self, level: u64);
    fn show_modal(&mut self, text: &'static str);
    fn hide_modal(&mut self);
    fn lines_changed(&mut self, indices: &[usize], lines: u64);
    fn process(&mut self, delta: Duration);
    fn animation_frame(&mut self, delta: Duration);
    fn lines_animation(&self) -> bool;
}
