mod bitmap_positions;
mod blocks;
mod centered_blocks;
mod modals;

pub use bitmap_positions::*;
pub use blocks::*;
pub use centered_blocks::*;
pub use modals::*;

use crate::bitmap::BackgroundBitmap;

pub struct UiConfig {
    pub blocks: UiBlocks,
    pub centered_blocks: UiCenteredBlocks,
    pub modals: UiModals,
    pub bg: BackgroundBitmap,
    pub positions: UiBitmapPositions,
}
