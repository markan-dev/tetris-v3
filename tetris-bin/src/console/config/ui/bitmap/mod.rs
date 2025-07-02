use tetris_64x64_matrix_ui::config::{
    BitmapPositions,
    ModalBitmaps,
    UiBitmaps,
};
use tetris_64x64_matrix_ui::constants::{
    UI_BLOCK_CUBE_SIZE,
    UI_BLOCK_SIZE,
    UI_MODAL_HEIGHT,
};
use tetris_backend::core::features::bitmap::block_bitmaps::{
    BlockOutlineBitmaps,
    CenteredBlockBitmaps,
    FilledBlockBitmaps,
};
use tetris_backend::core::features::bitmap::options::{
    BorderStyle,
    BorderType,
    FontStyle,
};
use tetris_backend::core::features::bitmap::{Area, Bitmap};
use tetris_backend::core::ui::ColorId;
use tetris_backend::core::{Vec2I, Vec2U};

use crate::config::game::{BLOCK_COUNT, BLOCK_POINTS};
use crate::config::ui::BLOCK_COLORS;
use crate::config::ui::font::{DIGITS, FIXED_SIZE_FONT, MAIN_FONT};

const FONT_STYLE: FontStyle = FontStyle {
    color_id: ColorId(3),
    gap: 1,
    space_width: 3,
};

const BORDER_STYLE: BorderStyle = BorderStyle {
    color_id: ColorId(8),
    width: 1,
    border_type: BorderType::All,
};

const CUBE_BITMAP: Bitmap<UI_BLOCK_CUBE_SIZE> = Bitmap::filled(ColorId::BLACK);

const FILLED_BLOCK_BITMAPS: FilledBlockBitmaps<
    UI_BLOCK_SIZE,
    UI_BLOCK_SIZE,
    BLOCK_COUNT,
> = FilledBlockBitmaps::new(&BLOCK_POINTS, &BLOCK_COLORS, &CUBE_BITMAP);

pub const UI_BITMAPS: UiBitmaps<BLOCK_COUNT> = UiBitmaps {
    digits: DIGITS,
    blocks: FILLED_BLOCK_BITMAPS,
    block_outlines: BlockOutlineBitmaps::new(&FILLED_BLOCK_BITMAPS),
    centered_blocks: CenteredBlockBitmaps::new(&FILLED_BLOCK_BITMAPS),
    block_cube: CUBE_BITMAP,
    modals: ModalBitmaps {
        paused: Bitmap::EMPTY.insert_centered(
            &Bitmap::<39, UI_MODAL_HEIGHT>::filled(ColorId::BLACK)
                .insert_centered_text("PAUSED", &MAIN_FONT, &FONT_STYLE)
                .insert_border(&BORDER_STYLE),
        ),
        game_over: Bitmap::EMPTY.insert_centered(
            &Bitmap::<54, UI_MODAL_HEIGHT>::filled(ColorId::BLACK)
                .insert_centered_text("GAME OVER", &MAIN_FONT, &FONT_STYLE)
                .insert_border(&BORDER_STYLE),
        ),
        start: Bitmap::EMPTY.insert_centered(
            &Bitmap::<54, UI_MODAL_HEIGHT>::filled(ColorId::BLACK)
                .insert_centered_text("TETRIS V3", &MAIN_FONT, &FONT_STYLE)
                .insert_border(&BORDER_STYLE),
        ),
    },
    bg: Bitmap::EMPTY
        .fill_area(Area::new(Vec2U::new(0, 0), Vec2U::new(1, 64)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(16, 0), Vec2U::new(1, 64)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(47, 0), Vec2U::new(1, 64)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(63, 0), Vec2U::new(1, 64)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(0, 63), Vec2U::new(64, 1)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(1, 0), Vec2U::new(15, 1)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(1, 11), Vec2U::new(15, 1)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(1, 21), Vec2U::new(15, 1)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(1, 31), Vec2U::new(15, 1)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(48, 0), Vec2U::new(15, 1)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(48, 31), Vec2U::new(15, 1)), ColorId(8))
        .fill_area(Area::new(Vec2U::new(48, 41), Vec2U::new(15, 1)), ColorId(8))
        .insert_text(Vec2I::new(50, 34), "SCO", &FIXED_SIZE_FONT, &FONT_STYLE)
        .insert_text(Vec2I::new(3, 14), "LVL", &FIXED_SIZE_FONT, &FONT_STYLE),
    positions: BitmapPositions {
        hold_block: Vec2I::new(1, 1),
        level: Vec2I::new(3, 24),
        modal: Vec2I::new(0, 26),
        board: Vec2I::new(17, 0),
        block_queue: Vec2I::new(48, 1),
        score: Vec2I::new(50, 44),
        lines_bar: Vec2I::new(13, 62),
    },
};
