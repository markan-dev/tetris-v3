use tetris_backend::core::math::{Size, Point};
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
use tetris_backend::core::ui::font::{Font3_5, Font5_7};
use tetris_backend::crossterm::style::Color;
use tetris_backend::game::GameStatus;

use crate::config::backend::{BLOCK_C, BLOCK_CUBE_C, BLOCK_POINTS};
use crate::matrix_display::Colors;

pub const DISPLAY_X: usize = 64;
pub const DISPLAY_Y: usize = 64;
pub const COLOR_C: usize = 9;

pub const BOARD_POS: Point = Point::new(17, 0);
pub const HOLD_BLOCK_POS: Point = Point::new(1, 1);
pub const BLOCK_QUEUE_POS: Point = Point::new(48, 1);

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

pub static CUBE_BMP: Bitmap<CUBE_S> = Bitmap::new();

pub static FILLED_BLOCK_BITMAPS: FilledBlockBitmaps<BLOCK_BMP_S, BLOCK_C> =
    FilledBlockBitmaps::new(&BLOCK_POINTS, &BLOCK_COLORS, &CUBE_BMP);

pub static CENTERED_BLOCK_BITMAPS: CenteredBlockBitmaps<
    HOLD_BLOCK_BMP_X,
    HOLD_BLOCK_BMP_Y,
    BLOCK_C,
> = CenteredBlockBitmaps::new(&FILLED_BLOCK_BITMAPS);

pub static BORDER_BITMAP: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .filled(FillType::Cover(ColorId(0)))
    .with_rect(Location::At(Point::new(0, 0)), Size::new(1, 64), ColorId(8))
    .with_rect(Location::At(Point::new(16, 0)), Size::new(1, 64), ColorId(8))
    .with_rect(Location::At(Point::new(47, 0)), Size::new(1, 64), ColorId(8))
    .with_rect(Location::At(Point::new(63, 0)), Size::new(1, 64), ColorId(8))
    .with_rect(Location::At(Point::new(0, 63)), Size::new(64, 1), ColorId(8))
    .with_rect(Location::At(Point::new(1, 0)), Size::new(15, 1), ColorId(8))
    .with_rect(Location::At(Point::new(1, 11)), Size::new(15, 1), ColorId(8))
    .with_rect(Location::At(Point::new(1, 21)), Size::new(15, 1), ColorId(8))
    .with_rect(Location::At(Point::new(1, 31)), Size::new(15, 1), ColorId(8))
    .with_rect(Location::At(Point::new(48, 0)), Size::new(15, 1), ColorId(8))
    .with_rect(
        Location::At(Point::new(48, 31)),
        Size::new(15, 1),
        ColorId(8),
    )
    .with_rect(
        Location::At(Point::new(48, 41)),
        Size::new(15, 1),
        ColorId(8),
    )
    .with_text(
        Location::At(Point::new(50, 34)),
        ['S', 'C', 'O'],
        &Font3_5,
        ColorId(3),
    )
    .with_text(
        Location::At(Point::new(3, 14)),
        ['L', 'V', 'L'],
        &Font3_5,
        ColorId(3),
    );

const INITIALIZED_MODAL: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .with_rect(
        Location::Align(Alignment::Center),
        Size::new(55, 11),
        ColorId::BLACK,
    )
    .with_text(
        Location::Align(Alignment::Center),
        ['T', 'E', 'T', 'R', 'I', 'S', ' ', 'V', '3'],
        &Font5_7,
        ColorId(3),
    )
    .with_border(BorderWidth::All(1), ColorId(8));

const PAUSED_MODAL: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .with_rect(
        Location::Align(Alignment::Center),
        Size::new(41, 11),
        ColorId::BLACK,
    )
    .with_text(
        Location::Align(Alignment::Center),
        ['P', 'A', 'U', 'S', 'E', 'D'],
        &Font5_7,
        ColorId(3),
    )
    .with_border(BorderWidth::All(1), ColorId(8));

const ENDED_MODAL: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .with_rect(
        Location::Align(Alignment::Center),
        Size::new(57, 11),
        ColorId::BLACK,
    )
    .with_text(
        Location::Align(Alignment::Center),
        ['G', 'A', 'M', 'E', ' ', 'O', 'V', 'E', 'R'],
        &Font5_7,
        ColorId(3),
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
