mod default;

use default::create_default_game_controller;
use tetris::core::game_controller::GameController;
use tetris::prelude::*;

fn main() {
    let mut game_controller = create_default_game_controller(
        &CONFIG,
        ConsoleKeyboardImpl::new(),
        ConsoleUiImpl::<10, 20, 3>::new(),
    );

    game_controller.play();
}
