use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::FallingBlock;

use crate::bitmap::ModalBitmap;
use crate::constants::UI_BOARD_HEIGHT;

#[derive(Default)]
pub struct UiCache<'a> {
    pub falling_block: Option<FallingBlock>,
    pub modal: Option<&'a ModalBitmap>,
    pub line_indices: ArrayVec<usize, UI_BOARD_HEIGHT>,
    pub lines: u64,
}
