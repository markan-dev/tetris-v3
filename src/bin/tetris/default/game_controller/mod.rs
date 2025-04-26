use std::hash::Hash;

use tetris::config::Config;
use tetris::core::game::GameOptions;
use tetris::core::game_controller::{GameController, GameControllerImpl};
use tetris::input::Keyboard;
use tetris::input::input_action_id::InputActionId;
use tetris::ui::Ui;

use super::{create_default_game, create_default_timer};

pub fn create_default_game_controller<
    KeyId: Hash + Eq + Copy,
    const BLOCK_SIZE: usize,
    const BLOCK_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
>(
    config: &'static Config<KeyId, BLOCK_SIZE, BLOCK_COUNT>,
    options: GameOptions,
    keyboard: impl Keyboard<Action = InputActionId> + 'static,
    ui: impl Ui<{ BOARD_WIDTH }, { BOARD_HEIGHT }, { BLOCK_QUEUE_SIZE }> + 'static,
) -> impl GameController {
    let timer = create_default_timer();
    let game = create_default_game(config, options, ui);

    GameControllerImpl::new(Box::new(timer), Box::new(keyboard), Box::new(game))
}
