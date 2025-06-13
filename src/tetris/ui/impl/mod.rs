use std::time::Duration;

use super::Ui;
use crate::constants::{
    BLOCK_QUEUE_SIZE, BLOCK_SIZE, BOARD_HEIGHT, BOARD_WIDTH, MATRIX_HEIGHT,
    MATRIX_WIDTH,
};
use crate::core::Vec2I;
use crate::core::block::BlockId;
use crate::core::game::components::score_computer::Points;
use crate::core::utils::Translate;
use crate::ui::components::matrix::MatrixDisplay;
use crate::ui::components::renderer::{Sprite, SpriteRenderer};
use crate::ui::options::UiOptions;
use crate::ui::state::{UiAnimations, UiBuffer, UiSprites};
use crate::ui::{ColorId, UiBlock};

pub struct UiImpl {
    display: Box<dyn MatrixDisplay<MATRIX_WIDTH, MATRIX_HEIGHT>>,
    renderer: Box<dyn SpriteRenderer>,
    buffer: UiBuffer<MATRIX_WIDTH, MATRIX_HEIGHT>,
    sprites: UiSprites,
    animations: UiAnimations,
}

impl UiImpl {
    #[must_use]
    pub fn new(
        options: &UiOptions,
        display: Box<dyn MatrixDisplay<MATRIX_WIDTH, MATRIX_HEIGHT>>,
        renderer: Box<dyn SpriteRenderer>,
        bg_color: ColorId,
    ) -> Self {
        let bg_sprites = renderer.render_bg();
        let sprites = UiSprites::new(bg_sprites);
        let mut buffer = UiBuffer::new(bg_color);
        buffer.draw_many(&sprites.bg);
        Self {
            display,
            renderer,
            buffer,
            sprites,
            animations: UiAnimations::new(options),
        }
    }

    fn cover_falling_block(&mut self) {
        if !self.lines_animation() {
            self.buffer.cover(&self.sprites.falling_block);
            if let Some(sprite) = &self.sprites.ghost_block {
                self.buffer.cover(sprite);
            }
        }
    }

    fn draw_falling_block(&mut self) {
        if !self.lines_animation() {
            self.buffer.draw(&self.sprites.falling_block);
            if let Some(sprite) = &self.sprites.ghost_block {
                self.buffer.draw(sprite);
            }
        }
    }

    fn draw_board(&mut self) {
        if !self.lines_animation() {
            self.buffer.draw_many(&self.sprites.board);
        }
    }

    fn redraw(
        buff: &mut UiBuffer<MATRIX_WIDTH, MATRIX_HEIGHT>,
        stored: &mut Sprite,
        new: Sprite,
    ) {
        buff.cover(stored);
        *stored = new;
        buff.draw(stored);
    }

    fn redraw_many(
        buff: &mut UiBuffer<MATRIX_WIDTH, MATRIX_HEIGHT>,
        stored: &mut Vec<Sprite>,
        new: Vec<Sprite>,
    ) {
        buff.cover_many(stored);
        *stored = new;
        buff.draw_many(stored);
    }
}

impl Ui for UiImpl {
    fn hold_block_changed(&mut self, block: UiBlock<BLOCK_SIZE>) {
        Self::redraw(
            &mut self.buffer,
            &mut self.sprites.hold_block,
            self.renderer.render_hold_block(block),
        );
    }

    fn board_changed(
        &mut self,
        points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
        self.sprites.board = self.renderer.render_board(points);
        self.draw_board();
    }

    #[allow(clippy::cast_possible_wrap)]
    fn falling_block_changed(
        &mut self,
        block: UiBlock<BLOCK_SIZE>,
        ghost_y_offset: Option<u8>,
        cover_previous: bool,
    ) {
        if cover_previous {
            self.cover_falling_block();
        }
        self.sprites.ghost_block = ghost_y_offset.map(|o| {
            self.renderer.render_ghost_block(
                block.clone().translated(Vec2I::new(0, i16::from(o))),
            )
        });
        self.sprites.falling_block = self.renderer.render_falling_block(block);
        self.draw_falling_block();
    }

    fn blocks_queue_changed(
        &mut self,
        blocks: [UiBlock<BLOCK_SIZE>; BLOCK_QUEUE_SIZE],
    ) {
        Self::redraw_many(
            &mut self.buffer,
            &mut self.sprites.blocks_queue,
            self.renderer.render_blocks_queue(blocks),
        );
    }

    fn score_changed(&mut self, score: u64, points: &[Points]) {
        Self::redraw(
            &mut self.buffer,
            &mut self.sprites.score,
            self.renderer.render_score(score),
        );
        if let Some(animation) = &mut self.animations.points {
            animation
                .frames
                .extend(self.renderer.render_points_animation_frames(points));
        }
    }

    fn level_changed(&mut self, level: u64) {
        Self::redraw(
            &mut self.buffer,
            &mut self.sprites.level,
            self.renderer.render_level(level),
        );
    }

    fn lines_changed(&mut self, indices: &[usize], lines: u64) {
        Self::redraw(
            &mut self.buffer,
            &mut self.sprites.lines,
            self.renderer.render_lines(lines),
        );
        if !indices.is_empty() {
            if let Some(animation) = &mut self.animations.lines {
                animation.frames.extend(
                    self.renderer.render_lines_animation_frames(indices),
                );
            }
        }
    }

    fn show_modal(&mut self, text: &'static str) {
        self.buffer.draw_modal(self.renderer.render_modal(text));
    }

    fn hide_modal(&mut self) {
        self.buffer.cover_modal();
    }

    fn process(&mut self, _delta: Duration) {
        if let Some(buffer) = self.buffer.buffer() {
            self.display.draw(&buffer);
        }
    }

    fn animation_frame(&mut self, delta: Duration) {
        if let Some(animation) = self.animations.lines.as_mut() {
            let animation_played = !animation.frames.is_empty();
            for _ in 0..animation.timer.tick_count(delta) {
                if let Some(frame) = animation.frames.pop() {
                    self.buffer.draw(&frame);
                }
            }

            if animation_played && !self.lines_animation() {
                self.buffer.draw(&self.sprites.level);
                self.draw_board();
                self.draw_falling_block();
                self.buffer.draw_many(&self.sprites.blocks_queue);
            }
        }
    }

    fn lines_animation(&self) -> bool {
        !self
            .animations
            .lines
            .as_ref()
            .is_none_or(|a| a.frames.is_empty())
    }
}
