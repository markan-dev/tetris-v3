use crate::tetris::core::block::name::BlockName;
use crate::tetris::core::vector2i::Vector2I;
use crate::tetris::ui::Ui;

pub struct UiMock {}

impl UiMock {
    pub fn new() -> Self {
        Self {}
    }
}

impl<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE> for UiMock
{
    fn draw_board(
        &mut self,
        _board: &[[Option<BlockName>; BOARD_WIDTH]; BOARD_HEIGHT],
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
}
