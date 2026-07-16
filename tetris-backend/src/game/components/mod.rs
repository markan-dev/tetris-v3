use tetris_core::Board;
use tetris_core::block::{BlockBag, BlockQueue};
use tetris_core::computers::score_computer::ScoreComputer;
use tetris_core::computers::{LevelComputer, TickDurationComputer};
use tetris_core::time::Timer;

pub struct GameComponents<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_SCORED_ACTION_C: usize,
    const MAX_POINTS_C: usize,
> {
    pub timer: Timer,
    pub block_bag: &'a mut dyn BlockBag,
    pub block_queue: &'a dyn BlockQueue<BLOCK_QUEUE_L>,
    pub board: &'a dyn Board<BOARD_X, BOARD_Y, BLOCK_CUBE_C>,
    pub level_computer: &'a mut dyn LevelComputer,
    pub score_computer: &'a mut dyn ScoreComputer<MAX_SCORED_ACTION_C, MAX_POINTS_C>,
    pub tick_duration_computer: &'a dyn TickDurationComputer,
}
