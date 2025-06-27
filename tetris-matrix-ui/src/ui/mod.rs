use core::time::Duration;

use tetris_core::Points;
use tetris_core::block::BlockId;
use tetris_core::game::GameStatus;
use tetris_core::ui::Ui;

use crate::config::UiConfig;
use crate::constants::{
    UI_BLOCK_QUEUE_LENGTH,
    UI_BOARD_HEIGHT,
    UI_BOARD_WIDTH,
    UI_MATRIX_SIZE,
};
use crate::matrix_display::MatrixDisplay;
use crate::options::UiOptions;
use crate::{UiBuffer, UiCache};

pub struct MatrixUiImpl<'a, 'b, const BLOCK_COUNT: usize> {
    config: &'a UiConfig<BLOCK_COUNT>,
    matrix_display: &'b mut dyn MatrixDisplay<UI_MATRIX_SIZE, UI_MATRIX_SIZE>,
    buffer: UiBuffer<UI_MATRIX_SIZE, UI_MATRIX_SIZE>,
    cache: UiCache,
}

impl<'a, 'b, const BLOCK_COUNT: usize> MatrixUiImpl<'a, 'b, BLOCK_COUNT> {
    #[must_use]
    pub fn new(
        config: &'a UiConfig<BLOCK_COUNT>,
        _options: &UiOptions,
        matrix_display: &'b mut dyn MatrixDisplay<UI_MATRIX_SIZE, UI_MATRIX_SIZE>,
    ) -> Self {
        Self {
            config,
            matrix_display,
            buffer: UiBuffer::default(),
            cache: UiCache::default(),
        }
    }
}

impl<const BLOCK_COUNT: usize>
    Ui<UI_BOARD_WIDTH, UI_BOARD_HEIGHT, UI_BLOCK_QUEUE_LENGTH>
    for MatrixUiImpl<'_, '_, BLOCK_COUNT>
{
    fn hold_block_changed(&mut self, _block_id: BlockId) {
        todo!()
    }

    fn board_changed(
        &mut self,
        _points: &[[Option<BlockId>; UI_BOARD_WIDTH]; UI_BOARD_HEIGHT],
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

    fn blocks_queue_changed(
        &mut self,
        _blocks: [BlockId; UI_BLOCK_QUEUE_LENGTH],
    ) {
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
