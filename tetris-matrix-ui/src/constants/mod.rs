pub const UI_BOARD_HEIGHT: usize = 21;
pub const UI_BOARD_WIDTH: usize = 10;

pub const UI_BLOCK_CUBE_COUNT: usize = 4;
pub const UI_BLOCK_QUEUE_LENGTH: usize = 3;

pub const UI_MATRIX_WIDTH: usize = 64;
pub const UI_MATRIX_HEIGHT: usize = 64;

pub const UI_BLOCK_WIDTH: usize = UI_BLOCK_CUBE_SIZE * UI_BLOCK_CUBE_COUNT;
pub const UI_BLOCK_HEIGHT: usize = UI_BLOCK_WIDTH;
pub const UI_BLOCK_CUBE_SIZE: usize = 3;

pub const UI_CHAR_MIN_WIDTH: usize = 3;
pub const UI_CHAR_WIDTH: usize = 5;
pub const UI_CHAR_HEIGHT: usize = 5;
pub const UI_CHAR_GAP: usize = 1;

pub const UI_DIGIT_WIDTH: usize = 3;
pub const UI_DIGIT_HEIGHT: usize = 5;

pub const UI_CENTERED_BLOCK_WIDTH: usize = 15;
pub const UI_CENTERED_BLOCK_HEIGHT: usize = 10;

pub const UI_SCORE_LINE_LENGTH: usize = 3;
pub const UI_SCORE_VALUE_MAX_LENGTH: usize = 9;

pub const UI_LEVEL_LINE_LENGTH: usize = 3;
pub const UI_LEVEL_VALUE_MAX_LENGTH: usize = 3;

pub const UI_MODAL_WIDTH: usize = 64;
pub const UI_MODAL_HEIGHT: usize = 11;

pub const UI_LINES_BAR_LENGTH: usize = 10;
pub const UI_LINES_BAR_SEGMENT_LENGTH: usize =
    UI_LINES_BAR_ANIMATION_LENGTH / UI_LINES_BAR_LENGTH;

pub const UI_LINES_BAR_ANIMATION_FRAME_WIDTH: usize = 2;
pub const UI_LINES_BAR_ANIMATION_FRAME_HEIGHT: usize = 1;
pub const UI_LINES_BAR_ANIMATION_LENGTH: usize = 31;

pub const UI_LINES_ANIMATION_FRAME_WIDTH: usize = 1;
pub const UI_LINES_ANIMATION_FRAME_HEIGHT: usize = UI_BLOCK_CUBE_SIZE;
pub const UI_LINES_ANIMATION_LENGTH: usize = 30;
