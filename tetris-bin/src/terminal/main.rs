mod config;
mod matrix_display;
mod time;

pub use matrix_display::*;

pub mod event_emitter;
use tetris_backend::core::App;
use tetris_backend::core::game::GameOptions;
use tetris_backend::game::{GameComponents, GameConfig, GameImpl};
use tetris_backend::score_computer::ScoreComputerImpl;
use tetris_backend::{
    BlockBagImpl,
    BlockQueueImpl,
    BoardImpl,
    LevelComputerImpl,
    TickDurationComputerImpl,
};
use tetris_matrix_ui::MatrixUiImpl;
use tetris_matrix_ui::widgets::Widget;
use tetris_matrix_ui::widgets::stateful::BlockWidget;
use tetris_matrix_ui::widgets::stateless::{
    BackgroundWidget,
    BlockQueueWidget,
    BoardWidget,
    HoldBlockWidget,
    StatusWidget,
};
pub use time::*;

use crate::TerminalTimeImpl;
use crate::config::backend::{
    BLOCK_C,
    BLOCK_CUBE_C,
    BLOCK_POINTS,
    BLOCK_QUEUE_L,
    BOARD_X,
    BOARD_Y,
    EVENT_EMITTER_CONFIG,
    INITIAL_BLOCK_POSITION,
    MAX_POINTS_C,
    MAX_SCORED_ACTION_C,
    SCORE_COMPUTER_CONFIG,
};
use crate::config::ui::{
    BG_COLOR,
    BLOCK_COLORS,
    BLOCK_QUEUE_POS,
    BOARD_POS,
    BORDER_BITMAP,
    CENTERED_BLOCK_BITMAPS,
    COLOR_C,
    COLORS,
    CUBE_BMP,
    CUBE_S,
    DISPLAY_X,
    DISPLAY_Y,
    FILLED_BLOCK_BITMAPS,
    HOLD_BLOCK_POS,
    status_modals,
};
use crate::event_emitter::TerminalEventEmitterImpl;

fn main() {
    let mut time = TerminalTimeImpl::new();

    let mut emitter = TerminalEventEmitterImpl::new(&EVENT_EMITTER_CONFIG);

    let config = GameConfig {
        block_points: &BLOCK_POINTS,
        initial_block_pos: INITIAL_BLOCK_POSITION,
    };

    let options = GameOptions { initial_level: 1 };

    let mut rng = rand::rng();
    let mut block_bag = BlockBagImpl::<BLOCK_C>::new(&mut rng);
    let mut level_computer = LevelComputerImpl::new(options.initial_level, 10);
    let mut score_computer = ScoreComputerImpl::new(&SCORE_COMPUTER_CONFIG);
    let components = GameComponents {
        block_bag: &mut block_bag,
        block_queue: &BlockQueueImpl,
        board: &BoardImpl,
        level_computer: &mut level_computer,
        score_computer: &mut score_computer,
        tick_duration_computer: &TickDurationComputerImpl,
    };

    let mut game: GameImpl<
        BOARD_X,
        BOARD_Y,
        BLOCK_C,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_SCORED_ACTION_C,
        MAX_POINTS_C,
    > = GameImpl::new(config, &options, components);

    let bg_widget = BackgroundWidget::new(&BORDER_BITMAP);

    let hold_block_widget =
        HoldBlockWidget::new(HOLD_BLOCK_POS, &CENTERED_BLOCK_BITMAPS);

    let board_widget =
        BoardWidget::new(&CUBE_BMP, BOARD_POS, &BLOCK_COLORS, BG_COLOR);

    let mut block_widget =
        BlockWidget::new(&FILLED_BLOCK_BITMAPS, BOARD_POS, CUBE_S, BG_COLOR);

    let block_queue_widget =
        BlockQueueWidget::new(BLOCK_QUEUE_POS, &CENTERED_BLOCK_BITMAPS);

    let status_widget = StatusWidget::new(status_modals);

    let widgets = [
        Widget::Stateless(&bg_widget),
        Widget::Stateless(&hold_block_widget),
        Widget::Stateless(&board_widget),
        Widget::Stateful(&mut block_widget),
        Widget::Stateless(&block_queue_widget),
        Widget::Stateless(&status_widget),
    ];

    let mut display =
        TerminalMatrixDisplayImpl::<DISPLAY_X, DISPLAY_Y, COLOR_C>::new(
            &COLORS,
        );

    let mut ui = MatrixUiImpl::new(widgets, &mut display);

    let mut app = App::new(&mut time, &mut emitter, &mut game, &mut ui);

    let _ = app.run();
}
