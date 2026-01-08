use tetris_core::game::Board;
use tetris_core::game::block::{BlockBag, BlockQueue};
use tetris_core::game::computers::score_computer::ScoreComputer;
use tetris_core::game::computers::{LevelComputer, TickDurationComputer};

pub struct GameComponents<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_SCORED_ACTION_C: usize,
    const MAX_POINTS_C: usize,
> {
    pub block_bag: &'a mut dyn BlockBag,
    pub block_queue: &'a dyn BlockQueue<BLOCK_QUEUE_L>,
    pub board: &'a dyn Board<BOARD_X, BOARD_Y, BLOCK_CUBE_C>,
    pub level_computer: &'a mut dyn LevelComputer,
    pub score_computer: &'a mut dyn ScoreComputer<MAX_SCORED_ACTION_C, MAX_POINTS_C>,
    pub tick_duration_computer: &'a dyn TickDurationComputer,
}
