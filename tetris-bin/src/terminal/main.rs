mod config;
mod event_emitter;
mod r#impl;

use tetris_backend::core::app::App;
use tetris_backend::core::app::game::GameOptions;
use tetris_backend::core::app::ui::ColorId;
use tetris_backend::core::math::Vec2I;
use tetris_backend::game::GameComponents;
use tetris_backend::r#impl::{
    BlocksBagImpl,
    GameImpl,
    LevelComputerImpl,
    ScoreComputerImpl,
    tick_duration_computer,
};
use tetris_matrix_ui::r#impl::MatrixUiImpl;
use tetris_matrix_ui::widget::Widget;
use tetris_matrix_ui::widget::stateless::{BoardWidget, DrawBlockWidget};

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
    let options = GameOptions {
        initial_level: 1,
        ghost_block: true,
    };

    let mut rng = rand::rng();
    let mut time = TerminalTimeImpl::new();

    let mut emitter = TerminalEventEmitterImpl::new(&EVENT_EMITTER_CONFIG);

    let mut display =
        TerminalMatrixDisplayImpl::<DISPLAY_X, DISPLAY_Y>::new(&COLORS);

    let board_widget =
        BoardWidget::new(&CUBE_BMP, BOARD_POS, &BLOCK_COLORS, ColorId::BLACK);
    let draw_block_widget =
        DrawBlockWidget::new(&FILLED_BLOCK_BITMAPS, BOARD_POS, CUBE_S);

    let widgets = [
        Widget::Stateless(&board_widget),
        Widget::Stateless(&draw_block_widget),
    ];

    let mut ui = MatrixUiImpl::new(widgets, &mut display);

    let mut bag = BlocksBagImpl::<BLOCK_C>::new(&mut rng);
    let mut level_computer = LevelComputerImpl::new(10, options.initial_level);
    let mut score_computer = ScoreComputerImpl::new(&SCORE_COMPUTER_CONFIG);
    let components = GameComponents {
        blocks_bag: &mut bag,
        level_computer: &mut level_computer,
        score_computer: &mut score_computer,
        tick_duration_coputer: tick_duration_computer,
    };

    let mut game: GameImpl<
        BLOCK_CUBE_C,
        BLOCK_C,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        MAX_SCORED_ACTION_C,
        MAX_POINTS_C,
    > = GameImpl::new(&GAME_CONFIG, &options, components);

    let mut app = App::new(&mut time, &mut emitter, &mut game, &mut ui);

    app.run();
}
