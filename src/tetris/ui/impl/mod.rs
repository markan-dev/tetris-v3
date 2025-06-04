use std::mem::{swap, take};

use super::Ui;
use super::color::ColorId;
use super::matrix::MatixDisplay;
use super::renderer::SpriteRenderer;
use crate::core::block::BlockId;
use crate::core::game::components::score_computer::Points;
use crate::core::utils::Translate;
use crate::core::{Vec2I, Vec2U};
use crate::ui::UiBlock;
use crate::ui::components::UiComponents;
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
    cp: UiComponents<BLOCK_QUEUE_SIZE, SCORE_TEXT_LENGTH, LEVEL_TEXT_LENGTH>,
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
            cp: UiComponents::new(),
        };
        ui.draw_bg();
        ui
    }

    #[allow(clippy::cast_possible_truncation)]
    fn draw_bg(&mut self) {
        self.cp.bg = self.renderer.render_bg(Vec2U::new(X as u32, Y as u32));
        self.draw_many(self.cp.bg.clone());
    }

    fn draw_all(&mut self) {
        self.draw_many(self.cp.bg.clone());
        self.draw(self.cp.hold_block.clone());
        self.draw_many(self.cp.level.clone());
        self.draw_many(self.cp.board.clone());
        self.draw_falling_block();
        self.draw_many(self.cp.blocks_queue.clone());
        self.draw_many(self.cp.score.clone());
    }

    fn position_is_valid(position: Vec2U) -> bool {
        (0..X).contains(&(position.x as usize))
            && (0..Y).contains(&(position.y as usize))
    }

    #[allow(clippy::cast_sign_loss)]
    fn draw(&mut self, sprite: Sprite) {
        for pixel in sprite.pixels {
            let pos = Vec2U::from(pixel);
            if Self::position_is_valid(pos) {
                self.buffer[pos.y as usize][pos.x as usize] = sprite.color_id;
            }
        }
    }

    #[allow(clippy::cast_sign_loss)]
    fn cover(&mut self, sprite: Sprite) {
        self.draw(self.renderer.covering_sprite(sprite));
    }

    fn draw_many(&mut self, sprites: impl IntoIterator<Item = Sprite>) {
        for sprite in sprites {
            self.draw(sprite);
        }
    }

    fn cover_many(&mut self, sprites: impl IntoIterator<Item = Sprite>) {
        for sprite in sprites {
            self.cover(sprite);
        }
    }

    fn points_animation(&mut self, points: &[Points]) {}

    fn remove_lines_animation(&mut self, indices: &[usize]) {}

    fn cover_falling_block(&mut self) {
        let previous_falling_block = take(&mut self.cp.falling_block);
        self.cover(previous_falling_block);
        let previous_ghost_block = take(&mut self.cp.ghost_block);
        _ = previous_ghost_block.map(|b| self.cover(b));
    }

    fn draw_falling_block(&mut self) {
        self.draw(self.cp.falling_block.clone());
        _ = self.cp.ghost_block.clone().map(|b| self.draw(b));
    }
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
    fn hold_block_changed(&mut self, block: UiBlock<BLOCK_SIZE>) {
        let previous = take(&mut self.cp.hold_block);
        self.cover(previous);
        self.cp.hold_block = self.renderer.render_hold_block(block);
        self.draw(self.cp.hold_block.clone());
    }

    fn board_changed(
        &mut self,
        points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
        self.cp.board = self.renderer.render_board(points);
        self.draw_many(self.cp.board.clone());
    }

    #[allow(clippy::cast_possible_wrap)]
    fn falling_block_changed(
        &mut self,
        block: UiBlock<BLOCK_SIZE>,
        ghost_y_offset: Option<u32>,
        cover_previous: bool,
    ) {
        if cover_previous {
            self.cover_falling_block();
        }
        self.cp.ghost_block = ghost_y_offset.map(|o| {
            let ghost_block = block.clone().translated(Vec2I::new(0, o as i32));
            self.renderer.render_ghost_block(ghost_block)
        });
        self.cp.falling_block = self.renderer.render_falling_block(block);
        self.draw_falling_block();
    }

    fn blocks_queue_changed(
        &mut self,
        blocks: [UiBlock<BLOCK_SIZE>; BLOCK_QUEUE_SIZE],
    ) {
        let previous = take_sprites(&mut self.cp.blocks_queue);
        self.cover_many(previous);
        self.cp.blocks_queue = self.renderer.render_blocks_queue(blocks);
        self.draw_many(self.cp.blocks_queue.clone());
    }

    fn score_changed(&mut self, score: u32, points: &[Points]) {
        let previous = take_sprites(&mut self.cp.score);
        self.cover_many(previous);
        self.cp.score = self.renderer.render_score(score);
        self.draw_many(self.cp.score.clone());
        self.points_animation(points);
    }

    fn level_changed(&mut self, level: u32) {
        let previous = take_sprites(&mut self.cp.level);
        self.cover_many(previous);
        self.cp.level = self.renderer.render_level(level);
        self.draw_many(self.cp.score.clone());
    }

    fn lines_removed(&mut self, indices: &[usize]) {
        self.remove_lines_animation(indices);
    }

    fn play_pressed(&mut self) {}

    fn pause_pressed(&mut self) {
        let modal = self.renderer.render_modal("PAUSED");
        self.draw(modal);
    }

    fn resume_pressed(&mut self) {
        self.draw_all();
    }

    fn game_over(&mut self) {
        let modal = self.renderer.render_modal("GAME OVER");
        self.draw(modal);
    }

    fn refresh(&mut self) {
        self.matrix.draw(&self.buffer);
    }
}

fn take_sprites<const N: usize>(sprites: &mut [Sprite; N]) -> [Sprite; N] {
    let mut default = [(); N].map(|()| Sprite::default());
    swap(sprites, &mut default);
    default
}
