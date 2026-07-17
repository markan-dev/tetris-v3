use core::time::Duration;

use tetris_backend::core::glyph;
use tetris_backend::core::math::{Point, Rect, Size};
use tetris_backend::core::ui::bitmap::layout::{AlignmentAxis, Layout};
use tetris_backend::core::ui::bitmap::{Bitmap, Border, FillType, Glyph};
use tetris_backend::core::ui::block_bitmaps::{
    BlockOutlineBitmaps,
    FilledBlockBitmaps,
};
use tetris_backend::core::ui::font::{Font3_5, Font5_7};
use tetris_backend::core::ui::{BlockColors, Rgba};
use tetris_backend::game::GameStatus;
use tetris_backend::matrix_ui::widgets::stateful::{
    ComboCounterConfig,
    LinesAnimationConfig,
    PointsModalConfig,
    ProgressBarConfig,
    StatusModalConfig,
    ValueConfig,
};
use tetris_backend::matrix_ui::widgets::stateless::BoardConfig;

use crate::config::backend::{BLOCK_C, BLOCK_CUBE_C, GAME_CONFIG};

pub const DISPLAY_X: usize = 64;
pub const DISPLAY_Y: usize = 64;
pub const CUBE_S: usize = 3;
pub const BLOCK_BMP_S: usize = BLOCK_CUBE_C * CUBE_S;
pub const BG_COLOR: Rgba = Rgba::BLACK;

pub const HOLD_BLOCK_FRAME: Rect =
    Rect::new(Point::new(1, 1), Size::new(15, 10));

pub const BLOCK_QUEUE_FRAME: Rect =
    Rect::new(Point::new(48, 1), Size::new(15, 10));

pub static BOARD_CONFIG: BoardConfig = BoardConfig {
    position: Point::new(17, 0),
    cube_size: CUBE_S,
};

pub static LINES_ANIMATION_CONFIG: LinesAnimationConfig =
    LinesAnimationConfig {
        duration: Duration::from_millis(300),
        bg_color: BG_COLOR,
    };

pub static SCORE_VALUE_CONFIG: ValueConfig<Font3_5, 3, 5, 9, 3> = ValueConfig {
    position: Point::new(50, 44),
    duration: Duration::from_millis(50),
    font: &Font3_5,
    color: Rgba::RED,
};

pub static LEVEL_VALUE_CONFIG: ValueConfig<Font3_5, 3, 5, 3, 3> = ValueConfig {
    position: Point::new(3, 24),
    duration: Duration::from_millis(50),
    font: &Font3_5,
    color: Rgba::RED,
};

pub static B2B_COMBO_COUNTER_CONFIG: ComboCounterConfig = ComboCounterConfig {
    position: Point::new(2, 62),
    duration: Duration::from_millis(50),
    segment_count: 10,
    segment_size: Size::new(3, 3),
    color: Rgba::MAGENTA,
};

pub static LINES_COMBO_COUNTER_CONFIG: ComboCounterConfig =
    ComboCounterConfig {
        position: Point::new(7, 62),
        duration: Duration::from_millis(50),
        segment_count: 10,
        segment_size: Size::new(3, 3),
        color: Rgba::YELLOW,
    };

pub static LINES_PROGRESS_BAR_CONFIG: ProgressBarConfig = ProgressBarConfig {
    position: Point::new(12, 62),
    duration: Duration::from_millis(50),
    segment_count: 10,
    segment_size: Size::new(3, 3),
    color: Rgba::GREEN,
};

pub static POINTS_MODAL_CONFIG: PointsModalConfig<2> = PointsModalConfig {
    duration: Duration::from_millis(300),
    ignored_labels: ["C-COMBO", "C-B2B"],
};

pub static STATUS_MODAL_CONFIG: StatusModalConfig = StatusModalConfig {
    duration: Duration::from_millis(200),
    max_offset: 38,
};

pub static BLOCK_COLORS: BlockColors<BLOCK_C> = BlockColors::new([
    Rgba::CYAN,
    Rgba::YELLOW,
    Rgba::RED,
    Rgba::GREEN,
    Rgba::MAGENTA,
    Rgba::BLUE,
    Rgba::ORANGE,
]);

pub static CUBE_GLYPH: Glyph<CUBE_S> = glyph!(
    [0 0 0]
    [0 0 0]
    [0 0 0]
);

pub static FILLED_BLOCK_BITMAPS: FilledBlockBitmaps<BLOCK_BMP_S, BLOCK_C> =
    FilledBlockBitmaps::new(
        &GAME_CONFIG.block_points,
        &BLOCK_COLORS,
        &CUBE_GLYPH,
    );

