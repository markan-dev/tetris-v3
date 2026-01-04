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
use tetris_matrix_ui::widget::Widget;
use tetris_matrix_ui::widget::block_renderer::CenteredBlockRendererImpl;
use tetris_matrix_ui::widget::stateful::BlockWidget;
use tetris_matrix_ui::widget::stateless::{
    BackgroundWidget,
    BlockQueueWidget,
    BoardWidget,
    HoldBlockWidget,
    StatusWidget,
};
pub use time::*;

use crate::config::backend::{
    BLOCK_C,
    BLOCK_CUBE_C,
    BLOCK_POINTS,
    BLOCK_QUEUE_L,
    BOARD_X,
    BOARD_Y,
    INITIAL_BLOCK_POSITION,
    MAX_POINTS_C,
    MAX_SCORED_ACTION_C,
    POOL_DURATION,
    SCORE_COMPUTER_CONFIG,
    key_events,
};
use crate::config::ui::{
    BG_COLOR,
    BLOCK_BMP_X,
    BLOCK_BMP_Y,
    BLOCK_COLORS,
    BLOCK_QUEUE_POS,
    BOARD_POS,
    BORDER_BITMAP,
    COLORS,
    CUBE_S,
    DISPLAY_X,
    DISPLAY_Y,
    HOLD_BLOCK_POS,
    status_modals,
};
use crate::event_emitter::{EventEmitterConfig, TerminalEventEmitterImpl};
use crate::{TerminalMatrixDisplayImpl, TerminalTimeImpl};

fn main() {
    let options = GameOptions { initial_level: 1 };

    let mut rng = rand::rng();
    let mut time = TerminalTimeImpl::new();

    let emitter_config = EventEmitterConfig {
        key_events,
        pool_duration: POOL_DURATION,
    };
    let mut emitter = TerminalEventEmitterImpl::new(emitter_config);

    let mut display =
        TerminalMatrixDisplayImpl::<DISPLAY_X, DISPLAY_Y>::new(&COLORS);

    let bg_widget = BackgroundWidget::new(&BORDER_BITMAP);
    let block_renderer = CenteredBlockRendererImpl::new(
        &BLOCK_POINTS,
        &BLOCK_COLORS,
        CUBE_S,
        BG_COLOR,
    );
    let hold_block_widget = HoldBlockWidget::<BLOCK_BMP_X, BLOCK_BMP_Y>::new(
        &block_renderer,
        HOLD_BLOCK_POS,
    );
    let board_widget =
        BoardWidget::new(CUBE_S, BOARD_POS, &BLOCK_COLORS, BG_COLOR);
    let mut block_widget = BlockWidget::new(
        &BLOCK_POINTS,
        &BLOCK_COLORS,
        BOARD_POS,
        CUBE_S,
        BG_COLOR,
    );
    let block_queue_widget = BlockQueueWidget::<BLOCK_BMP_X, BLOCK_BMP_Y>::new(
        &block_renderer,
        BLOCK_QUEUE_POS,
    );
    let status_widget = StatusWidget::new(status_modals);

    let widgets = [
        Widget::Stateless(&bg_widget),
        Widget::Stateless(&hold_block_widget),
        Widget::Stateless(&board_widget),
        Widget::Stateful(&mut block_widget),
        Widget::Stateless(&block_queue_widget),
        Widget::Stateless(&status_widget),
    ];

    let mut ui = MatrixUiImpl::new(widgets, &mut display);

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
    let config = GameConfig {
        block_points: &BLOCK_POINTS,
        initial_block_pos: INITIAL_BLOCK_POSITION,
    };
    let mut game: GameImpl<
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_C,
        BLOCK_QUEUE_L,
        MAX_SCORED_ACTION_C,
        MAX_POINTS_C,
    > = GameImpl::new(config, &options, components);

    let mut app = App::new(&mut time, &mut emitter, &mut game, &mut ui);

    let _ = app.run();
}
