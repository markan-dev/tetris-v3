use std::time::Duration;

use tetris_core::Points;
use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::{BlockId, FallingBlock};
use tetris_core::game::GameStatus;
use tetris_core::ui::Ui;

#[derive(Debug, Clone)]
pub struct UiMock;

impl UiMock {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_LENGTH: usize,
> Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_LENGTH> for UiMock
{
    fn hold_block_changed(&mut self, _id: BlockId) {}

    fn board_changed(
        &mut self,
        _points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
    }

    fn falling_block_changed(&mut self, _block: FallingBlock) {}

    fn blocks_queue_changed(
        &mut self,
        _blocks: &[BlockId; BLOCK_QUEUE_LENGTH],
    ) {
    }

    fn score_changed(&mut self, _score: u64, _points: &[Points]) {}

    fn level_changed(&mut self, _level: u64) {}

    fn lines_changed(
        &mut self,
        _lines: u64,
        _indices: ArrayVec<usize, BOARD_HEIGHT>,
    ) {
    }

    fn status_changed(&mut self, _status: GameStatus) {}

    fn process(&mut self, _delta: Duration) {}

    fn animation_frame(&mut self, _delta: Duration) {}

    fn lines_anim_active(&self) -> bool {
        false
    }
}
