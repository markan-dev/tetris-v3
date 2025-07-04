mod bitmap_positions;
mod bitmaps;
mod modals;

pub use bitmap_positions::*;
pub use bitmaps::*;
pub use modals::*;
use tetris_core::ui::ColorId;

use crate::state::animation::config::AnimationsConfig;

#[derive(Debug, Clone)]
pub struct UiConfig<const BLOCK_COUNT: usize> {
    pub animations: AnimationsConfig,
    pub block_colors: [ColorId; BLOCK_COUNT],
    pub bm: UiBitmaps<BLOCK_COUNT>,
}
