use tetris_64x64_matrix_ui::config::{
    BitmapPositions,
    ModalBitmaps,
    UiBitmaps,
};
use tetris_64x64_matrix_ui::constants::{UI_BLOCK_CUBE_SIZE, UI_BLOCK_SIZE};
use tetris_backend::core::features::bitmap::Bitmap;
use tetris_backend::core::features::bitmap::block::{
    BlockOutlineBitmaps,
    CenteredBlockBitmaps,
    FilledBlockBitmaps,
};
use tetris_backend::core::features::bitmap::options::Alignment::Center;
use tetris_backend::core::features::bitmap::options::BorderWidth;
use tetris_backend::core::features::bitmap::options::Location::{Align, At};
use tetris_backend::core::ui::ColorId;
use tetris_backend::core::{Vec2I, Vec2U};

use crate::config::game::{BLOCK_COUNT, BLOCK_POINTS};
use crate::config::ui::font::{FONT_3_5, FONT_5_7};
use crate::config::ui::{BLOCK_COLORS, DIGITS_3_5};

const CUBE_BITMAP: Bitmap<UI_BLOCK_CUBE_SIZE> =
    Bitmap::filled_with(ColorId::BLACK);

const FILLED_BLOCK_BITMAPS: FilledBlockBitmaps<
    UI_BLOCK_SIZE,
    UI_BLOCK_SIZE,
    BLOCK_COUNT,
> = FilledBlockBitmaps::new(&BLOCK_POINTS, &BLOCK_COLORS, &CUBE_BITMAP);

pub const UI_BITMAPS: UiBitmaps<BLOCK_COUNT> = UiBitmaps {
    digits: DIGITS_3_5,
    blocks: FILLED_BLOCK_BITMAPS,
    block_outlines: BlockOutlineBitmaps::new(&FILLED_BLOCK_BITMAPS),
    centered_blocks: CenteredBlockBitmaps::new(&FILLED_BLOCK_BITMAPS),
    block_cube: CUBE_BITMAP,
    modals: ModalBitmaps {
        paused: Bitmap::new()
            .with_rect(Align(Center), Vec2U::new(41, 11), ColorId::BLACK)
            .with_text(Align(Center), "PAUSED", &FONT_5_7, ColorId(3))
            .with_border(BorderWidth::All(1), ColorId(8)),
        game_over: Bitmap::new()
            .with_rect(Align(Center), Vec2U::new(57, 11), ColorId::BLACK)
            .with_text(Align(Center), "GAME OVER", &FONT_5_7, ColorId(3))
            .with_border(BorderWidth::All(1), ColorId(8)),
        start: Bitmap::new()
            .with_rect(Align(Center), Vec2U::new(55, 11), ColorId::BLACK)
            .with_text(Align(Center), "TETRIS V3", &FONT_5_7, ColorId(3))
            .with_border(BorderWidth::All(1), ColorId(8)),
    },
    bg: Bitmap::new()
        .with_rect(At(Vec2I::new(0, 0)), Vec2U::new(1, 64), ColorId(8))
        .with_rect(At(Vec2I::new(16, 0)), Vec2U::new(1, 64), ColorId(8))
        .with_rect(At(Vec2I::new(47, 0)), Vec2U::new(1, 64), ColorId(8))
        .with_rect(At(Vec2I::new(63, 0)), Vec2U::new(1, 64), ColorId(8))
        .with_rect(At(Vec2I::new(0, 63)), Vec2U::new(64, 1), ColorId(8))
        .with_rect(At(Vec2I::new(1, 0)), Vec2U::new(15, 1), ColorId(8))
        .with_rect(At(Vec2I::new(1, 11)), Vec2U::new(15, 1), ColorId(8))
        .with_rect(At(Vec2I::new(1, 21)), Vec2U::new(15, 1), ColorId(8))
        .with_rect(At(Vec2I::new(1, 31)), Vec2U::new(15, 1), ColorId(8))
        .with_rect(At(Vec2I::new(48, 0)), Vec2U::new(15, 1), ColorId(8))
        .with_rect(At(Vec2I::new(48, 31)), Vec2U::new(15, 1), ColorId(8))
        .with_rect(At(Vec2I::new(48, 41)), Vec2U::new(15, 1), ColorId(8))
        .with_text(At(Vec2I::new(50, 34)), "SCO", &FONT_3_5, ColorId(3))
        .with_text(At(Vec2I::new(3, 14)), "LVL", &FONT_3_5, ColorId(3)),
    positions: BitmapPositions {
        hold_block: Vec2I::new(1, 1),
        level: Vec2I::new(3, 24),
        board: Vec2I::new(17, 0),
        block_queue: Vec2I::new(48, 1),
        score: Vec2I::new(50, 44),
        lines_bar: Vec2I::new(13, 62),
    },
};
