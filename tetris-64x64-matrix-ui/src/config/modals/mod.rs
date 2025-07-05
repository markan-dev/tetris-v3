use tetris_core::features::bitmap::Bitmap;

use crate::constants::UI_DISPLAY_SIZE;

type Modal = Bitmap<UI_DISPLAY_SIZE>;

#[derive(Debug, Clone)]
pub struct ModalBitmaps {
    pub paused: Modal,
    pub game_over: Modal,
    pub start: Modal,
}
