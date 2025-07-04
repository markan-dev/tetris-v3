use tetris_core::features::bitmap::Bitmap;

use crate::constants::{UI_MODAL_HEIGHT, UI_MODAL_WIDTH};

type Modal = Bitmap<UI_MODAL_WIDTH, UI_MODAL_HEIGHT>;

#[derive(Debug, Clone)]
pub struct ModalBitmaps {
    pub paused: Modal,
    pub game_over: Modal,
    pub start: Modal,
}
