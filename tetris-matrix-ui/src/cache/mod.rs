use tetris_core::block::{BlockId, FallingBlock};

use crate::animation::UiAnimationFrames;
use crate::bitmap::ModalBitmap;
use crate::constants::{UI_BOARD_HEIGHT, UI_BOARD_WIDTH};

#[derive(Default)]
pub struct UiCache<'a> {
    pub falling_block: Option<FallingBlock>,
    pub modal: Option<&'a ModalBitmap>,
    pub board: Option<[[Option<BlockId>; UI_BOARD_WIDTH]; UI_BOARD_HEIGHT]>,
    pub animation_frames: UiAnimationFrames,
    pub lines: u64,
}
