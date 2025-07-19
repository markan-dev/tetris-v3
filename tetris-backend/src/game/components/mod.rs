use core::time::Duration;

use tetris_core::block::BlocksBag;
use tetris_core::{Board, ScoreComputer, TickTimer};

pub struct GameComponents<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const MAX_POINTS_C: usize,
> {
    pub board: &'a mut dyn Board<BOARD_X, BOARD_Y>,
    pub blocks_bag: &'a mut dyn BlocksBag,
    pub level_computer: &'a dyn Fn(u64, u64) -> u64,
    pub score_computer: &'a mut dyn ScoreComputer<MAX_POINTS_C>,
    pub tick_duration_coputer: &'a dyn Fn(u64) -> Duration,
    pub tick_timer: TickTimer,
}
