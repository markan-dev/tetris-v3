pub mod blocks_bag;
pub mod board;
pub mod score_computer;

use std::time::Duration;

use blocks_bag::BlocksBag;
use board::Board;
use score_computer::ScoreComputer;

use crate::core::constants::{
    BOARD_HEIGHT,
    BOARD_WIDTH,
    MAX_SCORED_ACTIONS,
};
use crate::ui::Ui;

pub struct GameComponents<'a> {
    pub board: &'a mut dyn Board<BOARD_WIDTH, BOARD_HEIGHT>,
    pub blocks_bag: &'a mut dyn BlocksBag,
    pub level_computer: &'a dyn Fn(u64, u64) -> u64,
    pub score_computer: &'a mut dyn ScoreComputer<MAX_SCORED_ACTIONS>,
    pub tick_duration_coputer: &'a dyn Fn(u64) -> Duration,
    pub ui: &'a mut dyn Ui,
}
