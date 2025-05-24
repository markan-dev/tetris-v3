use super::color::ColorId;
use super::{MatixDisplay, Shape, Sprite, Ui};
use crate::config::UiConfig;
use crate::core::Vector2I;
use crate::core::game::block::BlockId;
use crate::core::game::score_computer::Points;
use crate::core::utils::translate_vec;

pub struct UiImpl<
    'a,
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> {
    config: &'a UiConfig,
    matrix: Box<dyn MatixDisplay<X, Y>>,
    buffer: [[ColorId; X]; Y],
    falling_block: Sprite,
    ghost_position: Option<Vector2I>,
    modal: Option<Sprite>,
}

impl<
    'a,
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> UiImpl<'a, X, Y, BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
{
    #[must_use]
    pub fn new(
        config: &'a UiConfig,
        matrix: Box<dyn MatixDisplay<X, Y>>,
    ) -> Self {
        Self {
            config,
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

    fn render_board(
        &self,
        fields: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) -> Sprite {
        Sprite::new()
    }

    fn render_block(&self, points: &[Vector2I], id: BlockId) -> Vec<Shape> {
        Vec::new()
    }

    fn render_blocks_queue(
        &self,
        blocks: &[BlockId; BLOCK_QUEUE_SIZE],
    ) -> Sprite {
        Sprite::new()
    }

    fn render_score(&self, score: usize) -> Sprite {
        Sprite::new()
    }

    fn render_level(&self, level: usize) -> Sprite {
        Sprite::new()
    }

    fn render_modal(&self, text: &str) -> Sprite {
        Sprite::new()
    }

    fn points_animation(&mut self, points: &[Points]) {}

    fn remove_lines_animation(&mut self, indices: &[usize]) {}
}

impl<
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
    for UiImpl<'_, X, Y, BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
{
    fn update_board(
        &mut self,
        fields: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
        self.draw(self.render_board(fields));
    }

    fn update_block_points(&mut self, points: &[Vector2I], id: BlockId) {
        self.falling_block.shapes = self.render_block(points, id);
    }

    #[allow(clippy::cast_possible_wrap)]
    #[allow(clippy::cast_possible_truncation)]
    fn update_block_position(
        &mut self,
        position: Vector2I,
        ghost_y_offset: Option<usize>,
    ) {
        self.falling_block.position = self.config.board_position + position;
        self.ghost_position = ghost_y_offset.map(|o| {
            self.config.board_position + position + Vector2I::new(0, o as i32)
        });
    }

    fn update_blocks_queue(&mut self, blocks: &[BlockId; BLOCK_QUEUE_SIZE]) {
        self.draw(self.render_blocks_queue(blocks));
    }

    fn update_score(&mut self, score: usize, points: &[Points]) {
        self.draw(self.render_score(score));
        self.points_animation(points);
    }

    fn update_level(&mut self, level: usize) {
        self.draw(self.render_level(level));
    }

    fn remove_lines(&mut self, indices: &[usize]) {
        self.remove_lines_animation(indices);
    }

    fn play(&mut self) {
        self.modal = None;
    }

    fn pause(&mut self) {
        self.modal = Some(self.render_modal("PAUSED"));
    }

    fn resume(&mut self) {
        self.modal = None;
    }

    fn game_over(&mut self) {
        self.modal = Some(self.render_modal("GAME OVER"));
    }

    fn refresh(&mut self) {
        let mut full_image = self.buffer.clone();
        self.matrix.draw(&full_image);
    }
}
