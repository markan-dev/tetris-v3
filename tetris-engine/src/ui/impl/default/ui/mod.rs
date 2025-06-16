use core::time::Duration;

use crate::core::constants::{
    BLOCK_QUEUE_SIZE,
    BLOCK_SIZE,
    BOARD_HEIGHT,
    BOARD_WIDTH,
    MATRIX_HEIGHT,
    MATRIX_WIDTH,
};
use crate::core::game::components::score_computer::Points;
use crate::prelude::BlockId;
use crate::ui::matrix_display::MatrixDisplay;
use crate::ui::options::UiOptions;
use crate::ui::{Ui, UiBlock, UiBuffer, UiCache};

pub struct MatrixUiImpl<'a> {
    matrix_display: &'a mut dyn MatrixDisplay<MATRIX_WIDTH, MATRIX_HEIGHT>,
    buffer: UiBuffer<MATRIX_WIDTH, MATRIX_HEIGHT>,
    cache: UiCache,
}

impl<'a> MatrixUiImpl<'a> {
    #[must_use]
    pub fn new(
        _options: &UiOptions,
        matrix_display: &'a mut dyn MatrixDisplay<MATRIX_WIDTH, MATRIX_HEIGHT>,
    ) -> Self {
        Self {
            matrix_display,
            buffer: UiBuffer::default(),
            cache: UiCache::default(),
        }
    }
}

impl Ui for MatrixUiImpl<'_> {
    fn hold_block_changed(&mut self, _block: UiBlock<BLOCK_SIZE>) {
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
        _block: UiBlock<BLOCK_SIZE>,
        _ghost_y_offset: Option<u8>,
        _cover_previous: bool,
    ) {
        todo!()
    }

    fn blocks_queue_changed(
        &mut self,
        _blocks: [UiBlock<BLOCK_SIZE>; BLOCK_QUEUE_SIZE],
    ) {
        todo!()
    }

    fn score_changed(&mut self, _score: u64, _points: &[Points]) {
        todo!()
    }

    fn level_changed(&mut self, _level: u64) {
        todo!()
    }

    fn show_modal(&mut self, _text: &'static str) {
        todo!()
    }

    fn hide_modal(&mut self) {
        todo!()
    }

    fn lines_changed(&mut self, _indices: &[usize], _lines: u64) {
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
