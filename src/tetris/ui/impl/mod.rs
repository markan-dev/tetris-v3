use std::mem;
use std::time::Duration;

use super::Ui;
use super::color::ColorId;
use super::matrix::MatixDisplay;
use super::renderer::SpriteRenderer;
use crate::core::block::BlockId;
use crate::core::game::components::score_computer::Points;
use crate::core::utils::Translate;
use crate::core::{Vec2I, Vec2U};
use crate::ui::config::UiConfig;
use crate::ui::renderer::Sprite;
use crate::ui::{UiBlock, UiSprites};

pub struct UiImpl<
    'a,
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BORDERS: usize,
    const BLOCK_QUEUE_SIZE: usize,
> {
    config: &'a UiConfig,
    matrix: Box<dyn MatixDisplay<X, Y>>,
    renderer: Box<
        dyn SpriteRenderer<
                BOARD_WIDTH,
                BOARD_HEIGHT,
                BLOCK_SIZE,
                BORDERS,
                BLOCK_QUEUE_SIZE,
            >,
    >,
    buffer: [[ColorId; X]; Y],
    sp: UiSprites,
    time_elapsed: Duration,
    changed: bool,
}

impl<
    'a,
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BORDERS: usize,
    const BLOCK_QUEUE_SIZE: usize,
>
    UiImpl<
        'a,
        X,
        Y,
        BOARD_WIDTH,
        BOARD_HEIGHT,
        BLOCK_SIZE,
        BORDERS,
        BLOCK_QUEUE_SIZE,
    >
{
    #[must_use]
    pub fn new(
        config: &'a UiConfig,
        matrix: Box<dyn MatixDisplay<X, Y>>,
        renderer: Box<
            dyn SpriteRenderer<
                    BOARD_WIDTH,
                    BOARD_HEIGHT,
                    BLOCK_SIZE,
                    BORDERS,
                    BLOCK_QUEUE_SIZE,
                >,
        >,
    ) -> Self {
        let mut ui = Self {
            config,
            matrix,
            renderer,
            buffer: [[ColorId::BLACK; X]; Y],
            sp: UiSprites::new(),
            time_elapsed: Duration::ZERO,
            changed: false,
        };
        ui.draw_bg();
        ui
    }

    #[allow(clippy::cast_possible_truncation)]
    fn draw_bg(&mut self) {
        self.sp.bg = self.renderer.render_bg(Vec2U::new(X as u32, Y as u32));
        self.draw_many(self.sp.bg.clone());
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
                self.changed = true;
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

    fn cover_falling_block(&mut self) {
        let previous_falling_block = mem::take(&mut self.sp.falling_block);
        self.cover(previous_falling_block);
        if let Some(sprite) = mem::take(&mut self.sp.ghost_block) {
            self.cover(sprite);
        }
    }

    fn draw_falling_block(&mut self) {
        self.draw(self.sp.falling_block.clone());
        if let Some(sprite) = self.sp.ghost_block.clone() {
            self.draw(sprite);
        }
    }

    fn draw_all(&mut self) {
        self.draw_many(self.sp.bg.clone());
        self.draw(self.sp.hold_block.clone());
        self.draw(self.sp.level.clone());
        self.draw_many(self.sp.board.clone());
        self.draw_falling_block();
        self.draw_many(self.sp.blocks_queue.clone());
        self.draw(self.sp.score.clone());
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
> Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_SIZE, BLOCK_QUEUE_SIZE>
    for UiImpl<
        '_,
        X,
        Y,
        BOARD_WIDTH,
        BOARD_HEIGHT,
        BLOCK_SIZE,
        BORDERS,
        BLOCK_QUEUE_SIZE,
    >
{
    fn hold_block_changed(&mut self, block: UiBlock<BLOCK_SIZE>) {
        let previous = mem::take(&mut self.sp.hold_block);
        self.cover(previous);
        self.sp.hold_block = self.renderer.render_hold_block(block);
        self.draw(self.sp.hold_block.clone());
    }

    fn board_changed(
        &mut self,
        points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
        self.sp.board = self.renderer.render_board(points);
        self.draw_many(self.sp.board.clone());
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
        self.sp.ghost_block = ghost_y_offset.map(|o| {
            let ghost_block = block.clone().translated(Vec2I::new(0, o as i32));
            self.renderer.render_ghost_block(ghost_block)
        });
        self.sp.falling_block = self.renderer.render_falling_block(block);
        self.draw_falling_block();
    }

    fn blocks_queue_changed(
        &mut self,
        blocks: [UiBlock<BLOCK_SIZE>; BLOCK_QUEUE_SIZE],
    ) {
        let previous = mem::take(&mut self.sp.blocks_queue);
        self.cover_many(previous);
        self.sp.blocks_queue = self.renderer.render_blocks_queue(blocks);
        self.draw_many(self.sp.blocks_queue.clone());
    }

    fn score_changed(&mut self, score: u32, _points: &[Points]) {
        let previous = mem::take(&mut self.sp.score);
        self.cover(previous);
        self.sp.score = self.renderer.render_score(score);
        self.draw(self.sp.score.clone());
    }

    fn level_changed(&mut self, level: u32) {
        let previous = mem::take(&mut self.sp.level);
        self.cover(previous);
        self.sp.level = self.renderer.render_level(level);
        self.draw(self.sp.level.clone());
    }

    fn lines_removed(&mut self, indices: &[usize]) {
        let sprites = self.renderer.render_lines_animation_frames(indices);
        self.sp.animation_frames.extend(sprites);
    }

    fn show_modal(&mut self, text: &'static str) {
        let sprites = self.renderer.render_modal(text);
        self.sp.modal = Some(sprites.clone());
        self.draw_many(sprites);
    }

    fn hide_modal(&mut self) {
        self.draw_all();
    }

    fn process(&mut self, _delta: Duration) {
        if self.changed {
            self.matrix.draw(&self.buffer);
            self.changed = false;
        }
    }

    fn animation_frame(&mut self, delta: Duration) {
        self.time_elapsed += delta;
        while self.time_elapsed > self.config.animation_frame_duration {
            self.time_elapsed -= self.config.animation_frame_duration;
            if let Some(animation_frame) = self.sp.animation_frames.pop() {
                self.draw(animation_frame);
                if self.sp.animation_frames.is_empty() {
                    self.draw_all();
                }
                if let Some(modal) = self.sp.modal.clone() {
                    self.draw_many(modal);
                }
            }
        }
    }
}
