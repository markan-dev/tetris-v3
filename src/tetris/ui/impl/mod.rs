use super::color::ColorId;
use super::{MatixDisplay, Shape, Sprite, Ui};
use crate::config::UiConfig;
use crate::core::Vec2I;
use crate::core::game::block::BlockId;
use crate::core::game::score_computer::Points;
use crate::core::utils::Translate;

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
    ghost_position: Option<Vec2I>,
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
    fn position_is_valid(position: Vec2I) -> bool {
        (0..X).contains(&(position.x as usize))
            && (0..Y).contains(&(position.y as usize))
    }

    #[allow(clippy::cast_sign_loss)]
    fn draw(buffer: &mut [[ColorId; X]; Y], sprite: Sprite) {
        for shape in sprite.shapes {
            for pixel in shape.pixels.translated(sprite.position) {
                if Self::position_is_valid(pixel) {
                    buffer[pixel.y as usize][pixel.x as usize] = shape.color;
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

    fn render_block(&self, points: &[Vec2I], id: BlockId) -> Vec<Shape> {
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
        let sprite = self.render_board(fields);
        Self::draw(&mut self.buffer, sprite);
    }

    fn update_block_points(&mut self, points: &[Vec2I], id: BlockId) {
        self.falling_block.shapes = self.render_block(points, id);
    }

    #[allow(clippy::cast_possible_wrap)]
    #[allow(clippy::cast_possible_truncation)]
    fn update_block_position(
        &mut self,
        position: Vec2I,
        ghost_y_offset: Option<usize>,
    ) {
        self.falling_block.position = self.config.board_position
            + position.scaled(Vec2I::from(self.config.block_size as i32));
        self.ghost_position = ghost_y_offset.map(|o| {
            self.falling_block.position
                + Vec2I::new(0, (self.config.block_size * o) as i32)
        });
    }

    fn update_blocks_queue(&mut self, blocks: &[BlockId; BLOCK_QUEUE_SIZE]) {
        let sprite = self.render_blocks_queue(blocks);
        Self::draw(&mut self.buffer, sprite);
    }

    fn update_score(&mut self, score: usize, points: &[Points]) {
        let sprite = self.render_score(score);
        Self::draw(&mut self.buffer, sprite);
        self.points_animation(points);
    }

    fn update_level(&mut self, level: usize) {
        let sprite = self.render_level(level);
        Self::draw(&mut self.buffer, sprite);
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
        let mut buffer = self.buffer;
        Self::draw(&mut buffer, self.falling_block.clone());
        if let Some(position) = self.ghost_position {
            let shapes = self.falling_block.shapes.clone();
            Self::draw(&mut buffer, Sprite { position, shapes });
        }
        if let Some(modal) = self.modal.clone() {
            Self::draw(&mut buffer, modal);
        }
        self.matrix.draw(&buffer);
    }
}
