use rand_core::Rng;
use tetris_core::{App, Keyboard, TickDurationComputer, Timer, avec};

use crate::config::{
    B2B_COMBO_COUNTER_CONFIG,
    BG_BITMAP,
    BLOCK_C,
    BLOCK_COLORS,
    BLOCK_CUBE_C,
    BLOCK_OUTLINE_BITMAPS,
    BLOCK_QUEUE_FRAME,
    BLOCK_QUEUE_L,
    BOARD_CONFIG,
    BOARD_X,
    BOARD_Y,
    CUBE_GLYPH,
    FILLED_BLOCK_BITMAPS,
    GAME_CONFIG,
    HOLD_BLOCK_FRAME,
    LEVEL_VALUE_CONFIG,
    LINES_ANIMATION_CONFIG,
    LINES_COMBO_COUNTER_CONFIG,
    LINES_PER_LEVEL,
    LINES_PROGRESS_BAR_CONFIG,
    MAX_POINTS_C,
    MAX_SCORED_ACTION_C,
    POINTS_MODAL_CONFIG,
    SCORE_COMPUTER_CONFIG,
    SCORE_VALUE_CONFIG,
    STATUS_MODAL_CONFIG,
    create_points_modal,
    status_modals,
};
use crate::game::{DefaultGame, GameComponents, GameState};
use crate::matrix_ui::{MatrixDisplay, MatrixUi};
use crate::score_computer::DefaultScoreComputer;
use crate::widget::Widget;
use crate::widget::stateful::{
    ComboCounterWidget,
    LinesAnimationWidget,
    PointsModalWidget,
    ProgressBarWidget,
    StatusModalWidget,
    ValueWidget,
};
use crate::widget::stateless::{
    BackgroundWidget,
    BlockWidget,
    BoardWidget,
    CenteredBlocksWidget,
};
use crate::{
    DefaultBlockBag,
    DefaultBlockQueue,
    DefaultBoard,
    DefaultLevelComputer,
    DefaultTickDurationComputer,
    TickTimer,
};

type GS =
    GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>;

pub fn run_tetris(
    mut rng: impl Rng,
    timer: impl Timer,
    keyboard: impl Keyboard,
    mut display: impl MatrixDisplay,
) {
    let mut block_bag: DefaultBlockBag<BLOCK_C> =
        DefaultBlockBag::new(&mut rng);

    let mut level_computer =
        DefaultLevelComputer::new(GAME_CONFIG.level, LINES_PER_LEVEL);

    let mut score_computer: DefaultScoreComputer<MAX_SCORED_ACTION_C, _> =
        DefaultScoreComputer::new(&SCORE_COMPUTER_CONFIG);

    let board = DefaultBoard;

    let tick_duration_computer = DefaultTickDurationComputer;

    let timer_duration = tick_duration_computer.compute(GAME_CONFIG.level);
    let mut components = GameComponents {
        timer: TickTimer::new(timer_duration),
        block_bag: &mut block_bag,
        block_queue: &DefaultBlockQueue,
        board: &board,
        level_computer: &mut level_computer,
        score_computer: &mut score_computer,
        tick_duration_computer: &tick_duration_computer,
    };

    let state = GameState::new(&mut components, &GAME_CONFIG);

    let game = DefaultGame::new(&GAME_CONFIG, state, components);

    let mut lines_animation_widget = LinesAnimationWidget::new(
        GS::line_indices,
        GS::board_buf,
        GS::block,
        GS::drop_distance,
        &LINES_ANIMATION_CONFIG,
        &BOARD_CONFIG,
        &BLOCK_COLORS,
        &CUBE_GLYPH,
        &FILLED_BLOCK_BITMAPS,
    );

    let bg_widget = BackgroundWidget::<GS, _, _>::new(&BG_BITMAP);

    let hold_block_widget =
        CenteredBlocksWidget::<GS, BLOCK_QUEUE_L, _, _>::new(
            |state: &GS| state.hold_block.map_or_else(|| avec![], |b| avec![b]),
            HOLD_BLOCK_FRAME,
            &FILLED_BLOCK_BITMAPS,
        );

    let board_widget = BoardWidget::new(
        GS::board_buf,
        BOARD_CONFIG.position,
        &BLOCK_COLORS,
        &CUBE_GLYPH,
    );

    let ghost_widget = BlockWidget::new(
        GS::ghost_block,
        &BOARD_CONFIG,
        &BLOCK_OUTLINE_BITMAPS,
    );

    let block_widget =
        BlockWidget::new(GS::block, &BOARD_CONFIG, &FILLED_BLOCK_BITMAPS);

    let block_queue_widget = CenteredBlocksWidget::new(
        |state: &GS| state.block_queue.into(),
        BLOCK_QUEUE_FRAME,
        &FILLED_BLOCK_BITMAPS,
    );

    let mut score_widget = ValueWidget::new(GS::score, &SCORE_VALUE_CONFIG);

    let mut level_widget = ValueWidget::new(GS::level, &LEVEL_VALUE_CONFIG);

    let mut b2b_widget = ComboCounterWidget::new(
        |state: &GS| state.points.iter().any(|points| points.label == b"B2B"),
        |state| state.points.iter().any(|points| points.label == b"C-B2B"),
        &B2B_COMBO_COUNTER_CONFIG,
    );

    let mut combo_widget = ComboCounterWidget::new(
        |state: &GS| state.points.iter().any(|points| points.label == b"COMBO"),
        |state| state.points.iter().any(|points| points.label == b"C-COMBO"),
        &LINES_COMBO_COUNTER_CONFIG,
    );

    let mut lines_widget =
        ProgressBarWidget::new(GS::lines, &LINES_PROGRESS_BAR_CONFIG);

    let mut points_widget = PointsModalWidget::new(
        GS::points,
        create_points_modal,
        &POINTS_MODAL_CONFIG,
    );

    let mut status_widget =
        StatusModalWidget::new(GS::status, status_modals, &STATUS_MODAL_CONFIG);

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

    let ui = MatrixUi::new(widgets, &mut display);

    let app = App::new(timer, keyboard, game, ui);

    app.run();
}
