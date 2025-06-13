use std::time::Duration;

use super::Ui;
use crate::core::Vec2I;
use crate::core::block::BlockId;
use crate::core::game::components::score_computer::Points;
use crate::core::utils::Translate;
use crate::ui::components::UiComponents;
use crate::ui::components::renderer::Sprite;
use crate::ui::options::UiOptions;
use crate::ui::state::{UiBuffer, UiState};
use crate::ui::{ColorId, UiBlock};

pub struct UiImpl<
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BORDERS: usize,
    const BLOCK_QUEUE_SIZE: usize,
> {
    cp: UiComponents<
        X,
        Y,
        BOARD_WIDTH,
        BOARD_HEIGHT,
        BLOCK_SIZE,
        BORDERS,
        BLOCK_QUEUE_SIZE,
    >,
    state: UiState<X, Y>,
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
        options: &'a UiOptions,
        cp: UiComponents<
            X,
            Y,
            BOARD_WIDTH,
            BOARD_HEIGHT,
            BLOCK_SIZE,
            BORDERS,
            BLOCK_QUEUE_SIZE,
        >,
        bg_color: ColorId,
    ) -> Self {
        let bg_sprites = cp.renderer.render_bg();
        Self {
            cp,
            state: UiState::new(options, bg_sprites, bg_color),
        }
    }

    fn cover_falling_block(&mut self) {
        if !self.lines_animation() {
            self.state.buffer.cover(&self.state.sprites.falling_block);
            if let Some(sprite) = &self.state.sprites.ghost_block {
                self.state.buffer.cover(sprite);
            }
        }
    }

    fn draw_falling_block(&mut self) {
        if !self.lines_animation() {
            self.state.buffer.draw(&self.state.sprites.falling_block);
            if let Some(sprite) = &self.state.sprites.ghost_block {
                self.state.buffer.draw(sprite);
            }
        }
    }

    fn draw_board(&mut self) {
        if !self.lines_animation() {
            self.state.buffer.draw_many(&self.state.sprites.board);
        }
    }

    fn redraw(buff: &mut UiBuffer<X, Y>, stored: &mut Sprite, new: Sprite) {
        buff.cover(stored);
        *stored = new;
        buff.draw(stored);
    }

    fn redraw_many(
        buff: &mut UiBuffer<X, Y>,
        stored: &mut Vec<Sprite>,
        new: Vec<Sprite>,
    ) {
        buff.cover_many(stored);
        *stored = new;
        buff.draw_many(stored);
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
        Self::redraw(
            &mut self.state.buffer,
            &mut self.state.sprites.hold_block,
            self.cp.renderer.render_hold_block(block),
        );
    }

    fn board_changed(
        &mut self,
        points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
        self.state.sprites.board = self.cp.renderer.render_board(points);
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
        self.state.sprites.ghost_block = ghost_y_offset.map(|o| {
            self.cp.renderer.render_ghost_block(
                block.clone().translated(Vec2I::new(0, i16::from(o))),
            )
        });
        self.state.sprites.falling_block =
            self.cp.renderer.render_falling_block(block);
        self.draw_falling_block();
    }

    fn blocks_queue_changed(
        &mut self,
        blocks: [UiBlock<BLOCK_SIZE>; BLOCK_QUEUE_SIZE],
    ) {
        Self::redraw_many(
            &mut self.state.buffer,
            &mut self.state.sprites.blocks_queue,
            self.cp.renderer.render_blocks_queue(blocks),
        );
    }

    fn score_changed(&mut self, score: u64, points: &[Points]) {
        Self::redraw(
            &mut self.state.buffer,
            &mut self.state.sprites.score,
            self.cp.renderer.render_score(score),
        );
        if let Some(animation) = &mut self.state.animations.points {
            animation.frames.extend(
                self.cp.renderer.render_points_animation_frames(points),
            );
        }
    }

    fn level_changed(&mut self, level: u64) {
        Self::redraw(
            &mut self.state.buffer,
            &mut self.state.sprites.level,
            self.cp.renderer.render_level(level),
        );
    }

    fn lines_changed(&mut self, indices: &[usize], lines: u64) {
        Self::redraw(
            &mut self.state.buffer,
            &mut self.state.sprites.lines,
            self.cp.renderer.render_lines(lines),
        );
        if !indices.is_empty() {
            if let Some(animation) = &mut self.state.animations.lines {
                animation.frames.extend(
                    self.cp.renderer.render_lines_animation_frames(indices),
                );
            }
        }
    }

    fn show_modal(&mut self, text: &'static str) {
        self.state
            .buffer
            .draw_modal(self.cp.renderer.render_modal(text));
    }

    fn hide_modal(&mut self) {
        self.state.buffer.cover_modal();
    }

    fn process(&mut self, _delta: Duration) {
        if let Some(buffer) = self.state.buffer.buffer() {
            self.cp.display.draw(&buffer);
        }
    }

    fn animation_frame(&mut self, delta: Duration) {
        if let Some(animation) = self.state.animations.lines.as_mut() {
            let animation_played = !animation.frames.is_empty();
            for _ in 0..animation.timer.tick_count(delta) {
                if let Some(frame) = animation.frames.pop() {
                    self.state.buffer.draw(&frame);
                }
            }

            if animation_played && !self.lines_animation() {
                self.state.buffer.draw(&self.state.sprites.level);
                self.draw_board();
                self.draw_falling_block();
                self.state
                    .buffer
                    .draw_many(&self.state.sprites.blocks_queue);
            }
        }
    }

    fn lines_animation(&self) -> bool {
        !self
            .state
            .animations
            .lines
            .as_ref()
            .is_none_or(|a| a.frames.is_empty())
    }
}
