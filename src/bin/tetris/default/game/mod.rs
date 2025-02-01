mod controller;

use std::hash::Hash;

pub use controller::*;
use rand::rng;
use tetris::config::Config;
use tetris::core::FixedLevelComputerImpl;
use tetris::core::game::{Game, GameImpl};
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
    let timer = create_default_timer(config.game_options.initial_level);
    let level_computer = FixedLevelComputerImpl::new(10);
    let score_computer = ScoreComputerImpl::new(&config.score_computer);
    let rng = rng();

    GameImpl::<
        PointsLabel,
        { BLOCK_SIZE },
        { BLOCK_COUNT },
        { BLOCK_QUEUE_SIZE },
        { BOARD_WIDTH },
        { BOARD_HEIGHT },
    >::new(
        &config.game,
        &config.game_options,
        Box::new(level_computer),
        Box::new(score_computer),
        Box::new(timer),
        Box::new(rng),
        Box::new(ui),
    )
}
