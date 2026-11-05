use rand_core::Rng;
use tetris_v3::avec;
use tetris_v3::backend::game::{GameComponents, GameImpl, GameState};
use tetris_v3::backend::score_computer::ScoreComputerImpl;
use tetris_v3::backend::{
    App,
    BlockBagImpl,
    BlockQueueImpl,
    BoardImpl,
    LevelComputerImpl,
    TickDurationComputerImpl,
};
use tetris_v3::computer::TickDurationComputer;
use tetris_v3::input_source::InputSource;
use tetris_v3::matrix_ui::widget::Widget;
use tetris_v3::matrix_ui::widget::stateful::{
    ComboCounterWidget,
    LinesAnimationWidget,
    PointsModalWidget,
    ProgressBarWidget,
    StatusModalWidget,
    ValueWidget,
};
use tetris_v3::matrix_ui::widget::stateless::{
    BackgroundWidget,
    BlockWidget,
    BoardWidget,
    CenteredBlocksWidget,
};
use tetris_v3::matrix_ui::{MatrixDisplay, MatrixUiImpl};
use tetris_v3::time::{Time, Timer};

use crate::backend::{
    BLOCK_C,
    BLOCK_CUBE_C,
    BLOCK_QUEUE_L,
    BOARD_X,
    BOARD_Y,
    GAME_CONFIG,
    LINES_PER_LEVEL,
    MAX_POINTS_C,
    MAX_SCORED_ACTION_C,
    SCORE_COMPUTER_CONFIG,
};
use crate::frontend::{
    B2B_COMBO_COUNTER_CONFIG,
    BG_BITMAP,
    BLOCK_COLORS,
    BLOCK_OUTLINE_BITMAPS,
    BLOCK_QUEUE_FRAME,
    BOARD_CONFIG,
    CUBE_GLYPH,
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

type GS =
    GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>;

pub fn run_tetris(
    mut rng: impl Rng,
    mut time: impl Time,
    mut input: impl InputSource,
    mut display: impl MatrixDisplay,
) {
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

    let state = GameState::new(&mut components, &GAME_CONFIG);

    let mut game = GameImpl::new(&GAME_CONFIG, state, components);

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

    let mut ui = MatrixUiImpl::new(widgets, &mut display);

    let app = App::new(GS::status, &mut time, &mut input, &mut game, &mut ui);

    app.run();
}
