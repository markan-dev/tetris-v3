use std::hash::Hash;

use rand::rng;
use tetris::config::Config;
use tetris::core::game::components::GameComponents;
use tetris::core::game::components::blocks_bag::BlocksBagImpl;
use tetris::core::game::components::board::BoardImpl;
use tetris::core::game::components::level_computer::FixedLevelComputerImpl;
use tetris::core::game::components::score_computer::ScoreComputerImpl;
use tetris::core::game::{Game, GameImpl, GameOptions};
use tetris::ui::Ui;

pub fn create_game<
    KeyId: Hash + Eq + Copy,
    const BLOCK_SIZE: usize,
    const BLOCK_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BORDERS: usize,
>(
    config: &'static Config<KeyId, BLOCK_SIZE, BLOCK_COUNT, BORDERS>,
    options: GameOptions,
    ui: impl Ui<
        { BOARD_WIDTH },
        { BOARD_HEIGHT },
        { BLOCK_SIZE },
        { BLOCK_QUEUE_SIZE },
    > + 'static,
) -> impl Game {
    let board = BoardImpl::new();
    let bag = BlocksBagImpl::new(config.block_ids, Box::new(rng()));
    let level_computer = FixedLevelComputerImpl::new(10);
    let score_computer = ScoreComputerImpl::new(&config.score_computer);

    let components = GameComponents {
        board: Box::new(board),
        blocks_bag: Box::new(bag),
        level_computer: Box::new(level_computer),
        score_computer: Box::new(score_computer),
        ui: Box::new(ui),
    };

    GameImpl::<
        { BLOCK_SIZE },
        { BLOCK_COUNT },
        { BLOCK_QUEUE_SIZE },
        { BOARD_WIDTH },
        { BOARD_HEIGHT },
    >::new(&config.game, &options, components)
}
