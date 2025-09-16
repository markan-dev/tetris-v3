use core::time::Duration;

use arrayvec::ArrayVec;

use crate::app::game::block::{BlockId, BlocksBag};
use crate::app::game::score_computer::Points;
use crate::app::game::{GameEvent, GameStatus};
use crate::math::Vec2I;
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
    pub board: [[Option<BlockId>; BOARD_X]; BOARD_Y],
    pub cur_block_id: BlockId,
    pub cur_block_pos: Vec2I,
    pub cur_block_rotation: usize,
    pub ghost_offset: u8,
    pub block_queue: [BlockId; BLOCK_QUEUE_L],
    pub score: u64,
    pub level: u64,
    pub lines: u64,
    pub can_hold: bool,
    pub timer: TickTimer,
    pub line_indices: ArrayVec<usize, BLOCK_CUBE_C>,
    pub points: ArrayVec<Points, MAX_POINTS_C>,
    pub changed: ArrayVec<GameEvent, 15>,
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
        block_position: Vec2I,
        level: u64,
        tick_duration: Duration,
    ) -> Self {
        Self {
            status: GameStatus::Initialized,
            hold_block: None,
            level,
            score: 0,
            board: [[None; _]; _],
            cur_block_id: blocks_bag.next(),
            cur_block_pos: block_position,
            cur_block_rotation: 0,
            ghost_offset: 0,
            block_queue: utils::from_fn(|| blocks_bag.next()),
            lines: 0,
            can_hold: true,
            timer: TickTimer::new(tick_duration),
            line_indices: ArrayVec::new(),
            points: ArrayVec::new(),
            changed: ArrayVec::new(),
        }
    }
}
