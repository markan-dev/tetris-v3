use core::time::Duration;

use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::{BlockId, FallingBlock};
use tetris_core::constants::DIGIT_COUNT;
use tetris_core::features::bitmap::{Area, Buffer};
use tetris_core::game::GameStatus;
use tetris_core::ui::{ColorId, Ui};
use tetris_core::{Points, Vec2I, Vec2U};

use crate::UiCache;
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
    UI_MATRIX_SIZE,
    UI_SCORE_MAX_LENGTH,
    UI_VALUE_LINE_LENGTH,
};
use crate::matrix_display::MatrixDisplay;
use crate::options::UiOptions;
use crate::state::UiState;

pub struct MatrixUiImpl<'a, 'b, const BLOCK_COUNT: usize> {
    config: &'a UiConfig<BLOCK_COUNT>,
    matrix_display: &'b mut dyn MatrixDisplay<UI_MATRIX_SIZE>,
    buffer: Buffer<UI_MATRIX_SIZE>,
    cache: UiCache<'a>,
    state: UiState,
}

impl<'a, 'b, const BLOCK_COUNT: usize> MatrixUiImpl<'a, 'b, BLOCK_COUNT> {
    #[must_use]
    pub fn new(
        config: &'a UiConfig<BLOCK_COUNT>,
        options: &UiOptions,
        matrix_display: &'b mut dyn MatrixDisplay<UI_MATRIX_SIZE>,
    ) -> Self {
        let mut buffer = Buffer::default();
        buffer.draw(&config.bm.bg, Vec2I::ZERO);
        Self {
            config,
            matrix_display,
            buffer,
            cache: UiCache::default(),
            state: UiState::new(&config.animations, options),
        }
    }

    fn board_position(&self, position: Vec2I) -> Vec2I {
        let offset = position.scaled(UI_BLOCK_CUBE_SIZE as i16);
        self.config.bm.positions.board + offset
    }

    fn draw_top_layer(&self, buffer: &mut Buffer<UI_MATRIX_SIZE>) {
        if let Some(b) = self.cache.falling_block.clone()
            && !self.lines_animation()
        {
            let bitmap = self.config.bm.blocks.bitmap(b.id, b.rotation);
            let position = self.board_position(b.position) + bitmap.position;
            buffer.draw(&bitmap.bitmap, position);
            if let Some(offset) = b.ghost_y_offset {
                let y_offset = i16::from(offset * UI_BLOCK_CUBE_SIZE as u8);
                let offset = Vec2I::new(0, y_offset);
                let ghost_position = position + offset;
                let outline =
                    self.config.bm.block_outlines.bitmap(b.id, b.rotation);
                buffer.draw(outline, ghost_position);
            }
        }
        if let Some(bitmap) = self.cache.modal {
            buffer.draw(bitmap, self.config.bm.positions.modal);
        }
    }

    fn draw_number<const MAX_LENGTH: usize>(
        &mut self,
        value: u64,
        position: Vec2I,
    ) {
        for (i, digit) in digits::<MAX_LENGTH>(value) {
            self.draw_digit(digit, position, i, MAX_LENGTH);
        }
    }

    fn draw_digit(
        &mut self,
        digit: u8,
        position: Vec2I,
        index: usize,
        max_length: usize,
    ) {
        let bitmap = self.config.bm.digits.get(digit);
        let offset = digit_offset(index, UI_VALUE_LINE_LENGTH, max_length);
        let position = position + offset;
        self.buffer.draw(bitmap, position);
    }

    fn draw_lines_animation(&mut self, delta: Duration) {
        for x in self.state.animations.lines.frame_indices(delta) {
            for y in &self.cache.line_indices {
                let offset = Vec2U::new(x, y * UI_BLOCK_CUBE_SIZE).as_vec2i();
                let position = self.config.bm.positions.board + offset;
                let bitmap = &self.config.animations.frames.lines;
                self.buffer.draw(bitmap, position);
            }
        }
    }

    fn line_bar_mask(&self, start_index: usize) -> Area {
        let position = self.config.bm.positions.lines_bar.as_vec2u()
            - Vec2U::new(0, UI_LINES_BAR_ANIMATION_LENGTH - 1);
        let size = Vec2U::new(
            self.config.animations.frames.lines_bar.area.size.x,
            UI_LINES_BAR_ANIMATION_LENGTH - start_index,
        );
        Area::new(position, size)
    }

    fn draw_lines_bar_animation(&mut self, delta: Duration) {
        for y in self.state.animations.lines_bar.frame_indices(delta) {
            if y == 0 {
                self.buffer.fill_area(self.line_bar_mask(0), ColorId::BLACK);
            }
            let bitmap = &self.config.animations.frames.lines_bar;
            let offset = -(Vec2U::new(0, y).as_vec2i());
            let position = self.config.bm.positions.lines_bar + offset;
            self.buffer.draw(bitmap, position);
        }
    }

    fn draw_score_animation(&mut self, delta: Duration) {
        let frame_indices = self.state.animations.score.frame_indices(delta);
        if let Some(digit) = frame_indices.last() {
            let position = self.config.bm.positions.score;
            let digit_index = self.cache.score_digit_index;
            let digit = *digit as u8;
            self.cache.score_digits[digit_index].0 = digit;
            self.draw_digit(digit, position, digit_index, UI_SCORE_MAX_LENGTH);
        }
    }

