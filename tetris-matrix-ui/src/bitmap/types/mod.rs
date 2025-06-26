use crate::bitmap::{Bitmap, PositionedBitmap};
use crate::constants::{
    UI_BLOCK_HEIGHT,
    UI_BLOCK_QUEUE_SIZE,
    UI_BLOCK_WIDTH,
    UI_BOARD_HEIGHT,
    UI_BOARD_WIDTH,
    UI_CENTERED_BLOCK_HEIGHT,
    UI_CENTERED_BLOCK_WIDTH,
    UI_CHAR_GAP,
    UI_CHAR_HEIGHT,
    UI_CHAR_WIDTH,
    UI_CUBE_SIZE,
    UI_LEVEL_LINE_COUNT,
    UI_LEVEL_LINE_LENGTH,
    UI_LINES_BAR_HEIGHT,
    UI_LINES_BAR_WIDTH,
    UI_MATRIX_SIZE,
    UI_MODAL_HEIGHT,
    UI_MODAL_WIDTH,
    UI_SCORE_LINE_COUNT,
    UI_SCORE_LINE_LENGTH,
    UI_WIDE_CHAR_WIDTH,
};

pub type BoardPixelBitmap = Bitmap<UI_CUBE_SIZE>;
pub type BlockBitmap = PositionedBitmap<UI_BLOCK_WIDTH, UI_BLOCK_HEIGHT>;
pub type HoldBlockBitmap =
    Bitmap<UI_CENTERED_BLOCK_WIDTH, UI_CENTERED_BLOCK_HEIGHT>;
pub type CenteredBlockBitmap =
    Bitmap<UI_CENTERED_BLOCK_WIDTH, UI_CENTERED_BLOCK_HEIGHT>;
pub type BlocksQueueBitmap = Bitmap<
    UI_CENTERED_BLOCK_WIDTH,
    { UI_CENTERED_BLOCK_HEIGHT * UI_BLOCK_QUEUE_SIZE },
>;
pub type BoardBitmap = Bitmap<
    { UI_BOARD_WIDTH * UI_CUBE_SIZE },
    { UI_BOARD_HEIGHT * UI_CUBE_SIZE },
>;
pub type CharBitmap = Bitmap<UI_CHAR_WIDTH, UI_CHAR_HEIGHT>;
pub type WideCharBitmap = Bitmap<UI_WIDE_CHAR_WIDTH, UI_CHAR_HEIGHT>;
pub type LevelBitmap = Bitmap<
    { (UI_CHAR_WIDTH + UI_CHAR_GAP) * UI_LEVEL_LINE_LENGTH - UI_CHAR_GAP },
    { (UI_CHAR_HEIGHT + UI_CHAR_GAP) * UI_LEVEL_LINE_COUNT - UI_CHAR_GAP },
>;
pub type ScoreBitmap = Bitmap<
    { (UI_CHAR_WIDTH + UI_CHAR_GAP) * UI_SCORE_LINE_LENGTH - UI_CHAR_GAP },
    { (UI_CHAR_HEIGHT + UI_CHAR_GAP) * UI_SCORE_LINE_COUNT - UI_CHAR_GAP },
>;
pub type LinesBarBitmap = Bitmap<UI_LINES_BAR_WIDTH, UI_LINES_BAR_HEIGHT>;
pub type ModalBitmap = Bitmap<UI_MODAL_WIDTH, UI_MODAL_HEIGHT>;
pub type BackgroundBitmap = Bitmap<UI_MATRIX_SIZE>;
