use core::time::Duration;
extern crate std;
use std::eprintln;

use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::{BlockId, FallingBlock};
use tetris_core::game::GameStatus;
use tetris_core::ui::{ColorId, Ui};
use tetris_core::{Points, Vec2I, Vec2U};

use crate::bitmap::BlockCubeBitmap;
use crate::config::UiConfig;
use crate::constants::{
    UI_BLOCK_CUBE_SIZE,
    UI_BLOCK_QUEUE_LENGTH,
    UI_BOARD_HEIGHT,
    UI_BOARD_WIDTH,
    UI_DIGIT_GAP,
    UI_DIGIT_HEIGHT,
    UI_DIGIT_WIDTH,
    UI_LEVEL_MAX_LENGTH,
    UI_LINES_ANIMATION_LENGTH,
    UI_LINES_BAR_ANIMATION_LENGTH,
    UI_LINES_BAR_LENGTH,
    UI_MATRIX_HEIGHT,
    UI_MATRIX_WIDTH,
    UI_SCORE_MAX_LENGTH,
    UI_VALUE_LINE_LENGTH,
};
use crate::matrix_display::MatrixDisplay;
use crate::options::UiOptions;
use crate::state::UiState;
use crate::{UiBuffer, UiCache};

pub struct MatrixUiImpl<'a, 'b, const BLOCK_COUNT: usize> {
    config: &'a UiConfig<'a, BLOCK_COUNT>,
    matrix_display: &'b mut dyn MatrixDisplay<UI_MATRIX_WIDTH, UI_MATRIX_HEIGHT>,
    buf: UiBuffer<UI_MATRIX_WIDTH, UI_MATRIX_HEIGHT>,
    cache: UiCache<'a>,
    state: UiState,
}

impl<'a, 'b, const BLOCK_COUNT: usize> MatrixUiImpl<'a, 'b, BLOCK_COUNT> {
    #[must_use]
    pub fn new(
        config: &'a UiConfig<BLOCK_COUNT>,
        options: &UiOptions,
        matrix_display: &'b mut dyn MatrixDisplay<UI_MATRIX_WIDTH, UI_MATRIX_HEIGHT>,
    ) -> Self {
        let mut buffer = UiBuffer::default();
        buffer.draw(&config.bg, Vec2I::ZERO);
        Self {
            config,
            matrix_display,
            buf: buffer,
            cache: UiCache::default(),
            state: UiState::new(&config.animation, options),
        }
    }

    fn board_position(&self, position: Vec2I) -> Vec2I {
        let offset = position.scaled(UI_BLOCK_CUBE_SIZE as i16);
        self.config.positions.board + offset
    }

    fn draw_top_layer(&self, buffer: &mut UiBuffer<64, 64>) {
        if let Some(block) = self.cache.falling_block.clone()
            && !self.lines_animation()
        {
            let bitmap = self.config.blocks.block(block.id, block.rotation);
            let falling_pos = block.position + bitmap.offset;
            buffer.draw(&bitmap.filled, self.board_position(falling_pos));
            if let Some(offset) = block.ghost_y_offset {
                let ghost_pos = falling_pos + Vec2I::new(0, i16::from(offset));
                buffer.draw(&bitmap.outline, self.board_position(ghost_pos));
            }
        }
        if let Some(bitmap) = self.cache.modal {
            buffer.draw(bitmap, self.config.positions.modal);
        }
    }

    fn draw_value<const MAX_LENGTH: usize>(
        &mut self,
        value: u64,
        position: Vec2I,
    ) {
        for (i, digit) in digits::<MAX_LENGTH>(value) {
            self.draw_digit(position, i, digit, MAX_LENGTH);
        }
    }

    fn draw_digit(
        &mut self,
        position: Vec2I,
        i: usize,
        digit: u8,
        max_length: usize,
    ) {
        let bitmap = self.config.digits.get(digit);
        let offset = digit_offset(i, UI_VALUE_LINE_LENGTH, max_length);
        let position = position + offset;
        self.buf.draw(bitmap, position);
        self.state.changed = true;
    }

