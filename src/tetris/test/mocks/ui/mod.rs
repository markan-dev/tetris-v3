use crate::core::Vec2I;
use crate::core::block::BlockId;
use crate::core::game::components::score_computer::Points;
use crate::ui::Ui;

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
    fn update_hold_block(&mut self, _points: &[Vec2I], _id: BlockId) {}

    fn update_board(
        &mut self,
        _fields: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
    }

    fn update_block_points(&mut self, _points: &[Vec2I], _id: BlockId) {}

    fn update_block_position(
        &mut self,
        _position: Vec2I,
        _ghost_y_offset: Option<u32>,
    ) {
    }

    fn update_blocks_queue(
        &mut self,
        _blocks: [[Vec2I; BLOCK_SIZE]; BLOCK_QUEUE_SIZE],
    ) {
    }

    fn update_score(&mut self, _score: u32, _points: &[Points]) {}

    fn update_level(&mut self, _level: u32) {}

    fn remove_lines(&mut self, _indices: &[usize]) {}

    fn play(&mut self) {}

    fn pause(&mut self) {}

    fn resume(&mut self) {}

    fn game_over(&mut self) {}

    fn refresh(&mut self) {}
}
