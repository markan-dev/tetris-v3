use super::core::block::name::BlockName;
use super::core::vector2i::Vector2I;

pub mod r#impl;

pub trait Ui<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
>
{
    fn draw_board(
        &mut self,
        board: &[[Option<BlockName>; BOARD_WIDTH]; BOARD_HEIGHT],
    );
    fn draw_falling_block(
        &mut self,
        points: &[Vector2I],
        name: Option<BlockName>,
    );
    fn draw_level(&mut self, level: usize);
    fn draw_next_blocks(&mut self, blocks: &[BlockName; BLOCK_QUEUE_SIZE]);
    fn render(&self);
}