    fn draw_lines_bar(&mut self, bar_from: usize, bar_to: usize) {
        for i in bar_from..=bar_to {
            let bitmap = &self.config.animations.frames.lines_bar;
            let offset = -(Vec2U::new(0, i).as_vec2i());
            let position = self.config.bm.positions.lines_bar + offset;
            self.buffer.draw(bitmap, position);
        }
        if bar_from > bar_to {
            let mask = self.line_bar_mask(bar_to + 1);
            self.buffer.fill_area(mask, ColorId::BLACK);
        }
    }

    const fn start_score_digit_animation(&mut self) {
        let (from, to) = self.cache.score_digits[self.cache.score_digit_index];
        let mut from = from as usize;
        let to = to as usize;
        if from != to {
            from = (from + 1) % DIGIT_COUNT;
        }
        self.state.animations.score.start_new(from, to);
    }
}

impl<const BLOCK_COUNT: usize>
    Ui<UI_BOARD_WIDTH, UI_BOARD_HEIGHT, UI_BLOCK_QUEUE_LENGTH>
    for MatrixUiImpl<'_, '_, BLOCK_COUNT>
{
    fn hold_block_changed(&mut self, id: BlockId) {
        let bitmap = self.config.bm.centered_blocks.bitmap(id);
        let position = self.config.bm.positions.hold_block;
        self.buffer.draw(bitmap, position);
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
                let bitmap = self.config.bm.block_cube.copy();
                let colored_bitmap = &bitmap.colorize(color_id);
                let position = self.board_position(Vec2U::new(x, y).as_vec2i());
                self.buffer.draw(colored_bitmap, position);
            }
        }
    }

    fn falling_block_changed(&mut self, block: FallingBlock) {
        self.cache.falling_block = Some(block);
        self.state.top_layer_changed = true;
    }

    fn blocks_queue_changed(
        &mut self,
        blocks: &[BlockId; UI_BLOCK_QUEUE_LENGTH],
    ) {
        for (i, id) in blocks.iter().enumerate() {
            let bitmap = self.config.bm.centered_blocks.bitmap(*id);
            let offset = Vec2U::new(0, i * bitmap.area.size.y).as_vec2i();
            let position = self.config.bm.positions.block_queue + offset;
            self.buffer.draw(bitmap, position);
        }
    }

    fn score_changed(&mut self, score: u64, _points: &[Points]) {
        if self.state.animation_enabled {
            let digits = digits::<UI_SCORE_MAX_LENGTH>(score);
            self.cache.score_digit_index = digits.len() - 1;
            for (i, digit) in digits {
                self.cache.score_digits[i].1 = digit;
            }
            self.start_score_digit_animation();
        } else {
            let position = self.config.bm.positions.score;
            self.draw_number::<UI_SCORE_MAX_LENGTH>(score, position);
        }
    }

    fn level_changed(&mut self, level: u64) {
        let position = self.config.bm.positions.level;
        self.draw_number::<UI_LEVEL_MAX_LENGTH>(level, position);
    }

    fn status_changed(&mut self, status: GameStatus) {
        self.cache.modal = match status {
            GameStatus::Paused => Some(&self.config.bm.modals.paused),
            GameStatus::Ended => Some(&self.config.bm.modals.game_over),
            GameStatus::Initialized => Some(&self.config.bm.modals.start),
            GameStatus::Active => None,
        };
        self.state.top_layer_changed = true;
    }

    fn lines_changed(
        &mut self,
        lines: u64,
        indices: ArrayVec<usize, UI_BOARD_HEIGHT>,
    ) {
        let from = lines_bar_index(self.cache.lines);
        let to = lines_bar_index(lines);
        if self.state.animation_enabled {
            self.state.animations.lines_bar.start(from, to);
            if !indices.is_empty() {
                self.cache.line_indices = indices;
                let last_index = UI_LINES_ANIMATION_LENGTH - 1;
                self.state.animations.lines.start_new(0, last_index);
            }
        } else {
            self.draw_lines_bar(from, to);
        }
        self.cache.lines = lines;
    }

    fn process(&mut self, _delta: Duration) {
        if self.buffer.changed() || self.state.top_layer_changed {
            let mut buffer = self.buffer.clone();
            self.draw_top_layer(&mut buffer);
            self.matrix_display.draw(buffer.buf());
            self.state.top_layer_changed = false;
        }
    }

    fn animation_frame(&mut self, delta: Duration) {
        self.draw_lines_animation(delta);
        self.draw_lines_bar_animation(delta);
        self.draw_score_animation(delta);

        let digits_left = self.cache.score_digit_index > 0
            && !self.state.animations.score.active();
        if digits_left {
            self.cache.score_digit_index -= 1;
            self.start_score_digit_animation();
        }
    }

    fn lines_animation(&self) -> bool {
        self.state.animations.lines.active()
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
    let x = rev_index % line_length * (UI_DIGIT_WIDTH + UI_DIGIT_GAP);
    let y = rev_index / line_length * (UI_DIGIT_HEIGHT + UI_DIGIT_GAP);
    Vec2U::new(x, y).as_vec2i()
}

fn digits<const MAX_LENGTH: usize>(
    mut number: u64,
) -> ArrayVec<(usize, u8), MAX_LENGTH> {
    let digits = if number >= (DIGIT_COUNT as u64).pow(MAX_LENGTH as u32) {
        [DIGIT_COUNT as u8 - 1; MAX_LENGTH].into()
    } else {
        let mut digits = ArrayVec::new();
        for _ in 0..MAX_LENGTH {
            digits.push((number % DIGIT_COUNT as u64) as u8);
            number /= DIGIT_COUNT as u64;
            if number == 0 {
                break;
            }
        }
        digits
    };
    digits.into_iter().enumerate().collect()
}
