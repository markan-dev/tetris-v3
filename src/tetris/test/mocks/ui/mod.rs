use crate::core::Vector2I;
use crate::core::game::block::BlockName;
use crate::core::game::score_computer::{Points, PointsLabel};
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
    type PointsLabel = PointsLabel;

    fn draw_board(
        &mut self,
        _fields: &[[Option<BlockName>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
    }

    fn draw_falling_block(
        &mut self,
        _points: &[Vector2I],
        _name: Option<BlockName>,
    ) {
    }

    fn draw_level(&mut self, _level: usize) {}

    fn draw_next_blocks(&mut self, _blocks: &[BlockName; BLOCK_QUEUE_SIZE]) {}

    fn render(&self) {}

    fn draw_score(&mut self, _score: usize, _points: &[Points<PointsLabel>]) {}
}
