use tetris_core::Vec2I;
use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::{BlockId, FallingBlock};

use crate::bitmap::ModalBitmap;
use crate::constants::{UI_BOARD_HEIGHT, UI_BOARD_WIDTH};

#[derive(Default)]
pub struct UiCache<'a> {
    pub falling_block: Option<FallingBlock>,
    pub modal: Option<&'a ModalBitmap>,
    pub board: Option<[[Option<BlockId>; UI_BOARD_WIDTH]; UI_BOARD_HEIGHT]>,
    pub lines_animation_frame_offsets: ArrayVec<Vec2I, UI_BOARD_HEIGHT>,
    pub lines: u64,
}
