mod config;
mod event_emitter;
mod r#impl;

use tetris_backend::core::app::App;
use tetris_backend::core::app::game::{GameEvent, GameOptions};
use tetris_backend::game::GameComponents;
use tetris_backend::r#impl::{
    BlocksBagImpl,
    GameImpl,
    LevelComputerImpl,
    ScoreComputerImpl,
    tick_duration_computer,
};
use tetris_matrix_ui::r#impl::MatrixUiImpl;
use tetris_matrix_ui::widget::{Widget, board_widget, create_block_gen_widget};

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
    BLOCK_OUTLINE_BITMAPS,
    COLORS,
    DISPLAY_X,
    DISPLAY_Y,
    FILLED_BLOCK_BITMAPS,
    UI_CONFIG,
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

    let block_widget =
        create_block_gen_widget(&FILLED_BLOCK_BITMAPS, &BLOCK_OUTLINE_BITMAPS);

    let widgets = [
        (GameEvent::LinesChanged, Widget::Stateless(&board_widget)),
        (GameEvent::GeneratedBlock, Widget::Stateless(&block_widget)),
        (GameEvent::SoftDropped, Widget::Stateless(&block_widget)),
        (GameEvent::HardDropped, Widget::Stateless(&block_widget)),
    ];

    let mut ui = MatrixUiImpl::new(&UI_CONFIG, widgets, &mut display);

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
