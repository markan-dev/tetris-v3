use core::time::Duration;

use arrayvec::ArrayVec;

use crate::block::{BlockId, FallingBlock};
use crate::game::GameStatus;
use crate::{Observable, Points, TickTimer};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameState<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
> {
    pub status: Observable<GameStatus>,
    pub hold_block: Observable<Option<BlockId>>,
    pub board: Observable<[[Option<BlockId>; BOARD_X]; BOARD_Y]>,
    pub falling_block: Observable<FallingBlock>,
    pub ghost_block_offset: Observable<u8>,
    pub blocks_queue: Observable<[BlockId; BLOCK_QUEUE_L]>,
    pub points: Observable<ArrayVec<Points, MAX_POINTS_C>>,
    pub score: Observable<u64>,
    pub level: Observable<u64>,
    pub lines: Observable<u64>,
    pub line_indices: Observable<ArrayVec<usize, BOARD_Y>>,
    pub can_hold: Observable<bool>,
    pub timer: TickTimer,
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
> GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>
{
    #[must_use]
    pub fn new(
        level: u64,
        blocks_queue: [BlockId; BLOCK_QUEUE_L],
        tick_duration: Duration,
    ) -> Self {
        Self {
            status: Observable::default(),
            hold_block: Observable::default(),
            level: Observable::new(level),
            score: Observable::default(),
            board: Observable::new([[None; BOARD_X]; BOARD_Y]),
            falling_block: Observable::default(),
            ghost_block_offset: Observable::default(),
            blocks_queue: Observable::new(blocks_queue),
            points: Observable::default(),
            lines: Observable::default(),
            line_indices: Observable::default(),
            can_hold: Observable::new(true),
            timer: TickTimer::new(tick_duration),
        }
    }

    pub const fn reset(&mut self) {
        self.status.reset();
        self.hold_block.reset();
        self.level.reset();
        self.score.reset();
        self.board.reset();
        self.falling_block.reset();
        self.ghost_block_offset.reset();
        self.blocks_queue.reset();
        self.points.reset();
        self.lines.reset();
        self.line_indices.reset();
        self.can_hold.reset();
    }
}
