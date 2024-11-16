pub(crate) use r#impl::*;

use super::{BlockName, Vector2I};

mod r#impl;

pub trait Ui<const X: usize, const Y: usize> {
    fn draw_board(&mut self, board: &[[Option<BlockName>; X]; Y]);
    fn draw_falling_block(
        &mut self,
        points: &[Vector2I],
        name: Option<BlockName>,
    );
    fn render(&self);
}
