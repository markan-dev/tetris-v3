use crate::tetris::{BlockName, Ui, Vector2I};

pub struct UiMock {}

impl UiMock {
    pub fn new() -> Self {
        UiMock {}
    }
}

impl<const X: usize, const Y: usize> Ui<X, Y> for UiMock {
    fn draw_board(&mut self, board: &[[Option<BlockName>; X]; Y]) {}

    fn draw_falling_block(
        &mut self,
        points: &[Vector2I],
        name: Option<BlockName>,
    ) {
    }

    fn render(&self) {}
}
