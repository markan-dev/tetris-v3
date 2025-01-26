mod default;

use default::game::controller::create_default_game_controller;
use tetris::prelude::*;

fn main() {
    let mut game_controller = create_default_game_controller(
        &CONFIG,
        ConsoleInputReaderImpl::new(),
        ConsoleUiImpl::<10, 20, 3>::new(),
    );

    game_controller.play();

    println!("{:?}\r", game_controller.get_stats());
}
