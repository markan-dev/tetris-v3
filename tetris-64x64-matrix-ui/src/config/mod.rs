mod bitmap_positions;
mod bitmaps;
mod modals;
mod values;

pub use bitmap_positions::*;
pub use bitmaps::*;
pub use modals::*;
use tetris_core::ui::ColorId;
pub use values::*;

use crate::state::animation::config::AnimationsConfig;

#[derive(Debug, Clone)]
pub struct UiConfig<
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_BMP_S: usize,
    const CENTERED_BLOCK_BMP_X: usize,
    const CENTERED_BLOCK_BMP_Y: usize,
    const DIGIT_BMP_X: usize,
    const DIGIT_BMP_Y: usize,
    const BLOCK_CUBE_BMP_S: usize,
    const SCORE_VAL_MAX_L: usize,
    const LEVEL_VAL_MAX_L: usize,
    const LINES_ANIM_MAX_FRAME_C: usize,
    const LINES_BAR_ANIM_MAX_FRAME_C: usize,
    const BLOCK_C: usize,
> {
    pub animation: AnimationsConfig,
    pub values: UiValues,
    pub block_colors: [ColorId; BLOCK_C],
    pub bm: UiBitmaps<
        DISPLAY_X,
        DISPLAY_Y,
        BLOCK_BMP_S,
        CENTERED_BLOCK_BMP_X,
        CENTERED_BLOCK_BMP_Y,
        DIGIT_BMP_X,
        DIGIT_BMP_Y,
        BLOCK_CUBE_BMP_S,
        BLOCK_C,
    >,
}
