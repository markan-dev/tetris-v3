use core::array::from_fn;

use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::{Block, BlockId};
use tetris_core::computers::score_computer::Points;

use crate::game::{GameComponents, GameConfig, GameStatus};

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
> Default
    for GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>
{
    fn default() -> Self {
        Self {
            status: GameStatus::Initialized,
            hold_block: None,
            board_buf: [[None; _]; _],
            block: Block::default(),
            drop_distance: 0,
            block_queue: [BlockId::default(); _],
            score: 0,
            level: 0,
            lines: 0,
            can_hold: true,
            line_indices: ArrayVec::new(),
            points: ArrayVec::new(),
        }
    }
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
}
