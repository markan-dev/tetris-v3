mod config;
mod keyboard;
mod matrix_display;
mod time;

use config::{
    BLOCK_COUNT,
    COLORS,
    CONTROLS,
    GAME_CONFIG,
    GAME_OPTIONS,
    LEVEL_COMPUTER,
    SCORE_COMPUTER_CONFIG,
    TICK_DURATION_COMPUTER,
    UI_CONFIG,
    UI_OPTIONS,
};
use tetris_backend::core::game::GameController;
use tetris_backend::game::GameComponents;
use tetris_backend::r#impl::{
    BlocksBagImpl,
    BoardImpl,
    GameControllerImpl,
    GameImpl,
    ScoreComputerImpl,
};
use tetris_matrix_ui::MatrixUiImpl;

use crate::keyboard::ConsoleKeyboardImpl;
use crate::matrix_display::ConsoleMatrixDisplayImpl;
use crate::time::ConsoleTimeImpl;

fn main() {
    let mut keyboard = ConsoleKeyboardImpl::new(&CONTROLS);
    let mut matrix_display = ConsoleMatrixDisplayImpl::new(&COLORS);
    let mut time = ConsoleTimeImpl::new(std::time::SystemTime::now);
    let mut rng = rand::rng();

    let mut board = BoardImpl::new();
    let mut bag = BlocksBagImpl::<BLOCK_COUNT>::new(&mut rng);
    let mut score_computer = ScoreComputerImpl::new(&SCORE_COMPUTER_CONFIG);
    let mut ui =
        MatrixUiImpl::new(&UI_CONFIG, &UI_OPTIONS, &mut matrix_display);

    let components = GameComponents {
        board: &mut board,
        blocks_bag: &mut bag,
        level_computer: &LEVEL_COMPUTER,
        score_computer: &mut score_computer,
        tick_duration_coputer: &TICK_DURATION_COMPUTER,
        ui: &mut ui,
    };

    let mut game = GameImpl::new(&GAME_CONFIG, &GAME_OPTIONS, components);
    let mut controller =
        GameControllerImpl::new(&mut time, &mut keyboard, &mut game);

    controller.play();
}
