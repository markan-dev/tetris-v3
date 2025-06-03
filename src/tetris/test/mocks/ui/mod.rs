use crate::core::Vec2I;
use crate::core::block::BlockId;
use crate::core::game::components::score_computer::Points;
use crate::ui::{Ui, UiBlock};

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

impl<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BLOCK_QUEUE_SIZE: usize,
> Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_SIZE, BLOCK_QUEUE_SIZE> for UiMock
{
    fn hold_block_changed(&mut self, _block: UiBlock<BLOCK_SIZE>) {}

    fn board_points_changed(
        &mut self,
        _points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
    }

    fn block_points_changed(&mut self, _block: UiBlock<BLOCK_SIZE>) {}

    fn block_position_changed(
        &mut self,
        _position: Vec2I,
        _ghost_y_offset: Option<u32>,
    ) {
    }

    fn blocks_queue_changed(
        &mut self,
        _blocks: [UiBlock<BLOCK_SIZE>; BLOCK_QUEUE_SIZE],
    ) {
    }

    fn score_changed(&mut self, _score: u32, _points: &[Points]) {}

    fn level_changed(&mut self, _level: u32) {}

    fn lines_removed(&mut self, _indices: &[usize]) {}

    fn play_pressed(&mut self) {}

    fn pause_pressed(&mut self) {}

    fn resume_pressed(&mut self) {}

    fn game_over(&mut self) {}

    fn refresh(&mut self) {}
}
