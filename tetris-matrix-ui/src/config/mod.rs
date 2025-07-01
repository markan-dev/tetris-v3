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

use crate::animation::state::config::UiAnimationConfig;
use crate::bitmap_types::BackgroundBitmap;
use crate::{BoardCubeBitmap, Digits};

pub struct UiConfig<'a, const BLOCK_COUNT: usize> {
    pub animation: UiAnimationConfig,
    pub block_colors: &'a [ColorId; BLOCK_COUNT],
    pub digits: &'a Digits,
    pub blocks: UiBlocks<BLOCK_COUNT>,
    pub centered_blocks: UiCenteredBlocks<BLOCK_COUNT>,
    pub modals: UiModals,
    pub bg: BackgroundBitmap,
    pub board_cube: BoardCubeBitmap,
    pub positions: UiBitmapPositions,
}
