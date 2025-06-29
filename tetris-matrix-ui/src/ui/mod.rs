use core::time::Duration;

use tetris_core::block::{BlockId, FallingBlock};
use tetris_core::game::GameStatus;
use tetris_core::ui::{ColorId, Ui};
use tetris_core::{Points, Vec2I, Vec2U};

use crate::animation::Animation;
use crate::bitmap::BlockCubeBitmap;
use crate::config::UiConfig;
use crate::constants::{
    UI_BLOCK_CUBE_SIZE,
    UI_BLOCK_QUEUE_LENGTH,
    UI_BOARD_HEIGHT,
    UI_BOARD_WIDTH,
    UI_CHAR_GAP,
    UI_DIGIT_HEIGHT,
    UI_DIGIT_WIDTH,
    UI_LEVEL_LINE_LENGTH,
    UI_LEVEL_VALUE_MAX_LENGTH,
    UI_LINES_ANIMATION_LENGTH,
    UI_LINES_BAR_ANIMATION_LENGTH,
    UI_LINES_BAR_LENGTH,
    UI_LINES_BAR_SEGMENT_LENGTH,
    UI_MATRIX_HEIGHT,
    UI_MATRIX_WIDTH,
    UI_SCORE_LINE_LENGTH,
    UI_SCORE_VALUE_MAX_LENGTH,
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
    state: UiState<'a>,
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

    const fn board_position(&self, position: Vec2I) -> Vec2I {
        let offset = position.scaled(UI_BLOCK_CUBE_SIZE as i16);
        self.config.positions.board.translated(offset)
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

    fn draw_lines_animation(&mut self, delta: Duration) {
        for position in self.state.animation.lines.frame_positions(delta) {
            for offset in &self.cache.lines_animation_frame_offsets {
                let pos = position + *offset;
                self.buf.draw(&self.config.animation.frames.lines, pos);
            }
            self.state.changed = true;
        }
    }

    fn draw_lines_bar_animation(&mut self, delta: Duration) {
        for position in self.state.animation.lines_bar.frame_positions(delta) {
            if position == self.config.animation.lines_bar.initial_position {
                self.buf.draw(
                    &self.config.animation.frames.lines_bar_mask,
                    self.config.positions.lines_bar_mask,
                );
            }
            self.buf.draw(
                &self.config.animation.frames.lines_bar_segment,
                position,
            );
            self.state.changed = true;
        }
    }

    fn draw_lines_bar(&mut self, bar_from: usize, bar_to: usize) {
        for i in bar_from..=bar_to {
            self.buf.draw(
                &self.config.animation.frames.lines_bar_segment,
                self.config.animation.lines_bar.initial_position
                    - Vec2U::new(0, i).as_vec2i(),
            );
        }
        for i in bar_to + 1..=bar_from {
            self.buf.draw(
                &self.config.animation.frames.lines_bar_segment_mask,
                self.config.animation.lines_bar.initial_position
                    - Vec2U::new(0, i).as_vec2i(),
            );
        }
        self.state.changed = true;
    }

    fn start_lines_animations(
        &mut self,
        indices: &[usize],
        bar_from: usize,
        bar_to: usize,
    ) {
        self.state.animation.lines_bar.start(bar_from, bar_to);
        if !indices.is_empty() {
            self.cache.lines_animation_frame_offsets = indices
                .iter()
                .map(|i| Vec2U::new(0, i * UI_BLOCK_CUBE_SIZE).as_vec2i())
                .collect();
            let lines_from = 0;
            let lines_to = UI_LINES_ANIMATION_LENGTH - 1;
            self.state.animation.lines.start(lines_from, lines_to);
        }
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
        points: [[Option<BlockId>; UI_BOARD_WIDTH]; UI_BOARD_HEIGHT],
    ) {
        if self.lines_animation() {
            self.cache.board = Some(points);
            return;
        }
        for (y, row) in points.iter().enumerate() {
            for (x, point) in row.iter().enumerate() {
                let color_id = point.map_or(ColorId::BLACK, |BlockId(id)| {
                    self.config.block_colors[id]
                });
                let bitmap = BlockCubeBitmap::filled(color_id);
                let position = self.config.positions.board
                    + Vec2U::new(x, y).scaled(UI_BLOCK_CUBE_SIZE).as_vec2i();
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
        blocks: [BlockId; UI_BLOCK_QUEUE_LENGTH],
    ) {
        for (i, id) in blocks.into_iter().enumerate() {
            let bitmap = self.config.centered_blocks.block(id);
            let offset = Vec2U::new(0, i * bitmap.content.size.y).as_vec2i();
            let position = self.config.positions.block_queue + offset;
            self.buf.draw(bitmap, position);
        }
        self.state.changed = true;
    }

    fn score_changed(&mut self, score: u64, _points: &[Points]) {
        for (i, bitmap) in
            self.config.digits.get::<UI_SCORE_VALUE_MAX_LENGTH>(score)
        {
            let offset = digit_offset(i, UI_SCORE_LINE_LENGTH);
            let position = self.config.positions.score + offset;
            self.buf.draw(bitmap, position);
        }
        self.state.changed = true;
    }

    fn level_changed(&mut self, level: u64) {
        for (i, bitmap) in
            self.config.digits.get::<UI_LEVEL_VALUE_MAX_LENGTH>(level)
        {
            let offset = digit_offset(i, UI_LEVEL_LINE_LENGTH);
            let position = self.config.positions.level + offset;
            self.buf.draw(bitmap, position);
        }
        self.state.changed = true;
    }

    fn status_changed(&mut self, status: GameStatus) {
        self.cache.modal = match status {
            GameStatus::Paused => Some(&self.config.modals.paused),
            GameStatus::Ended => Some(&self.config.modals.game_over),
            _ => None,
        };
        self.state.changed = true;
    }

    fn lines_changed(&mut self, lines: u64, indices: &[usize]) {
        let max_index = UI_LINES_BAR_ANIMATION_LENGTH - 1;
        let bar_from = lines_bar_index(self.cache.lines);
        let bar_to = lines_bar_index(lines).min(max_index);
        if self.state.animation_enabled {
            self.start_lines_animations(indices, bar_from, bar_to);
        } else {
            self.draw_lines_bar(bar_from, bar_to);
        }
        self.cache.lines = lines;
    }

    fn process(&mut self, _delta: Duration) {
        if !self.lines_animation()
            && let Some(points) = self.cache.board.take()
        {
            self.board_changed(points);
        }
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
    }

    fn lines_animation(&self) -> bool {
        self.state.animation.lines.active()
    }
}

const fn lines_bar_index(lines: u64) -> usize {
    let progress = lines as usize % UI_LINES_BAR_LENGTH;
    progress * UI_LINES_BAR_SEGMENT_LENGTH
}

const fn digit_offset(index: usize, line_length: usize) -> Vec2I {
    Vec2U::new(
        index % line_length * (UI_DIGIT_WIDTH + UI_CHAR_GAP),
        index / line_length * (UI_DIGIT_HEIGHT + UI_CHAR_GAP),
    )
    .as_vec2i()
}
