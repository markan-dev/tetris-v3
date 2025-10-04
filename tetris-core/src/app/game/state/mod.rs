use core::time::Duration;

mod block;
mod board;
mod stats;
mod status;

use arrayvec::ArrayVec;
pub use block::*;
pub use board::*;
pub use stats::*;
pub use status::*;

use crate::app::game::block::{BlockId, BlocksBag};
use crate::app::game::score_computer::Points;
use crate::time::TickTimer;
use crate::utils;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameState<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
> {
    pub status: GameStatus,
    pub hold_block: Option<BlockId>,
    pub board: Board<BOARD_X, BOARD_Y>,
    pub block: BlockState,
    pub hard_drop_distance: i16,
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
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
> GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, BLOCK_CUBE_C, MAX_POINTS_C>
{
    #[must_use]
    pub fn new(
        blocks_bag: &mut dyn BlocksBag,
        block: BlockState,
        level: u64,
        tick_duration: Duration,
    ) -> Self {
        Self {
            status: GameStatus::Initialized,
            hold_block: None,
            level,
            score: 0,
            board: Board::new(),
            block,
            hard_drop_distance: 0,
            block_queue: utils::from_fn(|| blocks_bag.next()),
            lines: 0,
            can_hold: true,
            timer: TickTimer::new(tick_duration),
            line_indices: ArrayVec::new(),
            points: ArrayVec::new(),
        }
    }
}
