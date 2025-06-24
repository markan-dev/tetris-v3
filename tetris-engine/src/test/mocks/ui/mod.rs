use std::time::Duration;

use crate::Points;
use crate::block::BlockId;
use crate::constants::{BLOCK_QUEUE_SIZE, BOARD_HEIGHT, BOARD_WIDTH};
use crate::game::state::GameStatus;
use crate::ui::Ui;

pub struct UiMock;

impl UiMock {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Ui for UiMock {
    fn hold_block_changed(&mut self, _block_id: BlockId) {}

    fn board_changed(
        &mut self,
        _points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
    }

    fn falling_block_changed(
        &mut self,
        _block_id: BlockId,
        _rotation: usize,
        _ghost_y_offset: Option<u8>,
        _cover_previous: bool,
    ) {
    }

    fn blocks_queue_changed(&mut self, _blocks: [BlockId; BLOCK_QUEUE_SIZE]) {}

    fn score_changed(&mut self, _score: u64, _points: &[Points]) {}

    fn level_changed(&mut self, _level: u64) {}

    fn lines_changed(&mut self, _indices: &[usize], _lines: u64) {}

    fn status_changed(&mut self, _status: GameStatus) {}

    fn process(&mut self, _delta: Duration) {}

    fn animation_frame(&mut self, _delta: Duration) {}

    fn lines_animation(&self) -> bool {
        false
    }
}
