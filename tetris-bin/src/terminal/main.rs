mod config;
mod event_emitter;
mod matrix_display;
mod time;

use tetris_backend::core::App;
use tetris_backend::core::game::GameOptions;
use tetris_backend::game::GameComponents;
use tetris_backend::r#impl::{
    BlocksBagImpl,
    BoardImpl,
    GameImpl,
    ScoreComputerImpl,
};
use tetris_matrix_ui::MatrixUiImpl;

use crate::config::backend::{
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
use crate::event_emitter::TerminalEventEmitterImpl;
use crate::matrix_display::TerminalMatrixDisplayImpl;
use crate::time::TerminalTimeImpl;

fn main() {
    let game_options = GameOptions { initial_level: 1 };

    let mut rng = rand::rng();
    let mut time = TerminalTimeImpl::new();

    let mut emitter = TerminalEventEmitterImpl::new(&EVENT_EMITTER_CONFIG);

    let widgets = [];
    let stateful_widgets = [];
    let mut display =
        TerminalMatrixDisplayImpl::<DISPLAY_X, DISPLAY_Y>::new(&COLORS);
    let mut ui = MatrixUiImpl::new(widgets, stateful_widgets, &mut display);

    let mut board = BoardImpl::<BOARD_X, BOARD_Y>::new();
    let mut bag = BlocksBagImpl::<BLOCK_C>::new(&mut rng);
    let mut score_computer = ScoreComputerImpl::new(&SCORE_COMPUTER_CONFIG);
    let components = GameComponents {
        board: &mut board,
        blocks_bag: &mut bag,
        level_computer: &LEVEL_COMPUTER,
        score_computer: &mut score_computer,
        tick_duration_coputer: &TICK_DURATION_COMPUTER,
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

    app.run();
}
