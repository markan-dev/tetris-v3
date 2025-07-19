mod config;
mod event_emitter;
mod matrix_display;
mod time;

use std::time::{Duration, SystemTime};

use tetris_backend::core::game::GameOptions;
use tetris_backend::core::{App, TickTimer};
use tetris_backend::game::GameComponents;
use tetris_backend::r#impl::{
    BlocksBagImpl,
    BoardImpl,
    GameImpl,
    ScoreComputerImpl,
};
use tetris_matrix_ui::MatrixUiImpl;

use crate::config::game::{
    BLOCK_C,
    BLOCK_CUBE_C,
    BLOCK_QUEUE_L,
    BOARD_X,
    BOARD_Y,
    EVENT_EMITTER_CONFIG,
    GAME_CONFIG,
    LEVEL_COMPUTER,
    MAX_POINTS_C,
    SCORE_COMPUTER_CONFIG,
    TICK_DURATION_COMPUTER,
};
use crate::config::ui::{COLORS, DISPLAY_X, DISPLAY_Y};
use crate::event_emitter::ConsoleEventEmitterImpl;
use crate::matrix_display::ConsoleMatrixDisplayImpl;
use crate::time::ConsoleTimeImpl;

fn main() {
    let game_options = GameOptions { initial_level: 1 };

    let mut emitter = ConsoleEventEmitterImpl::new(&EVENT_EMITTER_CONFIG);
    let mut display =
        ConsoleMatrixDisplayImpl::<DISPLAY_X, DISPLAY_Y>::new(&COLORS);
    let mut time = ConsoleTimeImpl::new(SystemTime::now);
    let mut rng = rand::rng();

    let mut board = BoardImpl::<BOARD_X, BOARD_Y>::new();
    let mut bag = BlocksBagImpl::<BLOCK_C>::new(&mut rng);
    let mut score_computer = ScoreComputerImpl::new(&SCORE_COMPUTER_CONFIG);
    let mut ui = MatrixUiImpl::new(&mut display);

    let components = GameComponents {
        board: &mut board,
        blocks_bag: &mut bag,
        level_computer: &LEVEL_COMPUTER,
        score_computer: &mut score_computer,
        tick_duration_coputer: &TICK_DURATION_COMPUTER,
        tick_timer: TickTimer::new(Duration::ZERO),
    };

    let mut game: GameImpl<
        BLOCK_CUBE_C,
        BLOCK_C,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
    > = GameImpl::new(&GAME_CONFIG, game_options, components);

    let mut app = App::new(&mut time, &mut emitter, &mut game, &mut ui);

    app.play();
}
