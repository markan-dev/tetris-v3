use core::time::Duration;

mod state_event;
mod stats;
mod status;

use arrayvec::ArrayVec;
pub use state_event::*;
pub use stats::*;
pub use status::*;

use crate::game::block::{Block, BlockId};
use crate::game::computers::score_computer::Points;
use crate::time::TickTimer;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameState<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
> {
    pub status: GameStatus,
    pub hold_block: Option<BlockId>,
    pub board: [[Option<BlockId>; BOARD_X]; BOARD_Y],
    pub block: Block,
    pub drop_distance: i16,
    pub block_queue: [BlockId; BLOCK_QUEUE_L],
    pub score: u64,
    pub level: u64,
    pub lines: u64,
    pub can_hold: bool,
    pub timer: TickTimer,
    pub line_indices: ArrayVec<usize, BLOCK_CUBE_C>,
    pub points: ArrayVec<Points, MAX_POINTS_C>,
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
> GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>
{
    #[must_use]
    pub fn new(
        board: [[Option<BlockId>; BOARD_X]; BOARD_Y],
        block: Block,
        block_queue: [BlockId; BLOCK_QUEUE_L],
        level: u64,
        drop_distance: i16,
        tick_duration: Duration,
    ) -> Self {
        Self {
            status: GameStatus::Initialized,
            hold_block: None,
            level,
            score: 0,
            board,
            block,
            drop_distance,
            block_queue,
            lines: 0,
            can_hold: true,
            timer: TickTimer::new(tick_duration),
            line_indices: ArrayVec::new(),
            points: ArrayVec::new(),
        }
    }
}
