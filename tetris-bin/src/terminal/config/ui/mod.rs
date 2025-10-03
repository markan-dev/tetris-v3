use tetris_backend::core::app::ui::ColorId;
use tetris_backend::core::features::bitmap::Bitmap;
use tetris_backend::core::features::bitmap::options::FillType;
use tetris_matrix_ui::crossterm::style::Color;

use crate::config::backend::BLOCK_C;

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

pub const BLOCK_COLORS: [ColorId; BLOCK_C] = [
    ColorId(1),
    ColorId(2),
    ColorId(3),
    ColorId(4),
    ColorId(5),
    ColorId(6),
    ColorId(7),
];

const CUBE_S: usize = 3;
pub const CUBE_BMP: Bitmap<CUBE_S> =
    Bitmap::new().filled(FillType::Cover(ColorId::BLACK));
// pub const BLOCK_BMP_S: usize = BLOCK_CUBE_C * CUBE_S;

// pub const FILLED_BLOCK_BITMAPS: FilledBlockBitmaps<BLOCK_BMP_S, BLOCK_C> =
//     FilledBlockBitmaps::new(&BLOCK_POINTS, &BLOCK_COLORS, &CUBE_BMP);
