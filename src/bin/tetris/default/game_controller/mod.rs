use std::hash::Hash;

use tetris::config::Config;
use tetris::core::game::GameOptions;
use tetris::core::game_controller::{GameController, GameControllerImpl};
use tetris::input::input_action_id::InputActionId;
use tetris::input::keyboard::Keyboard;
use tetris::ui::Ui;

use super::{create_game, create_timer};

pub fn create_game_controller<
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
    keyboard: impl Keyboard<Action = InputActionId> + 'static,
    ui: impl Ui<
        { BOARD_WIDTH },
        { BOARD_HEIGHT },
        { BLOCK_SIZE },
        { BLOCK_QUEUE_SIZE },
    > + 'static,
) -> impl GameController {
    let timer = create_timer();
    let game = create_game(config, options, ui);

    GameControllerImpl::new(Box::new(timer), Box::new(keyboard), Box::new(game))
}
