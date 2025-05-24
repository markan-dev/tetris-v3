use super::color::ColorId;
use super::{Sprite, Ui, UiMatrix, UiSprites};
use crate::core::Vector2I;
use crate::core::game::block::BlockId;
use crate::core::game::score_computer::Points;

pub struct MatrixUiImpl<
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> {
    matrix: Box<dyn UiMatrix<X, Y>>,
    buffer: [[ColorId; X]; Y],
    sprites: UiSprites,
}

impl<
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> MatrixUiImpl<X, Y, BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
{
    #[must_use]
    pub fn new(matrix: Box<dyn UiMatrix<X, Y>>) -> Self {
        Self {
            matrix,
            buffer: [[ColorId::BLACK; X]; Y],
            sprites: UiSprites {
                board: Sprite::new(None),
                block: Sprite::new(None),
                ghost: Sprite::new(None),
                blocks_queue: Sprite::new(None),
                level: Sprite::new(None),
                score: Sprite::new(None),
            },
        }
    }
}

impl<
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
    for MatrixUiImpl<X, Y, BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
{
    fn update_board(
        &mut self,
        fields: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
    }

    fn update_block_points(&mut self, points: &[Vector2I], id: BlockId) {}

    fn update_block_position(
        &mut self,
        position: Vector2I,
        ghost_y_offset: Option<usize>,
    ) {
    }

    fn update_blocks_queue(&mut self, blocks: &[BlockId; BLOCK_QUEUE_SIZE]) {}

    fn update_score(&mut self, score: usize, points: &[Points]) {}

    fn update_level(&mut self, level: usize) {}

    fn remove_lines(&mut self, indices: &[usize]) {}

    fn refresh(&mut self) {
        self.matrix.draw(&self.buffer);
    }
}
