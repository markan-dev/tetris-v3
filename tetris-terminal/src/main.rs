mod config;
mod event_emitter;
mod matrix_display;
mod time;

use tetris_backend::core::arrayvec::ArrayVec;
use tetris_backend::core::avec;
use tetris_backend::core::math::Size;
use tetris_backend::core::ui::font::Font3_5;
use tetris_backend::game::{GameComponents, GameConfig, GameImpl, GameState};
use tetris_backend::matrix_ui::MatrixUiImpl;
use tetris_backend::matrix_ui::widgets::Widget;
use tetris_backend::matrix_ui::widgets::stateful::{
    AnimatedValueWidget,
    LinesAnimationWidget,
    Wrap,
};
use tetris_backend::matrix_ui::widgets::stateless::{
    BackgroundWidget,
    BlockQueueWidget,
    BlockWidget,
    BoardWidget,
    GhostWidget,
    StatusWidget,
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

use crate::TerminalTimeImpl;
use crate::config::backend::{
    BLOCK_C,
    BLOCK_CUBE_C,
    BLOCK_POINTS,
    BLOCK_QUEUE_L,
    BOARD_X,
    BOARD_Y,
    INITIAL_BLOCK_POSITION,
    INITIAL_LEVEL,
    LINES_PER_LEVEL,
    MAX_POINTS_C,
    MAX_SCORED_ACTION_C,
    POOL_DURATION,
    SCORE_COMPUTER_CONFIG,
    key_events,
};
use crate::config::ui::{
    BG_BITMAP,
    BG_COLOR,
    BLOCK_COLORS,
    BLOCK_OUTLINE_BITMAPS,
    BLOCK_QUEUE_FRAME,
    BOARD_POS,
    CUBE_GLYPH,
    CUBE_S,
    DISPLAY_X,
    DISPLAY_Y,
    FILLED_BLOCK_BITMAPS,
    HOLD_BLOCK_FRAME,
    LEVEL_INITIAL_VALUE,
    LEVEL_POS,
    LINES_ANIMATION_DURATION,
    SCORE_INITIAL_VALUE,
    SCORE_POS,
    VALUE_COLOR,
    VALUE_TRANSITION_DURATION,
    VALUE_WRAP,
    status_modals,
};
use crate::event_emitter::TerminalEventEmitterImpl;
use crate::matrix_display::TerminalMatrixDisplayImpl;

fn main() {
    let mut time = TerminalTimeImpl::new();

    let mut emitter = TerminalEventEmitterImpl::new(key_events, POOL_DURATION);

    let config = GameConfig {
        block_points: &BLOCK_POINTS,
        initial_block_pos: INITIAL_BLOCK_POSITION,
    };

    let mut rng = rand::rng();
    let mut block_bag: BlockBagImpl<BLOCK_C> = BlockBagImpl::new(&mut rng);
    let mut level_computer =
        LevelComputerImpl::new(INITIAL_LEVEL, LINES_PER_LEVEL);
    let mut score_computer: ScoreComputerImpl<MAX_SCORED_ACTION_C, _> =
        ScoreComputerImpl::new(&SCORE_COMPUTER_CONFIG);
    let board = BoardImpl;
    let tick_duration_computer = TickDurationComputerImpl;

    let mut components = GameComponents {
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
    > = GameState::new(&mut components, &config, INITIAL_LEVEL);
    let mut game = GameImpl::new(config, state, components);

    let mut lines_animation_widget = LinesAnimationWidget::new(
        BOARD_POS,
        CUBE_S,
        BG_COLOR,
        LINES_ANIMATION_DURATION,
        &FILLED_BLOCK_BITMAPS,
    );

    let bg_widget = BackgroundWidget::new(&BG_BITMAP);

    let hold_block_widget = BlockQueueWidget::new(
        HOLD_BLOCK_FRAME,
        |state| {
            state
                .hold_block
                .map_or_else(ArrayVec::new, |block| avec![block])
        },
        &FILLED_BLOCK_BITMAPS,
    );

    let board_widget = BoardWidget::new(BOARD_POS, &BLOCK_COLORS, &CUBE_GLYPH);

    let ghost_widget =
        GhostWidget::new(BOARD_POS, CUBE_S, &BLOCK_OUTLINE_BITMAPS);

    let block_widget =
        BlockWidget::new(BOARD_POS, CUBE_S, &FILLED_BLOCK_BITMAPS);

    let block_queue_widget = BlockQueueWidget::new(
        BLOCK_QUEUE_FRAME,
        |state| state.block_queue.into(),
        &FILLED_BLOCK_BITMAPS,
    );

    let mut score_value_widget = AnimatedValueWidget::new(
        SCORE_INITIAL_VALUE,
        |state| state.score,
        SCORE_POS,
        Wrap::<VALUE_WRAP>,
        VALUE_TRANSITION_DURATION,
        &Font3_5,
        VALUE_COLOR,
    );

    let mut level_value_widget = AnimatedValueWidget::new(
        LEVEL_INITIAL_VALUE,
        |state| state.level,
        LEVEL_POS,
        Wrap::<VALUE_WRAP>,
        VALUE_TRANSITION_DURATION,
        &Font3_5,
        VALUE_COLOR,
    );

    let status_widget = StatusWidget::new(status_modals);

    let widgets = [
        Widget::Stateful(&mut lines_animation_widget),
        Widget::Stateless(&bg_widget),
        Widget::Stateful(&mut level_value_widget),
        Widget::Stateless(&hold_block_widget),
        Widget::Stateless(&board_widget),
        Widget::Stateless(&ghost_widget),
        Widget::Stateless(&block_widget),
        Widget::Stateless(&block_queue_widget),
        Widget::Stateful(&mut score_value_widget),
        Widget::Stateless(&status_widget),
    ];

    let mut display =
        TerminalMatrixDisplayImpl::new(Size::new(DISPLAY_X, DISPLAY_Y));

    let mut ui = MatrixUiImpl::new(widgets, &mut display);

    let app = App::new(&mut time, &mut emitter, &mut game, &mut ui);

    let _ = app.run();
}
