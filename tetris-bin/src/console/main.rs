mod config;
mod keyboard;
mod matrix_display;
mod time;

use tetris_64x64_matrix_ui::{MatrixUiImpl, UiOptions};
use tetris_backend::core::game::GameController;
use tetris_backend::game::{GameComponents, GameOptions};
use tetris_backend::r#impl::{
    BlocksBagImpl,
    BoardImpl,
    GameControllerImpl,
    GameImpl,
    ScoreComputerImpl,
};

use crate::config::game::computer::{
    LEVEL_COMPUTER,
    SCORE_COMPUTER_CONFIG,
    TICK_DURATION_COMPUTER,
};
use crate::config::game::{BLOCK_COUNT, CONTROLS, GAME_CONFIG};
use crate::config::ui::{COLORS, UI_CONFIG};
use crate::keyboard::ConsoleKeyboardImpl;
use crate::matrix_display::ConsoleMatrixDisplayImpl;
use crate::time::ConsoleTimeImpl;

fn main() {
    let ui_options = UiOptions {
        animations_enabled: true,
    };

    let game_options = GameOptions {
        initial_level: 1,
        ghost_enabled: true,
    };

    let mut keyboard = ConsoleKeyboardImpl::new(&CONTROLS);
    let mut display = ConsoleMatrixDisplayImpl::new(&COLORS);
    let mut time = ConsoleTimeImpl::new(std::time::SystemTime::now);
    let mut rng = rand::rng();

    let mut board = BoardImpl::new();
    let mut bag = BlocksBagImpl::<BLOCK_COUNT>::new(&mut rng);
    let mut score_computer = ScoreComputerImpl::new(&SCORE_COMPUTER_CONFIG);
    let mut ui = MatrixUiImpl::new(&UI_CONFIG, ui_options, &mut display);

    let components = GameComponents {
        board: &mut board,
        blocks_bag: &mut bag,
        level_computer: &LEVEL_COMPUTER,
        score_computer: &mut score_computer,
        tick_duration_coputer: &TICK_DURATION_COMPUTER,
        ui: &mut ui,
    };

    let mut game = GameImpl::new(&GAME_CONFIG, game_options, components);
    let mut app = GameControllerImpl::new(&mut time, &mut keyboard, &mut game);

    app.play();
}
