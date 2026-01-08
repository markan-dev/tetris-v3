use tetris_backend::core::game::state::GameStatus;
use tetris_backend::core::math::{Vec2I, Vec2U};
use tetris_backend::core::ui::ColorId;
use tetris_backend::core::ui::bitmap::Bitmap;
use tetris_backend::core::ui::bitmap::options::{
    Alignment,
    BorderWidth,
    FillType,
    Location,
};
use tetris_backend::core::ui::block_bitmaps::{
    BlockColors,
    CenteredBlockBitmaps,
    FilledBlockBitmaps,
};
use tetris_backend::core::ui::font::FontStyle;
use tetris_backend::core::ui::font::chars::{CHARS_3_5, CHARS_5_7};
use tetris_matrix_ui::crossterm::style::Color;

use crate::Colors;
use crate::config::backend::{BLOCK_C, BLOCK_CUBE_C, BLOCK_POINTS};

pub const DISPLAY_X: usize = 64;
pub const DISPLAY_Y: usize = 64;
pub const COLOR_C: usize = 9;

pub const BOARD_POS: Vec2I = Vec2I::new(17, 0);
pub const HOLD_BLOCK_POS: Vec2I = Vec2I::new(1, 1);
pub const BLOCK_QUEUE_POS: Vec2I = Vec2I::new(48, 1);

pub const CUBE_S: usize = 3;
pub const BLOCK_BMP_S: usize = BLOCK_CUBE_C * CUBE_S;
pub const BG_COLOR: ColorId = ColorId::BLACK;

const HOLD_BLOCK_BMP_X: usize = 15;
const HOLD_BLOCK_BMP_Y: usize = 10;

pub static COLORS: Colors<COLOR_C> = Colors::new([
    Color::Black,
    Color::Cyan,
    Color::Yellow,
    Color::Red,
    Color::Green,
    Color::Magenta,
    Color::DarkBlue,
    Color::DarkYellow,
    Color::White,
]);

pub static BLOCK_COLORS: BlockColors<BLOCK_C> = BlockColors::new([
    ColorId(1),
    ColorId(2),
    ColorId(3),
    ColorId(4),
    ColorId(5),
    ColorId(6),
    ColorId(7),
]);

pub static CUBE_BMP: Bitmap<CUBE_S> =
    Bitmap::new().filled(FillType::Cover(ColorId::BLACK));

pub static FILLED_BLOCK_BITMAPS: FilledBlockBitmaps<BLOCK_BMP_S, BLOCK_C> =
    FilledBlockBitmaps::new(&BLOCK_POINTS, &BLOCK_COLORS, &CUBE_BMP);

pub static CENTERED_BLOCK_BITMAPS: CenteredBlockBitmaps<
    HOLD_BLOCK_BMP_X,
    HOLD_BLOCK_BMP_Y,
    BLOCK_C,
> = CenteredBlockBitmaps::new(&FILLED_BLOCK_BITMAPS);

static BG_FONT_STYLE: FontStyle<3, 5, 5> = FontStyle {
    chars: &CHARS_3_5,
    letter_spacing: 1,
    color: ColorId(3),
};

pub static BORDER_BITMAP: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .filled(FillType::Cover(ColorId(0)))
    .with_rect(
        Location::At(Vec2I::new(0, 0)),
        Vec2U::new(1, 64),
        ColorId(8),
    )
    .with_rect(
        Location::At(Vec2I::new(16, 0)),
        Vec2U::new(1, 64),
        ColorId(8),
    )
    .with_rect(
        Location::At(Vec2I::new(47, 0)),
        Vec2U::new(1, 64),
        ColorId(8),
    )
    .with_rect(
        Location::At(Vec2I::new(63, 0)),
        Vec2U::new(1, 64),
        ColorId(8),
    )
    .with_rect(
        Location::At(Vec2I::new(0, 63)),
        Vec2U::new(64, 1),
        ColorId(8),
    )
    .with_rect(
        Location::At(Vec2I::new(1, 0)),
        Vec2U::new(15, 1),
        ColorId(8),
    )
    .with_rect(
        Location::At(Vec2I::new(1, 11)),
        Vec2U::new(15, 1),
        ColorId(8),
    )
    .with_rect(
        Location::At(Vec2I::new(1, 21)),
        Vec2U::new(15, 1),
        ColorId(8),
    )
    .with_rect(
        Location::At(Vec2I::new(1, 31)),
        Vec2U::new(15, 1),
        ColorId(8),
    )
    .with_rect(
        Location::At(Vec2I::new(48, 0)),
        Vec2U::new(15, 1),
        ColorId(8),
    )
    .with_rect(
        Location::At(Vec2I::new(48, 31)),
        Vec2U::new(15, 1),
        ColorId(8),
    )
    .with_rect(
        Location::At(Vec2I::new(48, 41)),
        Vec2U::new(15, 1),
        ColorId(8),
    )
    .with_text(Location::At(Vec2I::new(50, 34)), "SCO", &BG_FONT_STYLE)
    .with_text(Location::At(Vec2I::new(3, 14)), "LVL", &BG_FONT_STYLE);

static MODAL_FONT_STYLE: FontStyle<5, 7, 38> = FontStyle {
    chars: &CHARS_5_7,
    letter_spacing: 1,
    color: ColorId(3),
};

const INITIALIZED_MODAL: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .with_rect(
        Location::Align(Alignment::Center),
        Vec2U::new(55, 11),
        ColorId::BLACK,
    )
    .with_text(
        Location::Align(Alignment::Center),
        "TETRIS V3",
        &MODAL_FONT_STYLE,
    )
    .with_border(BorderWidth::All(1), ColorId(8));

const PAUSED_MODAL: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .with_rect(
        Location::Align(Alignment::Center),
        Vec2U::new(41, 11),
        ColorId::BLACK,
    )
    .with_text(
        Location::Align(Alignment::Center),
        "PAUSED",
        &MODAL_FONT_STYLE,
    )
    .with_border(BorderWidth::All(1), ColorId(8));

const ENDED_MODAL: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .with_rect(
        Location::Align(Alignment::Center),
        Vec2U::new(57, 11),
        ColorId::BLACK,
    )
    .with_text(
        Location::Align(Alignment::Center),
        "GAME OVER",
        &MODAL_FONT_STYLE,
    )
    .with_border(BorderWidth::All(1), ColorId(8));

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
