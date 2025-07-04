use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::FallingBlock;
use tetris_core::features::bitmap::Bitmap;

use crate::constants::{
    UI_BOARD_HEIGHT,
    UI_MODAL_HEIGHT,
    UI_MODAL_WIDTH,
    UI_SCORE_MAX_LENGTH,
};

#[derive(Debug, Clone)]
pub struct UiCache<'a> {
    pub falling_block: Option<FallingBlock>,
    pub modal: Option<&'a Bitmap<UI_MODAL_WIDTH, UI_MODAL_HEIGHT>>,
    pub line_indices: ArrayVec<usize, UI_BOARD_HEIGHT>,
    pub lines: u64,
    pub score_digits: [(u8, u8); UI_SCORE_MAX_LENGTH],
    pub score_digit_index: usize,
}

impl Default for UiCache<'_> {
    fn default() -> Self {
        let mut score_digits = [(1, 1); UI_SCORE_MAX_LENGTH];
        score_digits[0] = (0, 0);
        Self {
            falling_block: None,
            modal: None,
            line_indices: ArrayVec::new(),
            lines: 0,
            score_digits,
            score_digit_index: 0,
        }
    }
}
