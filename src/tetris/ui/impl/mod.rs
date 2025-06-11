use std::mem;
use std::time::Duration;

use super::Ui;
use crate::core::Vec2I;
use crate::core::block::BlockId;
use crate::core::game::components::score_computer::Points;
use crate::core::tick_timer::TickTimer;
use crate::core::utils::Translate;
use crate::ui::components::matrix::MatrixDisplay;
use crate::ui::components::renderer::SpriteRenderer;
use crate::ui::config::UiConfig;
use crate::ui::state::{UiBuffer, UiSprites};
use crate::ui::{ColorId, UiBlock};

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
    matrix: Box<dyn MatrixDisplay<X, Y>>,
    renderer: Box<
        dyn SpriteRenderer<
                BOARD_WIDTH,
                BOARD_HEIGHT,
                BLOCK_SIZE,
                BORDERS,
                BLOCK_QUEUE_SIZE,
            >,
    >,
    buffer: UiBuffer<X, Y>,
    sp: UiSprites,
    animation_tick_timer: TickTimer,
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
        matrix: Box<dyn MatrixDisplay<X, Y>>,
        renderer: Box<
            dyn SpriteRenderer<
                    BOARD_WIDTH,
                    BOARD_HEIGHT,
                    BLOCK_SIZE,
                    BORDERS,
                    BLOCK_QUEUE_SIZE,
                >,
        >,
        bg_color: ColorId,
    ) -> Self {
        let mut ui = Self {
            config,
            matrix,
            renderer,
            buffer: UiBuffer::new(bg_color),
            sp: UiSprites::new(),
            animation_tick_timer: TickTimer::new(
                config.animations.frame_duration,
            ),
        };
        ui.draw_bg();
        ui
    }

    #[allow(clippy::cast_possible_truncation)]
    fn draw_bg(&mut self) {
        self.buffer.clear();
        self.sp.bg = self.renderer.render_bg();
        self.buffer.draw_many(self.sp.bg.clone());
    }

    fn cover_falling_block(&mut self) {
        self.buffer.cover(mem::take(&mut self.sp.falling_block));
        if let Some(sprite) = mem::take(&mut self.sp.ghost_block) {
            self.buffer.cover(sprite);
        }
    }

    fn draw_falling_block(&mut self) {
        if !self.lines_animation() {
            self.buffer.draw(self.sp.falling_block.clone());
            if let Some(sprite) = self.sp.ghost_block.clone() {
                self.buffer.draw(sprite);
            }
        }
    }

    fn draw_board(&mut self) {
        if !self.lines_animation() {
            self.buffer.draw_many(self.sp.board.clone());
        }
    }

    fn draw_all(&mut self) {
        self.draw_bg();
        self.buffer.draw(self.sp.hold_block.clone());
        self.buffer.draw(self.sp.level.clone());
        self.draw_board();
        self.draw_falling_block();
        self.buffer.draw_many(self.sp.blocks_queue.clone());
        self.buffer.draw(self.sp.score.clone());
    }

    const fn frame_exists(&self) -> bool {
        !(self.sp.animation_frames.is_empty()
            && self.sp.lines_animation_frames.is_empty())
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
        self.buffer.cover(previous);
        self.sp.hold_block = self.renderer.render_hold_block(block);
        self.buffer.draw(self.sp.hold_block.clone());
    }

    fn board_changed(
        &mut self,
        points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
        self.sp.board = self.renderer.render_board(points);
        self.draw_board();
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
            self.renderer.render_ghost_block(
                block.clone().translated(Vec2I::new(0, o as i32)),
            )
        });
        self.sp.falling_block = self.renderer.render_falling_block(block);
        self.draw_falling_block();
    }

    fn blocks_queue_changed(
        &mut self,
        blocks: [UiBlock<BLOCK_SIZE>; BLOCK_QUEUE_SIZE],
    ) {
        self.buffer.cover_many(mem::take(&mut self.sp.blocks_queue));
        self.sp.blocks_queue = self.renderer.render_blocks_queue(blocks);
        self.buffer.draw_many(self.sp.blocks_queue.clone());
    }

    fn score_changed(&mut self, score: u32, _points: &[Points]) {
        self.buffer.cover(mem::take(&mut self.sp.score));
        self.sp.score = self.renderer.render_score(score);
        self.buffer.draw(self.sp.score.clone());
    }

    fn level_changed(&mut self, level: u32) {
        self.buffer.cover(mem::take(&mut self.sp.level));
        self.sp.level = self.renderer.render_level(level);
        self.buffer.draw(self.sp.level.clone());
    }

    fn lines_removed(&mut self, indices: &[usize]) {
        if self.config.animations.enabled {
            let frames = self.renderer.render_lines_animation_frames(indices);
            self.sp.lines_animation_frames.extend(frames);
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
            self.matrix.draw(&buffer);
        }
    }

    fn animation_frame(&mut self, delta: Duration) {
        let frame_existed = self.frame_exists();
        for _ in 0..self.animation_tick_timer.tick_count(delta) {
            if let Some(frame) = self.sp.animation_frames.pop() {
                self.buffer.draw(frame);
            }
            if let Some(frame) = self.sp.lines_animation_frames.pop() {
                self.buffer.draw(frame);
            }
        }
        if frame_existed && !self.frame_exists() {
            self.draw_all();
        }
    }

    fn lines_animation(&self) -> bool {
        !self.sp.lines_animation_frames.is_empty()
    }
}