pub static BLOCK_OUTLINE_BITMAPS: BlockOutlineBitmaps<BLOCK_BMP_S, BLOCK_C> =
    BlockOutlineBitmaps::new(&FILLED_BLOCK_BITMAPS);

pub static BG_BITMAP: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .fill(FillType::Cover, BG_COLOR)
    .draw_rect(
        Layout::fixed(Point::new(0, 0)),
        Size::new(1, 64),
        Rgba::WHITE,
    )
    .draw_rect(
        Layout::fixed(Point::new(16, 0)),
        Size::new(1, 64),
        Rgba::WHITE,
    )
    .draw_rect(
        Layout::fixed(Point::new(47, 0)),
        Size::new(1, 64),
        Rgba::WHITE,
    )
    .draw_rect(
        Layout::fixed(Point::new(63, 0)),
        Size::new(1, 64),
        Rgba::WHITE,
    )
    .draw_rect(
        Layout::fixed(Point::new(0, 63)),
        Size::new(64, 1),
        Rgba::WHITE,
    )
    .draw_rect(
        Layout::fixed(Point::new(1, 0)),
        Size::new(15, 1),
        Rgba::WHITE,
    )
    .draw_rect(
        Layout::fixed(Point::new(1, 11)),
        Size::new(15, 1),
        Rgba::WHITE,
    )
    .draw_rect(
        Layout::fixed(Point::new(1, 21)),
        Size::new(15, 1),
        Rgba::WHITE,
    )
    .draw_rect(
        Layout::fixed(Point::new(1, 31)),
        Size::new(15, 1),
        Rgba::WHITE,
    )
    .draw_rect(
        Layout::fixed(Point::new(48, 0)),
        Size::new(15, 1),
        Rgba::WHITE,
    )
    .draw_rect(
        Layout::fixed(Point::new(48, 31)),
        Size::new(15, 1),
        Rgba::WHITE,
    )
    .draw_rect(
        Layout::fixed(Point::new(48, 41)),
        Size::new(15, 1),
        Rgba::WHITE,
    )
    .draw_text(
        Layout::fixed(Point::new(50, 34)),
        "SCO",
        &Font3_5,
        Rgba::RED,
    )
    .draw_text(Layout::fixed(Point::new(3, 14)), "LVL", &Font3_5, Rgba::RED)
    .to_owned();

pub const fn create_points_modal(label: &str) -> Bitmap<DISPLAY_X, DISPLAY_Y> {
    Bitmap::<64, 64>::new()
        .draw_text(
            Layout::align(AlignmentAxis::Center),
            label,
            &Font5_7,
            Rgba::GREEN,
        )
        .fill(FillType::Background, BG_COLOR)
        .draw_border(Border::All(2), BG_COLOR)
        .draw_border(Border::All(1), Rgba::WHITE)
        .to_owned()
}

static INITIALIZED_MODAL: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .draw_text(
        Layout::align(AlignmentAxis::Center),
        "TETRIS V3",
        &Font5_7,
        Rgba::RED,
    )
    .fill(FillType::Background, Rgba::BLACK)
    .draw_border(Border::All(2), Rgba::BLACK)
    .draw_border(Border::All(1), Rgba::WHITE)
    .to_owned();

static PAUSED_MODAL: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .draw_text(
        Layout::align(AlignmentAxis::Center),
        "PAUSED",
        &Font5_7,
        Rgba::RED,
    )
    .fill(FillType::Background, Rgba::BLACK)
    .draw_border(Border::All(2), Rgba::BLACK)
    .draw_border(Border::All(1), Rgba::WHITE)
    .to_owned();

static ENDED_MODAL: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .draw_text(
        Layout::align(AlignmentAxis::Center),
        "GAME OVER",
        &Font5_7,
        Rgba::RED,
    )
    .fill(FillType::Background, Rgba::BLACK)
    .draw_border(Border::All(2), Rgba::BLACK)
    .draw_border(Border::All(1), Rgba::WHITE)
    .to_owned();

pub const fn status_modals(
    status: GameStatus,
) -> &'static Bitmap<DISPLAY_X, DISPLAY_Y> {
    match status {
        GameStatus::Initialized => &INITIALIZED_MODAL,
        GameStatus::Active => &Bitmap::EMPTY,
        GameStatus::Paused => &PAUSED_MODAL,
        GameStatus::Ended => &ENDED_MODAL,
    }
}
