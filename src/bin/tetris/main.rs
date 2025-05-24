mod default;

use default::create_game_controller;
use tetris::prelude::*;
use tetris::ui::ConsoleUIMatrixImpl;

fn main() {
    let controls = ControlsImpl::new(&CONFIG.controls);
    let keyboard = ConsoleKeyboardImpl::new(Box::new(controls));

    let ui = MatrixUiImpl::<64, 64, 10, 20, 3>::new(Box::new(
        ConsoleUIMatrixImpl::new(),
    ));

    let options = GameOptions {
        initial_level: 1,
        ghost_enabled: true,
    };

    let mut game_controller =
        create_game_controller(&CONFIG, options, keyboard, ui);
    game_controller.play();
}
