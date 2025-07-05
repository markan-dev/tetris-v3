use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::FallingBlock;
use tetris_core::features::bitmap::Bitmap;

#[derive(Debug, Clone)]
pub struct UiCache<
    'a,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const BOARD_Y: usize,
    const SCORE_VAL_MAX_L: usize,
> {
    pub falling_block: Option<FallingBlock>,
    pub modal: Option<&'a Bitmap<DISPLAY_X, DISPLAY_Y>>,
    pub line_indices: ArrayVec<usize, BOARD_Y>,
    pub lines: u64,
    pub score_digits: [(u8, u8); SCORE_VAL_MAX_L],
    pub score_digit_index: usize,
}

impl<
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const BOARD_Y: usize,
    const SCORE_VAL_MAX_L: usize,
> Default for UiCache<'_, DISPLAY_X, DISPLAY_Y, BOARD_Y, SCORE_VAL_MAX_L>
{
    fn default() -> Self {
        let mut score_digits = [(1, 1); SCORE_VAL_MAX_L];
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
