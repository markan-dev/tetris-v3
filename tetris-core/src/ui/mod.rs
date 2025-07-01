mod area;
mod color_id;
mod input_action;
mod keyboard;
mod time;

use core::time::Duration;

pub use area::*;
use arrayvec::ArrayVec;
pub use color_id::*;
pub use input_action::*;
pub use keyboard::*;
pub use time::*;

pub mod bitmap;

use crate::Points;
use crate::block::{BlockId, FallingBlock};
use crate::game::GameStatus;

pub trait Ui<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_LENGTH: usize,
>
{
    fn hold_block_changed(&mut self, id: BlockId);
    fn board_changed(
        &mut self,
        points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    );
    fn falling_block_changed(&mut self, block: FallingBlock);
    fn blocks_queue_changed(&mut self, blocks: &[BlockId; BLOCK_QUEUE_LENGTH]);
    fn score_changed(&mut self, score: u64, points: &[Points]);
    fn level_changed(&mut self, level: u64);
    fn status_changed(&mut self, status: GameStatus);
    fn lines_changed(
        &mut self,
        lines: u64,
        indices: ArrayVec<usize, BOARD_HEIGHT>,
    );
    fn process(&mut self, delta: Duration);
    fn animation_frame(&mut self, delta: Duration);
    fn lines_animation(&self) -> bool;
}
