use std::hash::Hash;

use rand::rng;
use tetris::config::Config;
use tetris::core::game::blocks_bag::BlocksBagImpl;
use tetris::core::game::board::BoardImpl;
use tetris::core::game::level_computer::FixedLevelComputerImpl;
use tetris::core::game::score_computer::{PointsLabel, ScoreComputerImpl};
use tetris::core::game::{Game, GameComponents, GameImpl, GameOptions};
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
    let board = BoardImpl::new();
    let bag = BlocksBagImpl::new(config.game.block_names, Box::new(rng()));
    let timer = create_default_timer();
    let level_computer = FixedLevelComputerImpl::new(10);
    let score_computer = ScoreComputerImpl::new(&config.score_computer);

    let components = GameComponents {
        board: Box::new(board),
        blocks_bag: Box::new(bag),
        timer: Box::new(timer),
        level_computer: Box::new(level_computer),
        score_computer: Box::new(score_computer),
        ui: Box::new(ui),
    };

    let game_options = GameOptions { initial_level: 1 };

    GameImpl::<
        PointsLabel,
        { BLOCK_SIZE },
        { BLOCK_COUNT },
        { BLOCK_QUEUE_SIZE },
        { BOARD_WIDTH },
        { BOARD_HEIGHT },
    >::new(&config.game, &game_options, components)
}
