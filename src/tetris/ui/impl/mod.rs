use super::color::ColorId;
use super::{Sprite, Ui, UiMatrix};
use crate::core::Vector2I;
use crate::core::game::block::BlockId;
use crate::core::game::score_computer::Points;
use crate::core::utils::translate_vec;

pub struct MatrixUiImpl<
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> {
    matrix: Box<dyn UiMatrix<X, Y>>,
    buffer: [[ColorId; X]; Y],
    falling_block: Sprite,
    ghost_position: Option<Vector2I>,
    modal: Option<Sprite>,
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
            falling_block: Sprite::new(),
            ghost_position: None,
            modal: None,
        }
    }

    #[allow(clippy::cast_sign_loss)]
    fn position_is_valid(position: Vector2I) -> bool {
        (0..X).contains(&(position.x as usize))
            && (0..Y).contains(&(position.y as usize))
    }

    #[allow(clippy::cast_sign_loss)]
    fn draw(&mut self, sprite: Sprite) {
        for shape in sprite.shapes {
            for pixel in translate_vec(shape.pixels, sprite.position) {
                if Self::position_is_valid(pixel) {
                    self.buffer[pixel.y as usize][pixel.x as usize] =
                        shape.color;
                }
            }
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

    fn play(&mut self) {}

    fn pause(&mut self) {}

    fn resume(&mut self) {}

    fn game_over(&mut self) {}

    fn refresh(&mut self) {
        self.matrix.draw(&self.buffer);
    }
}
