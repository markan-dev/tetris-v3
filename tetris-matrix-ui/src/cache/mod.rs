use tetris_core::block::FallingBlock;

use crate::animation::UiAnimationFrames;
use crate::bitmap::ModalBitmap;

#[derive(Default)]
pub struct UiCache<'a> {
    pub falling_block: Option<FallingBlock>,
    pub modal: Option<&'a ModalBitmap>,
    pub animation_frames: UiAnimationFrames,
}