    fn draw_lines_animation(&mut self, delta: Duration) {
        for x in self.state.animation.lines.frame_indices(delta) {
            for y in &self.cache.line_indices {
                let position = self.config.positions.board
                    + Vec2U::new(x, y * UI_BLOCK_CUBE_SIZE).as_vec2i();
                self.buf.draw(&self.config.animation.frames.lines, position);
            }
            self.state.changed = true;
        }
    }

    fn draw_lines_bar_animation(&mut self, delta: Duration) {
        for y in self.state.animation.lines_bar.frame_indices(delta) {
            if y == 0 {
                self.buf.draw(
                    &self.config.animation.frames.lines_bar_mask,
                    self.config.positions.lines_bar_mask,
                );
            }
            self.buf.draw(
                &self.config.animation.frames.lines_bar_segment,
                self.config.positions.lines_bar - Vec2U::new(0, y).as_vec2i(),
            );
            self.state.changed = true;
        }
    }

    fn draw_score_animation(&mut self, delta: Duration) {
        if let Some(digit) =
            self.state.animation.score.frame_indices(delta).last()
        {
            eprintln!("{digit}");
            let digit = *digit as u8;
            let digit_index = self.cache.score_digit_index;
            self.cache.score_digits[digit_index].0 = digit;
            self.draw_digit(
                self.config.positions.score,
                digit_index,
                digit,
                UI_SCORE_MAX_LENGTH,
            );
        }
    }

    fn draw_lines_bar(&mut self, bar_from: usize, bar_to: usize) {
        for i in bar_from..=bar_to {
            self.buf.draw(
                &self.config.animation.frames.lines_bar_segment,
                self.config.positions.lines_bar - Vec2U::new(0, i).as_vec2i(),
            );
        }
        for i in bar_to + 1..=bar_from {
            self.buf.draw(
                &self.config.animation.frames.lines_bar_segment_mask,
                self.config.positions.lines_bar - Vec2U::new(0, i).as_vec2i(),
            );
        }
        self.state.changed = true;
    }

    const fn start_score_animation(&mut self) {
        let (from, to) = self.cache.score_digits[self.cache.score_digit_index];
        let from = from as usize;
        let to = to as usize;
        self.state.animation.score.start_new(from, to);
    }
}

