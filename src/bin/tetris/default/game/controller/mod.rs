use tetris::config::Config;
use tetris::core::game::GameController;
use tetris::core::score_computer::PointsLabel;
use tetris::input::{InputReader, KeyId};
use tetris::ui::Ui;

use super::create_default_game;

pub fn create_default_game_controller<
    T: KeyId,
    const BLOCK_SIZE: usize,
    const BLOCK_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
>(
    config: &'static Config<T, BLOCK_SIZE, BLOCK_COUNT>,
    input_reader: impl InputReader<T> + 'static,
    ui: impl Ui<
        { BOARD_WIDTH },
        { BOARD_HEIGHT },
        { BLOCK_QUEUE_SIZE },
        PointsLabel = PointsLabel,
    > + 'static,
) -> GameController<T> {
    let game = create_default_game(config, ui);

    GameController::new(
        &config.controller,
        Box::new(input_reader),
        Box::new(game),
    )
}
