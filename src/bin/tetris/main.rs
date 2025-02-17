mod default;

use default::create_default_game_controller;
use tetris::input::ControlsImpl;
use tetris::prelude::*;

fn main() {
    let controls = ControlsImpl::new(&CONFIG.controls);
    let mut game_controller = create_default_game_controller(
        &CONFIG,
        ConsoleKeyboardImpl::new(Box::new(controls)),
        ConsoleUiImpl::<10, 20, 3>::new(),
    );
    game_controller.play();
}
