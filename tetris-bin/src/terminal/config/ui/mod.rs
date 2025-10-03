use tetris_backend::core::app::ui::ColorId;
use tetris_backend::core::features::bitmap::Bitmap;
use tetris_backend::core::features::bitmap::block::{
    BlockOutlineBitmaps,
    FilledBlockBitmaps,
};
use tetris_backend::core::features::bitmap::options::FillType;
use tetris_backend::core::math::Vec2U;
use tetris_matrix_ui::crossterm::style::Color;
use tetris_matrix_ui::ui::config::{Theme, UiBoardConfig, UiConfig};

use crate::config::backend::{BLOCK_C, BLOCK_CUBE_C, BLOCK_POINTS};

pub const DISPLAY_X: usize = 64;
pub const DISPLAY_Y: usize = 64;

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

pub const THEME: Theme<7> = Theme {
    block: [
        ColorId(1),
        ColorId(2),
        ColorId(3),
        ColorId(4),
        ColorId(5),
        ColorId(6),
        ColorId(7),
    ],
    background: ColorId(0),
    foreground: ColorId(3),
    highlight: ColorId(4),
};

const CUBE_S: usize = 3;
const CUBE_BMP: Bitmap<CUBE_S> =
    Bitmap::new().filled(FillType::Cover(ColorId::BLACK));
const BLOCK_BMP_S: usize = BLOCK_CUBE_C * CUBE_S;

pub const FILLED_BLOCK_BITMAPS: FilledBlockBitmaps<
    { BLOCK_CUBE_C * CUBE_S },
    BLOCK_C,
> = FilledBlockBitmaps::new(&BLOCK_POINTS, &THEME.block, &CUBE_BMP);

pub const BLOCK_OUTLINE_BITMAPS: BlockOutlineBitmaps<BLOCK_BMP_S, BLOCK_C> =
    BlockOutlineBitmaps::new(&FILLED_BLOCK_BITMAPS);

pub const UI_CONFIG: UiConfig<BLOCK_C> = UiConfig {
    board: UiBoardConfig {
        position: Vec2U::new(15, 0),
        cube_size: CUBE_S,
    },
    theme: &THEME,
};
