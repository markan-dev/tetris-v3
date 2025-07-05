use tetris_core::features::bitmap::Bitmap;

#[derive(Debug, Clone)]
pub struct ModalBitmaps<const DISPLAY_X: usize, const DISPLAY_Y: usize> {
    pub paused: Bitmap<DISPLAY_X, DISPLAY_Y>,
    pub game_over: Bitmap<DISPLAY_X, DISPLAY_Y>,
    pub start: Bitmap<DISPLAY_X, DISPLAY_Y>,
}
