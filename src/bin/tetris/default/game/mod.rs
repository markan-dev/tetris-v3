mod controller;

use std::hash::Hash;

pub use controller::*;
use rand::rng;
use tetris::config::Config;
use tetris::core::FixedLevelComputerImpl;
use tetris::core::board::BoardImpl;
use tetris::core::game::{Game, GameComponents, GameImpl};
use tetris::core::score_computer::{PointsLabel, ScoreComputerImpl};
use tetris::ui::Ui;

use super::create_default_timer;

pub fn create_default_game<
    KeyId: Hash + Eq + Copy,
    const BLOCK_SIZE: usize,
    const BLOCK_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
>(
    config: &'static Config<KeyId, BLOCK_SIZE, BLOCK_COUNT>,
    ui: impl Ui<
        { BOARD_WIDTH },
        { BOARD_HEIGHT },
        { BLOCK_QUEUE_SIZE },
        PointsLabel = PointsLabel,
    > + 'static,
) -> impl Game {
    let components = GameComponents {
        board: Box::new(BoardImpl::new()),
        timer: Box::new(create_default_timer(
            config.game_options.initial_level,
        )),
        level_computer: Box::new(FixedLevelComputerImpl::new(10)),
        score_computer: Box::new(ScoreComputerImpl::new(
            &config.score_computer,
        )),
        rng: Box::new(rng()),
        ui: Box::new(ui),
    };

    GameImpl::<
        PointsLabel,
        { BLOCK_SIZE },
        { BLOCK_COUNT },
        { BLOCK_QUEUE_SIZE },
        { BOARD_WIDTH },
        { BOARD_HEIGHT },
    >::new(&config.game, &config.game_options, components)
}
