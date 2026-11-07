use core::array::from_fn;

use crate::arrayvec::ArrayVec;
use crate::backend::game::{GameComponents, GameConfig, GameStatus};
use crate::block::{Block, BlockId};
use crate::computer::score_computer::Points;
use crate::math::{Point, Translate};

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
    pub board_buf: [[Option<BlockId>; BOARD_X]; BOARD_Y],
    pub block: Block,
    pub drop_distance: i32,
    pub block_queue: [BlockId; BLOCK_QUEUE_L],
    pub score: u64,
    pub level: u64,
    pub lines: u64,
    pub can_hold: bool,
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
    pub fn new<const BLOCK_C: usize, const MAX_SCORED_ACTION_C: usize>(
        cp: &mut GameComponents<
            BOARD_X,
            BOARD_Y,
            BLOCK_CUBE_C,
            BLOCK_QUEUE_L,
            MAX_SCORED_ACTION_C,
            MAX_POINTS_C,
        >,
        config: &GameConfig<BLOCK_CUBE_C, BLOCK_C>,
    ) -> Self {
        Self {
            status: GameStatus::Initialized,
            hold_block: None,
            level: config.level,
            score: 0,
            board_buf: [[None; _]; _],
            block: Block::new(
                cp.block_bag.next(),
                config.initial_block_position,
                0,
            ),
            drop_distance: BOARD_Y as i32 - config.initial_block_position.y - 1,
            block_queue: from_fn(|_| cp.block_bag.next()),
            lines: 0,
            can_hold: true,
            line_indices: ArrayVec::new(),
            points: ArrayVec::new(),
        }
    }

    #[must_use]
    pub const fn status(&self) -> GameStatus {
        self.status
    }

    #[must_use]
    pub const fn hold_block(&self) -> Option<BlockId> {
        self.hold_block
    }

    #[must_use]
    pub const fn board_buf(&self) -> &[[Option<BlockId>; BOARD_X]; BOARD_Y] {
        &self.board_buf
    }

    #[must_use]
    pub const fn block(&self) -> Block {
        self.block
    }

    #[must_use]
    pub const fn ghost_block(&self) -> Block {
        let offset = Point::new(0, self.drop_distance);
        self.block.translated(offset)
    }

    #[must_use]
    pub const fn drop_distance(&self) -> i32 {
        self.drop_distance
    }

    #[must_use]
    pub const fn block_queue(&self) -> &[BlockId; BLOCK_QUEUE_L] {
        &self.block_queue
    }

    #[must_use]
    pub const fn score(&self) -> u64 {
        self.score
    }

    #[must_use]
    pub const fn level(&self) -> u64 {
        self.level
    }

    #[must_use]
    pub const fn lines(&self) -> u64 {
        self.lines
    }

    #[must_use]
    pub const fn can_hold(&self) -> bool {
        self.can_hold
    }

    #[must_use]
    pub const fn line_indices(&self) -> &ArrayVec<usize, BLOCK_CUBE_C> {
        &self.line_indices
    }

    #[must_use]
    pub const fn points(&self) -> &ArrayVec<Points, MAX_POINTS_C> {
        &self.points
    }
}
