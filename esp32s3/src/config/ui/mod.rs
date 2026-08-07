use core::time::Duration;

use esp_hub75::framebuffer::bitplane::plain::DmaFrameBuffer;
use esp_hub75::framebuffer::compute_rows;
use esp_hub75::static_cell::StaticCell;
use tetris_v3::backend::game::GameStatus;
use tetris_v3::glyph;
use tetris_v3::math::{Point, Rect, Size};
use tetris_v3::matrix_ui::widgets::stateful::{
    ComboCounterConfig,
    LinesAnimationConfig,
    PointsModalConfig,
    ProgressBarConfig,
    StatusModalConfig,
    ValueConfig,
};
use tetris_v3::matrix_ui::widgets::stateless::BoardConfig;
use tetris_v3::ui::bitmap::layout::{AlignmentAxis, Layout};
use tetris_v3::ui::bitmap::{Bitmap, Border, FillType, Glyph};
use tetris_v3::ui::block_bitmaps::{BlockOutlineBitmaps, FilledBlockBitmaps};
use tetris_v3::ui::font::{Font3_5, Font5_7};
use tetris_v3::ui::{BlockColors, Color, ColorPalette};

use crate::config::backend::{BLOCK_C, BLOCK_CUBE_C, GAME_CONFIG};

pub const ROWS: usize = 64;
pub const COLS: usize = 64;
pub const NROWS: usize = compute_rows(ROWS);
pub const PLANES: usize = 7;

pub type FBType = DmaFrameBuffer<NROWS, COLS, PLANES>;
pub static BUF1: StaticCell<FBType> = StaticCell::new();
pub static BUF2: StaticCell<FBType> = StaticCell::new();

static PALETTE: ColorPalette = ColorPalette {
    blue: Color::from_str("#42b0ff"),
    cyan: Color::from_str("#00d9e9"),
    gray: Color::from_str("#282c34"),
    green: Color::from_str("#8fd747"),
    magenta: Color::from_str("#ff22ff"),
    orange: Color::from_str("#ff9933"),
    red: Color::from_str("#ff2222"),
    white: Color::from_str("#eeeeee"),
    yellow: Color::from_str("#ffdb47"),
};

pub const DISPLAY_X: usize = 64;
pub const DISPLAY_Y: usize = 64;
pub const CUBE_S: usize = 3;
pub const BLOCK_BMP_S: usize = BLOCK_CUBE_C * CUBE_S;
pub const BG_COLOR: Color = Color::BLACK;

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
    color: PALETTE.red,
};

pub static LEVEL_VALUE_CONFIG: ValueConfig<Font3_5, 3, 5, 3, 3> = ValueConfig {
    position: Point::new(3, 24),
    duration: Duration::from_millis(50),
    font: &Font3_5,
    color: PALETTE.red,
};

pub static B2B_COMBO_COUNTER_CONFIG: ComboCounterConfig = ComboCounterConfig {
    position: Point::new(2, 62),
    duration: Duration::from_millis(50),
    segment_count: 10,
    segment_size: Size::new(3, 3),
    color: PALETTE.magenta,
};

pub static LINES_COMBO_COUNTER_CONFIG: ComboCounterConfig =
    ComboCounterConfig {
        position: Point::new(7, 62),
        duration: Duration::from_millis(50),
        segment_count: 10,
        segment_size: Size::new(3, 3),
        color: PALETTE.yellow,
    };

pub static LINES_PROGRESS_BAR_CONFIG: ProgressBarConfig = ProgressBarConfig {
    position: Point::new(12, 62),
    duration: Duration::from_millis(50),
    segment_count: 10,
    segment_size: Size::new(3, 3),
    color: PALETTE.green,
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
    PALETTE.cyan,
    PALETTE.yellow,
    PALETTE.red,
    PALETTE.green,
    PALETTE.magenta,
    PALETTE.blue,
    PALETTE.orange,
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
        PALETTE.white,
    )
    .draw_rect(
        Layout::fixed(Point::new(16, 0)),
        Size::new(1, 64),
        PALETTE.white,
    )
    .draw_rect(
        Layout::fixed(Point::new(47, 0)),
        Size::new(1, 64),
        PALETTE.white,
    )
    .draw_rect(
        Layout::fixed(Point::new(63, 0)),
        Size::new(1, 64),
        PALETTE.white,
    )
    .draw_rect(
        Layout::fixed(Point::new(0, 63)),
        Size::new(64, 1),
        PALETTE.white,
    )
    .draw_rect(
        Layout::fixed(Point::new(1, 0)),
        Size::new(15, 1),
        PALETTE.white,
    )
    .draw_rect(
        Layout::fixed(Point::new(1, 11)),
        Size::new(15, 1),
        PALETTE.white,
    )
    .draw_rect(
        Layout::fixed(Point::new(1, 21)),
        Size::new(15, 1),
        PALETTE.white,
    )
    .draw_rect(
        Layout::fixed(Point::new(1, 31)),
        Size::new(15, 1),
        PALETTE.white,
    )
    .draw_rect(
        Layout::fixed(Point::new(48, 0)),
        Size::new(15, 1),
        PALETTE.white,
    )
    .draw_rect(
        Layout::fixed(Point::new(48, 31)),
        Size::new(15, 1),
        PALETTE.white,
    )
    .draw_rect(
        Layout::fixed(Point::new(48, 41)),
        Size::new(15, 1),
        PALETTE.white,
    )
    .draw_text(
        Layout::fixed(Point::new(50, 34)),
        "SCO",
        &Font3_5,
        PALETTE.red,
    )
    .draw_text(
        Layout::fixed(Point::new(3, 14)),
        "LVL",
        &Font3_5,
        PALETTE.red,
    )
    .to_owned();

pub const fn create_points_modal(label: &str) -> Bitmap<DISPLAY_X, DISPLAY_Y> {
    Bitmap::<64, 64>::new()
        .draw_text(
            Layout::align(AlignmentAxis::Center),
            label,
            &Font5_7,
            PALETTE.green,
        )
        .fill(FillType::Background, BG_COLOR)
        .draw_border(Border::All(2), BG_COLOR)
        .draw_border(Border::All(1), PALETTE.white)
        .to_owned()
}

static INITIALIZED_MODAL: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .draw_text(
        Layout::align(AlignmentAxis::Center),
        "TETRIS V3",
        &Font5_7,
        PALETTE.red,
    )
    .fill(FillType::Background, BG_COLOR)
    .draw_border(Border::All(2), BG_COLOR)
    .draw_border(Border::All(1), PALETTE.white)
    .to_owned();

static PAUSED_MODAL: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .draw_text(
        Layout::align(AlignmentAxis::Center),
        "PAUSED",
        &Font5_7,
        PALETTE.red,
    )
    .fill(FillType::Background, BG_COLOR)
    .draw_border(Border::All(2), BG_COLOR)
    .draw_border(Border::All(1), PALETTE.white)
    .to_owned();

static ENDED_MODAL: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .draw_text(
        Layout::align(AlignmentAxis::Center),
        "GAME OVER",
        &Font5_7,
        PALETTE.red,
    )
    .fill(FillType::Background, BG_COLOR)
    .draw_border(Border::All(2), BG_COLOR)
    .draw_border(Border::All(1), PALETTE.white)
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
