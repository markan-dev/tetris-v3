#![no_std]
#![no_main]

mod config;
mod event_emitter;
mod matrix_display;
mod time;

use core::panic::PanicInfo;

use esp_hal::clock::CpuClock;
use esp_hal::gpio::Pin;
use esp_hal::main;
use esp_hal::rng::Rng;
use esp_hal::time::Rate;
use esp_hub75::{Hub75, Hub75Pins16};
use tetris_v3::arrayvec::ArrayVec;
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
use tetris_v3::computers::TickDurationComputer;
use tetris_v3::math::Point;
use tetris_v3::matrix_ui::MatrixUiImpl;
use tetris_v3::matrix_ui::widgets::Widget;
use tetris_v3::matrix_ui::widgets::stateful::{
    ComboCounterWidget,
    LinesAnimationWidget,
    PointsModalWidget,
    ProgressBarWidget,
    StatusModalWidget,
    ValueWidget,
};
use tetris_v3::matrix_ui::widgets::stateless::{
    BackgroundWidget,
    BlockWidget,
    BoardWidget,
    CenteredBlocksWidget,
};
use tetris_v3::time::Timer;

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
};
use crate::config::ui::{
    B2B_COMBO_COUNTER_CONFIG,
    BG_BITMAP,
    BLOCK_COLORS,
    BLOCK_OUTLINE_BITMAPS,
    BLOCK_QUEUE_FRAME,
    BOARD_CONFIG,
    BUF1,
    BUF2,
    CUBE_GLYPH,
    FBType,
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
use crate::event_emitter::Esp32EventEmitterImpl;
use crate::matrix_display::Esp32MatrixDisplayImpl;
use crate::time::Esp32TimeImpl;

esp_bootloader_esp_idf::esp_app_desc!();

#[panic_handler]
const fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[main]
#[allow(clippy::too_many_lines)]
fn main() -> ! {
    let peripherals = esp_hal::init(
        esp_hal::Config::default().with_cpu_clock(CpuClock::max()),
    );

    let tx_descriptors = esp_hub75::hub75_dma_descriptors!(FBType);

    let pins = Hub75Pins16 {
        red1: peripherals.GPIO38.degrade(),
        grn1: peripherals.GPIO42.degrade(),
        blu1: peripherals.GPIO48.degrade(),
        red2: peripherals.GPIO47.degrade(),
        grn2: peripherals.GPIO2.degrade(),
        blu2: peripherals.GPIO21.degrade(),
        addr0: peripherals.GPIO14.degrade(),
        addr1: peripherals.GPIO46.degrade(),
        addr2: peripherals.GPIO13.degrade(),
        addr3: peripherals.GPIO9.degrade(),
        addr4: peripherals.GPIO3.degrade(),
        blank: peripherals.GPIO11.degrade(),
        clock: peripherals.GPIO12.degrade(),
        latch: peripherals.GPIO10.degrade(),
    };

    let buf1 = BUF1.init(FBType::new());
    let buf2 = BUF2.init(FBType::new());

    let hub75 = Hub75::new(
        peripherals.LCD_CAM,
        pins,
        peripherals.DMA_CH0,
        tx_descriptors,
        Rate::from_mhz(20),
        buf1,
    )
    .unwrap();

    let mut time = Esp32TimeImpl::new();

    let mut emitter = Esp32EventEmitterImpl::new(POOL_DURATION);

    let mut rng = Rng::new();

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

    let mut display = Esp32MatrixDisplayImpl::new(buf2, hub75);

    let mut ui = MatrixUiImpl::new(widgets, &mut display);

    let app = App::new(&mut time, &mut emitter, &mut game, &mut ui);

    let _ = app.run();

    panic!();
}
