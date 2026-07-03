use tetris_backend::core::glyph;
use tetris_backend::core::math::{Point, Size};
use tetris_backend::core::ui::bitmap::{
    Alignment,
    Bitmap,
    Border,
    FillType,
    Glyph,
    Location,
};
use tetris_backend::core::ui::block_bitmaps::{
    CenteredBlockBitmaps,
    FilledBlockBitmaps,
};
use tetris_backend::core::ui::font::{Font3_5, Font5_7};
use tetris_backend::core::ui::{BlockColors, Rgba};
use tetris_backend::game::GameStatus;

use crate::config::backend::{BLOCK_C, BLOCK_CUBE_C, BLOCK_POINTS};

pub const DISPLAY_X: usize = 64;
pub const DISPLAY_Y: usize = 64;

pub const BOARD_POS: Point = Point::new(17, 0);
pub const HOLD_BLOCK_POS: Point = Point::new(1, 1);
pub const BLOCK_QUEUE_POS: Point = Point::new(48, 1);

pub const CUBE_S: usize = 3;
pub const BLOCK_BMP_S: usize = BLOCK_CUBE_C * CUBE_S;
pub const BG_COLOR: Rgba = Rgba::BLACK;

const HOLD_BLOCK_BMP_X: usize = 15;
const HOLD_BLOCK_BMP_Y: usize = 10;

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
    FilledBlockBitmaps::new(&BLOCK_POINTS, &BLOCK_COLORS, &CUBE_GLYPH);

pub static CENTERED_BLOCK_BITMAPS: CenteredBlockBitmaps<
    HOLD_BLOCK_BMP_X,
    HOLD_BLOCK_BMP_Y,
    BLOCK_C,
> = CenteredBlockBitmaps::new(&FILLED_BLOCK_BITMAPS);

pub static BORDER_BITMAP: Bitmap<DISPLAY_X, DISPLAY_Y> =
    Bitmap::filled(Rgba::BLACK)
        .draw_rect(
            Location::At(Point::new(0, 0)),
            Size::new(1, 64),
            Rgba::WHITE,
        )
        .draw_rect(
            Location::At(Point::new(16, 0)),
            Size::new(1, 64),
            Rgba::WHITE,
        )
        .draw_rect(
            Location::At(Point::new(47, 0)),
            Size::new(1, 64),
            Rgba::WHITE,
        )
        .draw_rect(
            Location::At(Point::new(63, 0)),
            Size::new(1, 64),
            Rgba::WHITE,
        )
        .draw_rect(
            Location::At(Point::new(0, 63)),
            Size::new(64, 1),
            Rgba::WHITE,
        )
        .draw_rect(
            Location::At(Point::new(1, 0)),
            Size::new(15, 1),
            Rgba::WHITE,
        )
        .draw_rect(
            Location::At(Point::new(1, 11)),
            Size::new(15, 1),
            Rgba::WHITE,
        )
        .draw_rect(
            Location::At(Point::new(1, 21)),
            Size::new(15, 1),
            Rgba::WHITE,
        )
        .draw_rect(
            Location::At(Point::new(1, 31)),
            Size::new(15, 1),
            Rgba::WHITE,
        )
        .draw_rect(
            Location::At(Point::new(48, 0)),
            Size::new(15, 1),
            Rgba::WHITE,
        )
        .draw_rect(
            Location::At(Point::new(48, 31)),
            Size::new(15, 1),
            Rgba::WHITE,
        )
        .draw_rect(
            Location::At(Point::new(48, 41)),
            Size::new(15, 1),
            Rgba::WHITE,
        )
        .draw_text(
            Location::At(Point::new(50, 34)),
            ['S', 'C', 'O'],
            &Font3_5,
            Rgba::RED,
        )
        .draw_text(
            Location::At(Point::new(3, 14)),
            ['L', 'V', 'L'],
            &Font3_5,
            Rgba::RED,
        )
        .to_owned();

const INITIALIZED_MODAL: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .draw_text(
        Location::Align(Alignment::Center),
        ['T', 'E', 'T', 'R', 'I', 'S', ' ', 'V', '3'],
        &Font5_7,
        Rgba::RED,
    )
    .fill(FillType::Background, Rgba::BLACK)
    .draw_border(Border::All(2), Rgba::BLACK)
    .draw_border(Border::All(1), Rgba::WHITE)
    .to_owned();

const PAUSED_MODAL: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .draw_text(
        Location::Align(Alignment::Center),
        ['P', 'A', 'U', 'S', 'E', 'D'],
        &Font5_7,
        Rgba::RED,
    )
    .fill(FillType::Background, Rgba::BLACK)
    .draw_border(Border::All(2), Rgba::BLACK)
    .draw_border(Border::All(1), Rgba::WHITE)
    .to_owned();

const ENDED_MODAL: Bitmap<DISPLAY_X, DISPLAY_Y> = Bitmap::new()
    .draw_text(
        Location::Align(Alignment::Center),
        ['G', 'A', 'M', 'E', ' ', 'O', 'V', 'E', 'R'],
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
