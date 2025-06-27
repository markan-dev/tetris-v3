use core::time::Duration;

use tetris_core::block::BlocksBag;
use tetris_core::ui::Ui;
use tetris_core::{Board, ScoreComputer};

use crate::constants::MAX_SCORED_ACTIONS;

pub struct GameComponents<
    'a,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_LENGTH: usize,
> {
    pub board: &'a mut dyn Board<BOARD_WIDTH, BOARD_HEIGHT>,
    pub blocks_bag: &'a mut dyn BlocksBag,
    pub level_computer: &'a dyn Fn(u64, u64) -> u64,
    pub score_computer: &'a mut dyn ScoreComputer<MAX_SCORED_ACTIONS>,
    pub tick_duration_coputer: &'a dyn Fn(u64) -> Duration,
    pub ui: &'a mut dyn Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_LENGTH>,
}
