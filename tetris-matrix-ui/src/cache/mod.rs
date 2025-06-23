use arrayvec::ArrayVec;
use tetris_engine::constants::{BLOCK_QUEUE_SIZE, BOARD_HEIGHT, BOARD_WIDTH};

use crate::bitmap::Bitmap;
use crate::constants::{
    UI_BLOCK_HEIGHT,
    UI_BLOCK_WIDTH,
    UI_CHAR_HEIGHT,
    UI_CHAR_WIDTH,
    UI_CUBE_SIZE,
    UI_LEVEL_LINE_COUNT,
    UI_LEVEL_LINE_LENGTH,
    UI_LINES_BAR_HEIGHT,
    UI_LINES_BAR_WIDTH,
    UI_MODAL_HEIGHT,
    UI_MODAL_WIDTH,
    UI_SCORE_LINE_COUNT,
    UI_SCORE_LINE_LENGTH,
    UI_THIN_BLOCK_HEIGHT,
    UI_WIDE_CHAR_WIDTH,
};

pub type BlockBitmap = Bitmap<UI_BLOCK_WIDTH, UI_BLOCK_HEIGHT>;
pub type ThinBlockBitmap = Bitmap<UI_BLOCK_WIDTH, UI_THIN_BLOCK_HEIGHT>;
pub type BlocksQueueBitmap = [ThinBlockBitmap; BLOCK_QUEUE_SIZE];
pub type BoardBitmap =
    Bitmap<{ BOARD_WIDTH * UI_CUBE_SIZE }, { BOARD_HEIGHT * UI_CUBE_SIZE }>;
pub type CharBitmap = Bitmap<UI_CHAR_WIDTH, UI_CHAR_HEIGHT>;
pub type WideCharBitmap = Bitmap<UI_WIDE_CHAR_WIDTH, UI_CHAR_HEIGHT>;
pub type LevelBitmaps =
    ArrayVec<CharBitmap, { UI_LEVEL_LINE_LENGTH * UI_LEVEL_LINE_COUNT }>;
pub type ScoreBitmaps =
    ArrayVec<CharBitmap, { UI_SCORE_LINE_LENGTH * UI_SCORE_LINE_COUNT }>;
pub type LinesBitmap = Bitmap<UI_LINES_BAR_WIDTH, UI_LINES_BAR_HEIGHT>;
pub type ModalBitmap = Bitmap<UI_MODAL_WIDTH, UI_MODAL_HEIGHT>;

#[derive(Default)]
pub struct UiCache {
    pub hold_block: ThinBlockBitmap,
    pub level: LevelBitmaps,
    pub score: ScoreBitmaps,
    pub lines: LinesBitmap,
    pub board: BoardBitmap,
    pub falling_block: BlockBitmap,
    pub ghost_block: BlockBitmap,
    pub blocks_queue: BlocksQueueBitmap,
}
