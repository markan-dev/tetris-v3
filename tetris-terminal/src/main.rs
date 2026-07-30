mod config;
mod event_emitter;
mod matrix_display;
mod time;

use tetris_backend::core::arrayvec::ArrayVec;
use tetris_backend::core::avec;
use tetris_backend::core::computers::TickDurationComputer;
use tetris_backend::core::math::{Point, Size};
use tetris_backend::core::time::Timer;
use tetris_backend::game::{GameComponents, GameImpl, GameState};
use tetris_backend::matrix_ui::MatrixUiImpl;
use tetris_backend::matrix_ui::widgets::Widget;
use tetris_backend::matrix_ui::widgets::stateful::{
    ComboCounterWidget,
    LinesAnimationWidget,
    PointsModalWidget,
    ProgressBarWidget,
    StatusModalWidget,
    ValueWidget,
};
use tetris_backend::matrix_ui::widgets::stateless::{
    BackgroundWidget,
    BlockWidget,
    BoardWidget,
    CenteredBlocksWidget,
};
use tetris_backend::score_computer::ScoreComputerImpl;
use tetris_backend::{
    App,
    BlockBagImpl,
    BlockQueueImpl,
    BoardImpl,
    LevelComputerImpl,
    TickDurationComputerImpl,
};
pub use time::*;

use crate::InstantTimeImpl;
use crate::config::backend::{
    BLOCK_C,
    BLOCK_CUBE_C,
    BLOCK_QUEUE_L,
    BOARD_X,
    BOARD_Y,
    GAME_CONFIG,
    LINES_PER_LEVEL,
    MAX_POINTS_C,
    MAX_SCORED_ACTION_C,
    POOL_DURATION,
    SCORE_COMPUTER_CONFIG,
    key_events,
};
use crate::config::ui::{
    B2B_COMBO_COUNTER_CONFIG,
    BG_BITMAP,
    BLOCK_COLORS,
    BLOCK_OUTLINE_BITMAPS,
    BLOCK_QUEUE_FRAME,
    BOARD_CONFIG,
    CUBE_GLYPH,
    DISPLAY_X,
    DISPLAY_Y,
    FILLED_BLOCK_BITMAPS,
    HOLD_BLOCK_FRAME,
    LEVEL_VALUE_CONFIG,
    LINES_ANIMATION_CONFIG,
    LINES_COMBO_COUNTER_CONFIG,
    LINES_PROGRESS_BAR_CONFIG,
    POINTS_MODAL_CONFIG,
    SCORE_VALUE_CONFIG,
    STATUS_MODAL_CONFIG,
    create_points_modal,
    status_modals,
};
use crate::event_emitter::TerminalEventEmitterImpl;
use crate::matrix_display::TerminalMatrixDisplayImpl;

fn main() {
    let mut time = InstantTimeImpl::new();

    let mut emitter = TerminalEventEmitterImpl::new(key_events, POOL_DURATION);

    let mut rng = rand::rng();

    let mut block_bag: BlockBagImpl<BLOCK_C> = BlockBagImpl::new(&mut rng);

    let mut level_computer =
        LevelComputerImpl::new(GAME_CONFIG.level, LINES_PER_LEVEL);

    let mut score_computer: ScoreComputerImpl<MAX_SCORED_ACTION_C, _> =
        ScoreComputerImpl::new(&SCORE_COMPUTER_CONFIG);

    let board = BoardImpl;

    let tick_duration_computer = TickDurationComputerImpl;

    let timer_duration = tick_duration_computer.compute(GAME_CONFIG.level);
    let mut components = GameComponents {
        timer: Timer::new(timer_duration),
        block_bag: &mut block_bag,
        block_queue: &BlockQueueImpl,
        board: &board,
        level_computer: &mut level_computer,
        score_computer: &mut score_computer,
        tick_duration_computer: &tick_duration_computer,
    };

    let state: GameState<
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
    > = GameState::new(&mut components, &GAME_CONFIG);

    let mut game = GameImpl::new(&GAME_CONFIG, state, components);

    let mut lines_animation_widget = LinesAnimationWidget::new(
        &LINES_ANIMATION_CONFIG,
        &BOARD_CONFIG,
        &BLOCK_COLORS,
        &CUBE_GLYPH,
        &FILLED_BLOCK_BITMAPS,
    );

    let bg_widget = BackgroundWidget::new(&BG_BITMAP);

    let hold_block_widget = CenteredBlocksWidget::new(
        |state| state.hold_block.map_or_else(ArrayVec::new, |b| avec![b]),
        HOLD_BLOCK_FRAME,
        &FILLED_BLOCK_BITMAPS,
    );

    let board_widget =
        BoardWidget::new(BOARD_CONFIG.position, &BLOCK_COLORS, &CUBE_GLYPH);

    let ghost_widget = BlockWidget::new(
        |state| state.block.position + Point::y(state.drop_distance),
        &BOARD_CONFIG,
        &BLOCK_OUTLINE_BITMAPS,
    );

    let block_widget = BlockWidget::new(
        |state| state.block.position,
        &BOARD_CONFIG,
        &FILLED_BLOCK_BITMAPS,
    );

    let block_queue_widget = CenteredBlocksWidget::new(
        |state| state.block_queue.into(),
        BLOCK_QUEUE_FRAME,
        &FILLED_BLOCK_BITMAPS,
    );

    let mut score_widget =
        ValueWidget::new(|state| state.score, &SCORE_VALUE_CONFIG);

    let mut level_widget =
        ValueWidget::new(|state| state.level, &LEVEL_VALUE_CONFIG);

    let mut b2b_widget = ComboCounterWidget::new(
        |state| state.points.iter().any(|points| points.label == "B2B"),
        |state| state.points.iter().any(|points| points.label == "C-B2B"),
        &B2B_COMBO_COUNTER_CONFIG,
    );

    let mut combo_widget = ComboCounterWidget::new(
        |state| state.points.iter().any(|points| points.label == "COMBO"),
        |state| state.points.iter().any(|points| points.label == "C-COMBO"),
        &LINES_COMBO_COUNTER_CONFIG,
    );

    let mut lines_widget =
        ProgressBarWidget::new(|state| state.lines, &LINES_PROGRESS_BAR_CONFIG);

    let mut points_widget =
        PointsModalWidget::new(create_points_modal, &POINTS_MODAL_CONFIG);

    let mut status_widget =
        StatusModalWidget::new(status_modals, &STATUS_MODAL_CONFIG);

    let widgets = [
        Widget::Stateless(&bg_widget),
        Widget::Stateful(&mut level_widget),
        Widget::Stateful(&mut b2b_widget),
        Widget::Stateful(&mut combo_widget),
        Widget::Stateful(&mut lines_widget),
        Widget::Stateless(&hold_block_widget),
        Widget::Stateless(&board_widget),
        Widget::Stateless(&ghost_widget),
        Widget::Stateless(&block_widget),
        Widget::Stateful(&mut lines_animation_widget),
        Widget::Stateless(&block_queue_widget),
        Widget::Stateful(&mut score_widget),
        Widget::Stateful(&mut points_widget),
        Widget::Stateful(&mut status_widget),
    ];

    let mut display =
        TerminalMatrixDisplayImpl::new(Size::new(DISPLAY_X, DISPLAY_Y));

    let mut ui = MatrixUiImpl::new(widgets, &mut display);

    let app = App::new(&mut time, &mut emitter, &mut game, &mut ui);

    let _ = app.run();
}
