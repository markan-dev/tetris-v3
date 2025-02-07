use std::hash::Hash;

use tetris::config::Config;
use tetris::core::game_controller::{GameController, GameControllerImpl};
use tetris::core::score_computer::PointsLabel;
use tetris::input::{ControlsImpl, Keyboard};
use tetris::ui::Ui;

use super::create_default_game;

pub fn create_default_game_controller<
    KeyId: Hash + Eq + Copy,
    const BLOCK_SIZE: usize,
    const BLOCK_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
>(
    config: &'static Config<KeyId, BLOCK_SIZE, BLOCK_COUNT>,
    keyboard: impl Keyboard<KeyId = KeyId> + 'static,
    ui: impl Ui<
        { BOARD_WIDTH },
        { BOARD_HEIGHT },
        { BLOCK_QUEUE_SIZE },
        PointsLabel = PointsLabel,
    > + 'static,
) -> impl GameController + 'static {
    let controls = ControlsImpl::new(&config.controls);
    let game = create_default_game(config, ui);

    GameControllerImpl::new(
        Box::new(controls),
        Box::new(keyboard),
        Box::new(game),
    )
}
