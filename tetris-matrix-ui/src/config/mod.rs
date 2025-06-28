mod bitmap_positions;
mod block;
mod blocks;
mod centered_blocks;
mod modals;

pub use bitmap_positions::*;
pub use block::*;
pub use blocks::*;
pub use centered_blocks::*;
pub use modals::*;
use tetris_core::ui::ColorId;

use crate::animation::UiAnimationConfig;
use crate::bitmap::BackgroundBitmap;

pub struct UiConfig<const BLOCK_COUNT: usize> {
    pub animation: UiAnimationConfig,
    pub block_colors: [ColorId; BLOCK_COUNT],
    pub blocks: UiBlocks<BLOCK_COUNT>,
    pub centered_blocks: UiCenteredBlocks<BLOCK_COUNT>,
    pub modals: UiModals,
    pub bg: BackgroundBitmap,
    pub positions: UiBitmapPositions,
}
