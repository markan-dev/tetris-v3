mod config;
mod event_emitter;
mod r#impl;

use tetris_backend::core::app::App;
use tetris_backend::core::app::game::GameOptions;
use tetris_backend::core::app::game::block::BlockQueueImpl;
use tetris_backend::game::GameComponents;
use tetris_backend::r#impl::{
    BlocksBagImpl,
    BoardImpl,
    GameImpl,
    LevelComputerImpl,
    ScoreComputerImpl,
    tick_duration_computer,
};
use tetris_matrix_ui::r#impl::MatrixUiImpl;
use tetris_matrix_ui::widget::Widget;
use tetris_matrix_ui::widget::stateful::BlockWidget;
use tetris_matrix_ui::widget::stateless::BoardWidget;

use crate::config::backend::{
    BLOCK_C,
    BLOCK_CUBE_C,
    BLOCK_QUEUE_L,
    BOARD_X,
    BOARD_Y,
    EVENT_EMITTER_CONFIG,
    GAME_CONFIG,
    MAX_POINTS_C,
    MAX_SCORED_ACTION_C,
    SCORE_COMPUTER_CONFIG,
};
use crate::config::ui::{
    BG_COLOR,
    BLOCK_COLORS,
    BOARD_POS,
    COLORS,
    CUBE_BMP,
    CUBE_S,
    DISPLAY_X,
    DISPLAY_Y,
    FILLED_BLOCK_BITMAPS,
};
use crate::r#impl::{
    TerminalEventEmitterImpl,
    TerminalMatrixDisplayImpl,
    TerminalTimeImpl,
};

fn main() {
    let options = GameOptions { initial_level: 1 };

    let mut rng = rand::rng();
    let mut time = TerminalTimeImpl::new();

    let mut emitter = TerminalEventEmitterImpl::new(&EVENT_EMITTER_CONFIG);

    let mut display =
        TerminalMatrixDisplayImpl::<DISPLAY_X, DISPLAY_Y>::new(&COLORS);

    let board_widget =
        BoardWidget::new(&CUBE_BMP, BOARD_POS, &BLOCK_COLORS, BG_COLOR);
    let mut block_widget =
        BlockWidget::new(&FILLED_BLOCK_BITMAPS, BOARD_POS, CUBE_S, BG_COLOR);

    let widgets = [
        Widget::Stateless(&board_widget),
        Widget::Stateful(&mut block_widget),
    ];

    let mut ui = MatrixUiImpl::new(widgets, &mut display);

    let mut bag = BlocksBagImpl::<BLOCK_C>::new(&mut rng);
    let mut level_computer = LevelComputerImpl::new(10, options.initial_level);
    let mut score_computer = ScoreComputerImpl::new(&SCORE_COMPUTER_CONFIG);
    let components = GameComponents {
        blocks_bag: &mut bag,
        block_queue: &BlockQueueImpl,
        board: &BoardImpl,
        level_computer: &mut level_computer,
        score_computer: &mut score_computer,
        tick_duration_coputer: tick_duration_computer,
    };

    let mut game: GameImpl<
        BOARD_X,
        BOARD_Y,
        BLOCK_C,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_SCORED_ACTION_C,
        MAX_POINTS_C,
    > = GameImpl::new(&GAME_CONFIG, &options, components);

    let mut app = App::new(&mut time, &mut emitter, &mut game, &mut ui);

    app.run();
}
