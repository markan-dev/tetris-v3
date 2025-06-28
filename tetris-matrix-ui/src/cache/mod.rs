use tetris_core::block::FallingBlock;

use crate::bitmap::{BoardBitmap, ModalBitmap};

#[derive(Default)]
pub struct UiCache<'a> {
    pub board: BoardBitmap,
    pub falling_block: FallingBlock,
    pub modal: Option<&'a ModalBitmap>,
}
