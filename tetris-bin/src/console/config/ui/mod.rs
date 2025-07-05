use std::time::Duration;

use tetris_backend::core::features::bitmap::Bitmap;
use tetris_backend::core::features::bitmap::block::{
    BlockOutlineBitmaps,
    CenteredBlockBitmaps,
    FilledBlockBitmaps,
};
use tetris_backend::core::features::bitmap::digits::DIGITS_3_5;
use tetris_backend::core::features::bitmap::font::{FONT_3_5, FONT_5_7};
use tetris_backend::core::features::bitmap::options::Alignment::Center;
use tetris_backend::core::features::bitmap::options::BorderWidth;
use tetris_backend::core::features::bitmap::options::Location::{Align, At};
use tetris_backend::core::ui::ColorId;
use tetris_backend::core::{Vec2I, Vec2U};
use tetris_matrix_ui::config::{
    BitmapPositions,
    ModalBitmaps,
    UiBitmaps,
    UiConfig,
    UiValues,
};
use tetris_matrix_ui::crossterm::style::Color;
use tetris_matrix_ui::state::animation::config::{
    AnimationDurationConfig,
    AnimationFrameConfig,
    AnimationsConfig,
};

use crate::config::game::{BLOCK_C, BLOCK_CUBE_C, BLOCK_POINTS};

const DISPLAY_X: usize = 64;
const DISPLAY_Y: usize = 64;
const BOARD_X: usize = 10;
const BOARD_Y: usize = 21;
const BLOCK_QUEUE_L: usize = 3;
const BLOCK_BMP_S: usize = BLOCK_CUBE_C * CUBE_BMP_S;
const CENTERED_BLOCK_BMP_X: usize = 15;
const CENTERED_BLOCK_BMP_Y: usize = 10;
const DIGITS_BMP_X: usize = 3;
const DIGITS_BMP_Y: usize = 5;
const SCORE_VAL_MAX_L: usize = 9;
const LEVEL_VAL_MAX_L: usize = 3;
const LINES_ANIM_MAX_FRAME_C: usize = 30;
const LINES_BAR_ANIM_MAX_FRAME_C: usize = 31;
const CUBE_BMP_S: usize = 3;

const BLOCK_CUBE_BMP: Bitmap<CUBE_BMP_S> = Bitmap::filled_with(ColorId::BLACK);

const BLOCK_COLORS: [ColorId; BLOCK_C] = [
    ColorId(1),
    ColorId(2),
    ColorId(3),
    ColorId(4),
    ColorId(5),
    ColorId(6),
    ColorId(7),
];

const FILLED_BLOCK_BMPS: FilledBlockBitmaps<BLOCK_BMP_S, BLOCK_C> =
    FilledBlockBitmaps::new(&BLOCK_POINTS, &BLOCK_COLORS, &BLOCK_CUBE_BMP);

pub const COLORS: [Color; 9] = [
    Color::Black,
    Color::Cyan,
    Color::Yellow,
    Color::Red,
    Color::Green,
    Color::Magenta,
    Color::DarkBlue,
    Color::DarkYellow,
    Color::White,
];

pub const UI_CONFIG: UiConfig<
    DISPLAY_X,
    DISPLAY_Y,
    BOARD_X,
    BOARD_Y,
    BLOCK_QUEUE_L,
    BLOCK_BMP_S,
    CENTERED_BLOCK_BMP_X,
    CENTERED_BLOCK_BMP_Y,
    DIGITS_BMP_X,
    DIGITS_BMP_Y,
    CUBE_BMP_S,
    SCORE_VAL_MAX_L,
    LEVEL_VAL_MAX_L,
    LINES_ANIM_MAX_FRAME_C,
    LINES_BAR_ANIM_MAX_FRAME_C,
    BLOCK_C,
> = UiConfig {
    animation: AnimationsConfig {
        duration: AnimationDurationConfig {
            lines: Duration::from_millis(10),
            lines_bar: Duration::from_millis(50),
            score: Duration::from_millis(50),
        },
        frame: AnimationFrameConfig {
            lines: Vec2U::new(1, CUBE_BMP_S),
            lines_bar: Vec2U::new(2, 1),
            lines_bar_color: ColorId(4),
        },
    },
    values: UiValues {
        score_line_length: 3,
        level_line_length: 3,
        lines_bar_length: 10,
    },
    block_colors: BLOCK_COLORS,
    bm: UiBitmaps {
        digits: DIGITS_3_5,
        blocks: FILLED_BLOCK_BMPS,
        block_outlines: BlockOutlineBitmaps::new(&FILLED_BLOCK_BMPS),
        centered_blocks: CenteredBlockBitmaps::new(&FILLED_BLOCK_BMPS),
        block_cube: BLOCK_CUBE_BMP,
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
            lines_bar: Vec2I::new(13, 32),
        },
    },
};
