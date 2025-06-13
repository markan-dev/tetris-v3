use std::time::Duration;

use crate::core::block::BlockId;
use crate::core::constants::{
    BLOCK_QUEUE_SIZE,
    BLOCK_SIZE,
    BOARD_HEIGHT,
    BOARD_WIDTH,
};
use crate::core::game::components::score_computer::Points;
use crate::ui::{
    Ui,
    UiBlock,
};

pub struct UiMock {}

impl UiMock {
    #[must_use]
    pub const fn new() -> Self {
        Self {}
    }
}

impl Default for UiMock {
    fn default() -> Self {
        Self::new()
    }
}

impl Ui for UiMock {
    fn hold_block_changed(&mut self, _block: UiBlock<BLOCK_SIZE>) {}

    fn board_changed(
        &mut self,
        _points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
    }

    fn falling_block_changed(
        &mut self,
        _block: UiBlock<BLOCK_SIZE>,
        _ghost_y_offset: Option<u8>,
        _cover_previous: bool,
    ) {
    }

    fn blocks_queue_changed(
        &mut self,
        _blocks: [UiBlock<BLOCK_SIZE>; BLOCK_QUEUE_SIZE],
    ) {
    }

    fn score_changed(&mut self, _score: u64, _points: &[Points]) {}

    fn level_changed(&mut self, _level: u64) {}

    fn lines_changed(&mut self, _indices: &[usize], _lines: u64) {}

    fn show_modal(&mut self, _text: &'static str) {}

    fn hide_modal(&mut self) {}

    fn process(&mut self, _delta: Duration) {}

    fn animation_frame(&mut self, _delta: Duration) {}

    fn lines_animation(&self) -> bool {
        false
    }
}
