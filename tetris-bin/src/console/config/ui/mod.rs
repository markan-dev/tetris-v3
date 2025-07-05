mod animations;
mod bitmap;
mod color;
mod digits_3_5;

pub use animations::*;
pub use bitmap::*;
pub use color::*;
pub use digits_3_5::*;

pub mod font;

use tetris_64x64_matrix_ui::config::UiConfig;

use crate::config::game::BLOCK_COUNT;

pub const UI_CONFIG: UiConfig<BLOCK_COUNT> = UiConfig {
    animations: ANIMATIONS_CONFIG,
    block_colors: BLOCK_COLORS,
    bm: UI_BITMAPS,
};
