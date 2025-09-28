use core::time::Duration;

use tetris_core::app::game::LevelComputer;
use tetris_core::app::game::block::BlocksBag;
use tetris_core::app::game::score_computer::ScoreComputer;

pub struct GameComponents<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const MAX_SCORED_ACTION_C: usize,
    const MAX_POINTS_C: usize,
> {
    pub blocks_bag: &'a mut dyn BlocksBag,
    pub level_computer: &'a mut dyn LevelComputer,
    pub score_computer: &'a mut dyn ScoreComputer<MAX_SCORED_ACTION_C, MAX_POINTS_C>,
    pub tick_duration_coputer: fn(u64) -> Duration,
}
