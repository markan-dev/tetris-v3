mod bitmap;
mod block;
mod buffer;
mod cache;
mod color_id;
mod input_action;
mod keyboard;
mod matrix_display;
mod options;
mod rectangle;
mod time;

pub use bitmap::*;
pub use block::*;
pub use buffer::*;
pub use cache::*;
pub use color_id::*;
pub use input_action::*;
pub use keyboard::*;
pub use matrix_display::*;
pub use options::*;
pub use rectangle::*;
pub use time::*;

pub mod constants;
pub mod r#impl;

use core::time::Duration;

use crate::core::Points;
use crate::core::block::BlockId;
use crate::core::constants::{
    BLOCK_QUEUE_SIZE,
    BLOCK_SIZE,
    BOARD_HEIGHT,
    BOARD_WIDTH,
};

pub trait Ui {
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
