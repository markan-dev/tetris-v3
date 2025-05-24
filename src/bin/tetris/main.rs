mod default;

use default::{
    create_console_keyboard, create_console_ui, create_game_controller,
};
use tetris::prelude::*;

fn main() {
    let options = GameOptions {
        initial_level: 1,
        ghost_enabled: true,
    };
    let keyboard = create_console_keyboard(&CONFIG.controls);
    let ui = create_console_ui::<64, 64, 10, 20, 3>(&CONFIG.ui);

    let mut game_controller =
        create_game_controller(&CONFIG, options, keyboard, ui);
    game_controller.play();
}
