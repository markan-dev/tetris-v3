mod bitmap_positions;
mod blocks;
mod centered_blocks;
mod modals;

pub use bitmap_positions::*;
pub use blocks::*;
pub use centered_blocks::*;
pub use modals::*;

use crate::bitmap::BackgroundBitmap;

pub struct UiConfig<const BLOCK_COUNT: usize> {
    pub blocks: UiBlocks<BLOCK_COUNT>,
    pub centered_blocks: UiCenteredBlocks<BLOCK_COUNT>,
    pub modals: UiModals,
    pub bg: BackgroundBitmap,
    pub positions: UiBitmapPositions,
}
