use crate::core::Vector2I;
use crate::core::game::block::BlockId;
use crate::core::game::score_computer::Points;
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
    const BLOCK_QUEUE_SIZE: usize,
> Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE> for UiMock
{
    fn update_board(
        &mut self,
        _fields: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
    }

    fn update_block_points(&mut self, _points: &[Vector2I], _id: BlockId) {}

    fn update_block_position(
        &mut self,
        _position: Vector2I,
        _ghost_y_offset: Option<usize>,
    ) {
    }

    fn update_blocks_queue(&mut self, _blocks: &[BlockId; BLOCK_QUEUE_SIZE]) {}

    fn update_score(&mut self, _score: usize, _points: &[Points]) {}

    fn update_level(&mut self, _level: usize) {}

    fn remove_lines(&mut self, _indices: &[usize]) {}

    fn play(&mut self) {}

    fn pause(&mut self) {}

    fn resume(&mut self) {}

    fn game_over(&mut self) {}

    fn refresh(&mut self) {}
}
