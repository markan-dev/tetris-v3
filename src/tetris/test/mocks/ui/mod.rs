use crate::tetris::{BlockName, Ui, Vector2I};

pub struct UiMock {}

impl UiMock {
    pub fn new() -> Self {
        UiMock {}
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

    fn draw_level(&mut self, level: usize) {}

    fn draw_next_blocks(&mut self, _blocks: &[BlockName; BLOCK_QUEUE_SIZE]) {}

    fn render(&self) {}
}