impl<const BLOCK_COUNT: usize>
    Ui<UI_BOARD_WIDTH, UI_BOARD_HEIGHT, UI_BLOCK_QUEUE_LENGTH>
    for MatrixUiImpl<'_, '_, BLOCK_COUNT>
{
    fn hold_block_changed(&mut self, id: BlockId) {
        let bitmap = self.config.centered_blocks.block(id);
        self.buf.draw(bitmap, self.config.positions.hold_block);
        self.state.changed = true;
    }

    fn board_changed(
        &mut self,
        points: &[[Option<BlockId>; UI_BOARD_WIDTH]; UI_BOARD_HEIGHT],
    ) {
        if self.lines_animation() {
            return;
        }
        for (y, row) in points.iter().enumerate() {
            for (x, point) in row.iter().enumerate() {
                let color_id = point.map_or(ColorId::BLACK, |BlockId(id)| {
                    self.config.block_colors[id]
                });
                let bitmap = BlockCubeBitmap::filled(color_id);
                let position = self.board_position(Vec2U::new(x, y).as_vec2i());
                self.buf.draw(&bitmap, position);
            }
        }
        self.state.changed = true;
    }

    fn falling_block_changed(&mut self, block: FallingBlock) {
        self.cache.falling_block = Some(block);
        self.state.changed = true;
    }

    fn blocks_queue_changed(
        &mut self,
        blocks: &[BlockId; UI_BLOCK_QUEUE_LENGTH],
    ) {
        for (i, id) in blocks.iter().enumerate() {
            let bitmap = self.config.centered_blocks.block(*id);
            let offset = Vec2U::new(0, i * bitmap.content.size.y).as_vec2i();
            let position = self.config.positions.block_queue + offset;
            self.buf.draw(bitmap, position);
        }
        self.state.changed = true;
    }

    fn score_changed(&mut self, score: u64, _points: &[Points]) {
        if self.state.animation_enabled {
            let digits = digits::<UI_SCORE_MAX_LENGTH>(score);
            self.cache.score_digit_index = digits.len() - 1;
            for (i, digit) in digits {
                self.cache.score_digits[i].1 = digit;
            }
            self.start_score_animation();
        } else {
            self.draw_value::<UI_SCORE_MAX_LENGTH>(
                score,
                self.config.positions.score,
            );
        }
    }

    fn level_changed(&mut self, level: u64) {
        self.draw_value::<UI_LEVEL_MAX_LENGTH>(
            level,
            self.config.positions.level,
        );
    }

    fn status_changed(&mut self, status: GameStatus) {
        self.cache.modal = match status {
            GameStatus::Paused => Some(&self.config.modals.paused),
            GameStatus::Ended => Some(&self.config.modals.game_over),
            GameStatus::Initialized => Some(&self.config.modals.start),
            GameStatus::Active => None,
        };
        self.state.changed = true;
    }

    fn lines_changed(
        &mut self,
        lines: u64,
        indices: ArrayVec<usize, UI_BOARD_HEIGHT>,
    ) {
        let bar_from = lines_bar_index(self.cache.lines);
        let bar_to = lines_bar_index(lines);
        if self.state.animation_enabled {
            self.state.animation.lines_bar.start(bar_from, bar_to);
            if !indices.is_empty() {
                self.cache.line_indices = indices;
                let last_index = UI_LINES_ANIMATION_LENGTH - 1;
                self.state.animation.lines.start_new(0, last_index);
            }
        } else {
            self.draw_lines_bar(bar_from, bar_to);
        }
        self.cache.lines = lines;
    }

    fn process(&mut self, _delta: Duration) {
        if self.state.changed {
            let mut buffer = self.buf.clone();
            self.draw_top_layer(&mut buffer);
            self.matrix_display.draw(&buffer.buf);
        }
        self.state.changed = false;
    }

    fn animation_frame(&mut self, delta: Duration) {
        self.draw_lines_animation(delta);
        self.draw_lines_bar_animation(delta);
        self.draw_score_animation(delta);

        if self.cache.score_digit_index > 0
            && !self.state.animation.score.active()
        {
            self.cache.score_digit_index -= 1;
            self.start_score_animation();
        }
    }

    fn lines_animation(&self) -> bool {
        self.state.animation.lines.active()
    }
}

const fn lines_bar_index(lines: u64) -> usize {
    let progress = lines as usize % UI_LINES_BAR_LENGTH;
    progress * UI_LINES_BAR_ANIMATION_LENGTH / UI_LINES_BAR_LENGTH
}

const fn digit_offset(
    index: usize,
    line_length: usize,
    max_length: usize,
) -> Vec2I {
    let rev_index = max_length - 1 - index;
    Vec2U::new(
        rev_index % line_length * (UI_DIGIT_WIDTH + UI_DIGIT_GAP),
        rev_index / line_length * (UI_DIGIT_HEIGHT + UI_DIGIT_GAP),
    )
    .as_vec2i()
}

fn digits<const MAX_LENGTH: usize>(
    mut number: u64,
) -> ArrayVec<(usize, u8), MAX_LENGTH> {
    let digits = if number >= 10u64.pow(MAX_LENGTH as u32) {
        ArrayVec::from([9; MAX_LENGTH])
    } else {
        let mut digits = ArrayVec::new();
        for _ in 0..MAX_LENGTH {
            digits.push((number % 10) as u8);
            number /= 10;
            if number == 0 {
                break;
            }
        }
        digits
    };
    digits.into_iter().enumerate().collect()
}
