use super::Ui;
use super::color::ColorId;
use super::matrix::MatixDisplay;
use super::sprite::{ColoredSprite, SpriteRenderer};
use crate::core::block::BlockId;
use crate::core::game::components::score_computer::Points;
use crate::core::{Vec2I, Vec2U};
use crate::ui::sprite::Sprite;

pub struct UiImpl<
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BORDERS: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const SCORE_TEXT_LENGTH: usize,
    const LEVEL_TEXT_LENGTH: usize,
> {
    matrix: Box<dyn MatixDisplay<X, Y>>,
    renderer: Box<
        dyn SpriteRenderer<
                BOARD_WIDTH,
                BOARD_HEIGHT,
                BLOCK_SIZE,
                BORDERS,
                BLOCK_QUEUE_SIZE,
                SCORE_TEXT_LENGTH,
                LEVEL_TEXT_LENGTH,
            >,
    >,
    buffer: [[ColorId; X]; Y],
    falling_block: ColoredSprite,
    ghost_block_position: Option<Vec2I>,
    modal: Option<ColoredSprite>,
}

impl<
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BORDERS: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const SCORE_TEXT_LENGTH: usize,
    const LEVEL_TEXT_LENGTH: usize,
>
    UiImpl<
        X,
        Y,
        BOARD_WIDTH,
        BOARD_HEIGHT,
        BLOCK_SIZE,
        BORDERS,
        BLOCK_QUEUE_SIZE,
        SCORE_TEXT_LENGTH,
        LEVEL_TEXT_LENGTH,
    >
{
    #[must_use]
    pub fn new(
        matrix: Box<dyn MatixDisplay<X, Y>>,
        renderer: Box<
            dyn SpriteRenderer<
                    BOARD_WIDTH,
                    BOARD_HEIGHT,
                    BLOCK_SIZE,
                    BORDERS,
                    BLOCK_QUEUE_SIZE,
                    SCORE_TEXT_LENGTH,
                    LEVEL_TEXT_LENGTH,
                >,
        >,
    ) -> Self {
        let mut ui = Self {
            matrix,
            renderer,
            buffer: [[ColorId::BLACK; X]; Y],
            falling_block: ColoredSprite::default(),
            ghost_block_position: None,
            modal: None,
        };
        ui.draw_background();
        ui
    }

    #[allow(clippy::cast_possible_truncation)]
    fn draw_background(&mut self) {
        Self::draw(
            &mut self.buffer,
            self.renderer
                .render_background(Vec2U::new(X as u32, Y as u32)),
        );
        for sprite in self.renderer.render_border() {
            Self::draw(&mut self.buffer, sprite);
        }
    }

    fn position_is_valid(position: Vec2U) -> bool {
        (0..X).contains(&(position.x as usize))
            && (0..Y).contains(&(position.y as usize))
    }

    #[allow(clippy::cast_sign_loss)]
    fn draw(buffer: &mut [[ColorId; X]; Y], colored: ColoredSprite) {
        let color_id = colored.color_id;
        for pixel in colored.sprite.pixels() {
            let pos = Vec2U::from(pixel);
            if Self::position_is_valid(pos) {
                buffer[pos.y as usize][pos.x as usize] = color_id;
            }
        }
    }

    fn points_animation(&mut self, points: &[Points]) {}

    fn remove_lines_animation(&mut self, indices: &[usize]) {}
}

impl<
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BORDERS: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const SCORE_TEXT_LENGTH: usize,
    const LEVEL_TEXT_LENGTH: usize,
> Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_SIZE, BLOCK_QUEUE_SIZE>
    for UiImpl<
        X,
        Y,
        BOARD_WIDTH,
        BOARD_HEIGHT,
        BLOCK_SIZE,
        BORDERS,
        BLOCK_QUEUE_SIZE,
        SCORE_TEXT_LENGTH,
        LEVEL_TEXT_LENGTH,
    >
{
    fn hold_block_changed(&mut self, points: &[Vec2I], id: BlockId) {
        let sprite = self.renderer.render_hold_block(points, id);
        Self::draw(&mut self.buffer, sprite);
    }

    fn board_points_changed(
        &mut self,
        points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
        for sprite in self.renderer.render_board(points) {
            Self::draw(&mut self.buffer, sprite);
        }
    }

    fn block_points_changed(&mut self, points: &[Vec2I], id: BlockId) {
        let position = self.falling_block.sprite.position;
        self.falling_block =
            self.renderer.render_falling_block(points, id, position);
    }

    #[allow(clippy::cast_possible_wrap)]
    #[allow(clippy::cast_possible_truncation)]
    fn block_position_changed(
        &mut self,
        position: Vec2I,
        ghost_y_offset: Option<u32>,
    ) {
        self.falling_block.sprite.position =
            self.renderer.board_cube_position(position);
        self.ghost_block_position = ghost_y_offset.map(|o| {
            self.renderer
                .board_cube_position(position + Vec2I::new(0, o as i32))
        });
    }

    fn blocks_queue_changed(
        &mut self,
        blocks: [[Vec2I; BLOCK_SIZE]; BLOCK_QUEUE_SIZE],
    ) {
        for sprite in self.renderer.render_blocks_queue(blocks) {
            Self::draw(&mut self.buffer, sprite);
        }
    }

    fn score_changed(&mut self, score: u32, points: &[Points]) {
        for sprite in self.renderer.render_score(score) {
            Self::draw(&mut self.buffer, sprite);
        }
        self.points_animation(points);
    }

    fn level_changed(&mut self, level: u32) {
        for sprite in self.renderer.render_level(level) {
            Self::draw(&mut self.buffer, sprite);
        }
    }

    fn lines_removed(&mut self, indices: &[usize]) {
        self.remove_lines_animation(indices);
    }

    fn play_pressed(&mut self) {
        self.modal = None;
    }

    fn pause_pressed(&mut self) {
        self.modal = Some(self.renderer.render_modal("PAUSED"));
    }

    fn resume_pressed(&mut self) {
        self.modal = None;
    }

    fn game_over(&mut self) {
        self.modal = Some(self.renderer.render_modal("GAME OVER"));
    }

    fn refresh(&mut self) {
        let mut buffer = self.buffer;
        Self::draw(&mut buffer, self.falling_block.clone());
        if let Some(position) = self.ghost_block_position {
            let ghost_block = ColoredSprite::new(
                self.falling_block.color_id,
                Sprite::new(position, self.falling_block.sprite.bitmap.clone()),
            );
            Self::draw(&mut buffer, ghost_block);
        }
        if let Some(modal) = self.modal.clone() {
            Self::draw(&mut buffer, modal);
        }
        self.matrix.draw(&buffer);
    }
}
