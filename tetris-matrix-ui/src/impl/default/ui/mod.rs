use core::time::Duration;

use tetris_engine::Points;
use tetris_engine::block::BlockId;
use tetris_engine::constants::{
    BLOCK_QUEUE_SIZE,
    BOARD_HEIGHT,
    BOARD_WIDTH,
    MATRIX_HEIGHT,
    MATRIX_WIDTH,
};
use tetris_engine::game::state::GameStatus;
use tetris_engine::ui::Ui;

use crate::config::MatrixUiConfig;
use crate::matrix_display::MatrixDisplay;
use crate::options::UiOptions;
use crate::{UiBuffer, UiCache};

pub struct MatrixUiImpl<'a, 'b> {
    config: &'a MatrixUiConfig,
    matrix_display: &'b mut dyn MatrixDisplay<MATRIX_WIDTH, MATRIX_HEIGHT>,
    buffer: UiBuffer<MATRIX_WIDTH, MATRIX_HEIGHT>,
    cache: UiCache,
}

impl<'a, 'b> MatrixUiImpl<'a, 'b> {
    #[must_use]
    pub fn new(
        config: &'a MatrixUiConfig,
        _options: &UiOptions,
        matrix_display: &'b mut dyn MatrixDisplay<MATRIX_WIDTH, MATRIX_HEIGHT>,
    ) -> Self {
        Self {
            config,
            matrix_display,
            buffer: UiBuffer::default(),
            cache: UiCache::default(),
        }
    }
}

impl Ui for MatrixUiImpl<'_, '_> {
    fn hold_block_changed(&mut self, _block_id: BlockId) {
        todo!()
    }

    fn board_changed(
        &mut self,
        _points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
        todo!()
    }

    fn falling_block_changed(
        &mut self,
        _block_id: BlockId,
        _rotation: usize,
        _ghost_y_offset: Option<u8>,
        _cover_previous: bool,
    ) {
        todo!()
    }

    fn blocks_queue_changed(&mut self, _blocks: [BlockId; BLOCK_QUEUE_SIZE]) {
        todo!()
    }

    fn score_changed(&mut self, _score: u64, _points: &[Points]) {
        todo!()
    }

    fn level_changed(&mut self, _level: u64) {
        todo!()
    }

    fn status_changed(&mut self, _status: GameStatus) {
        todo!()
    }

    fn lines_changed(&mut self, _lines: u64, _indices: &[usize]) {
        todo!()
    }

    fn process(&mut self, _delta: Duration) {
        todo!()
    }

    fn animation_frame(&mut self, _delta: Duration) {
        todo!()
    }

    fn lines_animation(&self) -> bool {
        todo!()
    }
}
