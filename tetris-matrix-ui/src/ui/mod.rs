use core::time::Duration;

use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::{BlockId, FallingBlock};
use tetris_core::constants::DIGIT_C;
use tetris_core::features::bitmap::Buffer;
use tetris_core::game::GameStatus;
use tetris_core::ui::{ColorId, Ui};
use tetris_core::{Points, RectI, Vec2I, Vec2U};

use crate::UiCache;
use crate::config::UiConfig;
use crate::matrix_display::MatrixDisplay;
use crate::options::UiOptions;
use crate::state::UiState;

pub struct MatrixUiImpl<
    'a,
    'b,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_BMP_S: usize,
    const CENTERED_BLOCK_BMP_X: usize,
    const CENTERED_BLOCK_BMP_Y: usize,
    const DIGIT_BMP_X: usize,
    const DIGIT_BMP_Y: usize,
    const BLOCK_CUBE_BMP_S: usize,
    const SCORE_VAL_MAX_L: usize,
    const LEVEL_VAL_MAX_L: usize,
    const LINES_ANIM_MAX_FRAME_C: usize,
    const LINES_BAR_ANIM_MAX_FRAME_C: usize,
    const BLOCK_C: usize,
> {
    config: &'a UiConfig<
        DISPLAY_X,
        DISPLAY_Y,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_BMP_S,
        CENTERED_BLOCK_BMP_X,
        CENTERED_BLOCK_BMP_Y,
        DIGIT_BMP_X,
        DIGIT_BMP_Y,
        BLOCK_CUBE_BMP_S,
        SCORE_VAL_MAX_L,
        LEVEL_VAL_MAX_L,
        LINES_ANIM_MAX_FRAME_C,
        LINES_BAR_ANIM_MAX_FRAME_C,
        BLOCK_C,
    >,
    matrix_display: &'b mut dyn MatrixDisplay<DISPLAY_X, DISPLAY_Y>,
    buffer: Buffer<DISPLAY_X, DISPLAY_Y>,
    cache: UiCache<'a, DISPLAY_X, DISPLAY_Y, BOARD_Y, SCORE_VAL_MAX_L>,
    state: UiState<LINES_ANIM_MAX_FRAME_C, LINES_BAR_ANIM_MAX_FRAME_C>,
}

impl<
    'a,
    'b,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_BMP_S: usize,
    const CENTERED_BLOCK_BMP_X: usize,
    const CENTERED_BLOCK_BMP_Y: usize,
    const DIGIT_BMP_X: usize,
    const DIGIT_BMP_Y: usize,
    const BLOCK_CUBE_BMP_S: usize,
    const SCORE_VAL_MAX_L: usize,
    const LEVEL_VAL_MAX_L: usize,
    const LINES_ANIM_MAX_FRAME_C: usize,
    const LINES_BAR_ANIM_MAX_FRAME_C: usize,
    const BLOCK_C: usize,
>
    MatrixUiImpl<
        'a,
        'b,
        DISPLAY_X,
        DISPLAY_Y,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_BMP_S,
        CENTERED_BLOCK_BMP_X,
        CENTERED_BLOCK_BMP_Y,
        DIGIT_BMP_X,
        DIGIT_BMP_Y,
        BLOCK_CUBE_BMP_S,
        SCORE_VAL_MAX_L,
        LEVEL_VAL_MAX_L,
        LINES_ANIM_MAX_FRAME_C,
        LINES_BAR_ANIM_MAX_FRAME_C,
        BLOCK_C,
    >
{
    #[must_use]
    pub fn new(
        config: &'a UiConfig<
            DISPLAY_X,
            DISPLAY_Y,
            BOARD_X,
            BOARD_Y,
            BLOCK_QUEUE_L,
            BLOCK_BMP_S,
            CENTERED_BLOCK_BMP_X,
            CENTERED_BLOCK_BMP_Y,
            DIGIT_BMP_X,
            DIGIT_BMP_Y,
            BLOCK_CUBE_BMP_S,
            SCORE_VAL_MAX_L,
            LEVEL_VAL_MAX_L,
            LINES_ANIM_MAX_FRAME_C,
            LINES_BAR_ANIM_MAX_FRAME_C,
            BLOCK_C,
        >,
        options: UiOptions,
        matrix_display: &'b mut dyn MatrixDisplay<DISPLAY_X, DISPLAY_Y>,
    ) -> Self {
        let mut buffer = Buffer::default();
        buffer.draw(&config.bm.bg, Vec2I::ZERO);
        Self {
            config,
            matrix_display,
            buffer,
            cache: UiCache::default(),
            state: UiState::new(&config.animation.duration, options),
        }
    }

    fn board_position(&self, position: Vec2I) -> Vec2I {
        let offset = position.scaled(BLOCK_CUBE_BMP_S as i16);
        self.config.bm.positions.board + offset
    }

    const fn lines_bar_frame_index(&self, lines: u64) -> usize {
        let length = self.config.values.lines_bar_length as usize;
        let progress = lines as usize % length;
        let segment_size = LINES_BAR_ANIM_MAX_FRAME_C / length;
        progress * segment_size
    }

    fn draw_top_layer(&self, buffer: &mut Buffer<DISPLAY_X, DISPLAY_Y>) {
        if let Some(b) = self.cache.falling_block.clone()
            && !self.lines_anim_active()
        {
            let bitmap = self.config.bm.blocks.get(b.id, b.rotation);
            let position = self.board_position(b.position) + bitmap.position;
            buffer.draw(&bitmap.bitmap, position);
            if let Some(offset) = b.ghost_y_offset {
                let y_offset = i16::from(offset * BLOCK_CUBE_BMP_S as u8);
                let offset = Vec2I::new(0, y_offset);
                let ghost_position = position + offset;
                let outline =
                    self.config.bm.block_outlines.get(b.id, b.rotation);
                buffer.draw(outline, ghost_position);
            }
        }
        if let Some(bitmap) = self.cache.modal {
            buffer.draw(bitmap, bitmap.content_position().as_vec2i());
        }
    }

    fn draw_number<const MAX_L: usize>(
        &mut self,
        value: u64,
        position: Vec2I,
        line_width: u16,
    ) {
        for (i, digit) in digits::<MAX_L>(value) {
            self.draw_digit(digit, position, i, MAX_L as u16, line_width);
        }
    }

    fn draw_digit(
        &mut self,
        digit: u8,
        position: Vec2I,
        index: usize,
        max_length: u16,
        line_length: u16,
    ) {
        let bitmap = self.config.bm.digits.get(digit);
        let offset = Self::digit_offset(index, max_length, line_length);
        let position = position + offset;
        self.buffer.draw(bitmap, position);
    }

    fn draw_lines_animation(&mut self, delta: Duration) {
        for x in self.state.animations.lines.frame_indices(delta) {
            for y in &self.cache.line_indices {
                let offset = Vec2U::new(x, y * BLOCK_CUBE_BMP_S).as_vec2i();
                let position = self.config.bm.positions.board + offset;
                let size = self.config.animation.frame.lines;
                let rect = RectI::new(position, size);
                self.buffer.draw_rect(rect, ColorId::BLACK);
            }
        }
    }

    fn clear_lines_bar(&mut self) {
        let width = self.config.animation.frame.lines_bar.x;
        let size = Vec2U::new(width, LINES_BAR_ANIM_MAX_FRAME_C);
        let position = self.config.bm.positions.lines_bar;
        let rect = RectI::new(position, size);
        self.buffer.draw_rect(rect, ColorId::BLACK);
    }

    fn draw_lines_bar_animation(&mut self, delta: Duration) {
        for y in self.state.animations.lines_bar.frame_indices(delta) {
            if y == 0 {
                self.clear_lines_bar();
            }
            let y_offset = LINES_BAR_ANIM_MAX_FRAME_C - y - 1;
            let offset = Vec2U::new(0, y_offset).as_vec2i();
            let position = self.config.bm.positions.lines_bar + offset;
            let size = self.config.animation.frame.lines_bar;
            let rect = RectI::new(position, size);
            let color = self.config.animation.frame.lines_bar_color;
            self.buffer.draw_rect(rect, color);
        }
    }

    fn draw_score_animation(&mut self, delta: Duration) {
        let frame_indices = self.state.animations.score.frame_indices(delta);
        if let Some(digit) = frame_indices.last() {
            let position = self.config.bm.positions.score;
            let digit_index = self.cache.score_digit_index;
            let digit = *digit as u8;
            let line_length = self.config.values.score_line_length;
            self.cache.score_digits[digit_index].0 = digit;
            self.draw_digit(
                digit,
                position,
                digit_index,
                SCORE_VAL_MAX_L as u16,
                line_length,
            );
        }
    }

    fn draw_lines_bar(&mut self, lines: u64) {
        self.clear_lines_bar();
        let width = self.config.animation.frame.lines_bar.x;
        let length = self.config.values.lines_bar_length as usize;
        let height =
            lines as usize % length * LINES_BAR_ANIM_MAX_FRAME_C / length;
        let y_offset = LINES_BAR_ANIM_MAX_FRAME_C - height;
        let offset = Vec2U::new(0, y_offset).as_vec2i();
        let size = Vec2U::new(width, height);
        let position = self.config.bm.positions.lines_bar + offset;
        let rect = RectI::new(position, size);
        let color = self.config.animation.frame.lines_bar_color;
        self.buffer.draw_rect(rect, color);
    }

    const fn start_score_digit_animation(&mut self) {
        let (from, to) = self.cache.score_digits[self.cache.score_digit_index];
        let mut from = from as usize;
        let to = to as usize;
        if from != to {
            from = (from + 1) % DIGIT_C;
        }
        self.state.animations.score.start_new(from, to);
    }

    fn digit_offset(index: usize, max_length: u16, line_length: u16) -> Vec2I {
        let rev_index = usize::from(max_length) - 1 - index;
        let x = rev_index % usize::from(line_length) * (DIGIT_BMP_X + 1);
        let y = rev_index / usize::from(line_length) * (DIGIT_BMP_Y + 1);
        Vec2U::new(x, y).as_vec2i()
    }
}

impl<
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_BMP_S: usize,
    const CENTERED_BLOCK_BMP_X: usize,
    const CENTERED_BLOCK_BMP_Y: usize,
    const DIGIT_BMP_X: usize,
    const DIGIT_BMP_Y: usize,
    const BLOCK_CUBE_BMP_S: usize,
    const SCORE_VAL_MAX_L: usize,
    const LEVEL_VAL_MAX_L: usize,
    const LINES_ANIM_MAX_FRAME_C: usize,
    const LINES_BAR_ANIM_MAX_FRAME_C: usize,
    const BLOCK_C: usize,
> Ui<BOARD_X, BOARD_Y, BLOCK_QUEUE_L>
    for MatrixUiImpl<
        '_,
        '_,
        DISPLAY_X,
        DISPLAY_Y,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_BMP_S,
        CENTERED_BLOCK_BMP_X,
        CENTERED_BLOCK_BMP_Y,
        DIGIT_BMP_X,
        DIGIT_BMP_Y,
        BLOCK_CUBE_BMP_S,
        SCORE_VAL_MAX_L,
        LEVEL_VAL_MAX_L,
        LINES_ANIM_MAX_FRAME_C,
        LINES_BAR_ANIM_MAX_FRAME_C,
        BLOCK_C,
    >
{
    fn hold_block_changed(&mut self, id: BlockId) {
        let bitmap = self.config.bm.centered_blocks.get(id);
        let position = self.config.bm.positions.hold_block;
        self.buffer.draw(bitmap, position);
    }

    fn board_changed(
        &mut self,
        points: &[[Option<BlockId>; BOARD_X]; BOARD_Y],
    ) {
        if self.lines_anim_active() {
            return;
        }
        let cube_bitmap = &self.config.bm.block_cube;
        for (y, row) in points.iter().enumerate() {
            for (x, point) in row.iter().enumerate() {
                let color_id = point.map_or(ColorId::BLACK, |BlockId(id)| {
                    self.config.block_colors[id]
                });

                let bitmap = cube_bitmap.cloned().colored(color_id);
                let position = self.board_position(Vec2U::new(x, y).as_vec2i());
                self.buffer.draw(&bitmap, position);
            }
        }
    }

    fn falling_block_changed(&mut self, block: FallingBlock) {
        self.cache.falling_block = Some(block);
        self.state.top_layer_changed = true;
    }

    fn blocks_queue_changed(&mut self, blocks: &[BlockId; BLOCK_QUEUE_L]) {
        for (i, id) in blocks.iter().enumerate() {
            let bitmap = self.config.bm.centered_blocks.get(*id);
            let offset = Vec2U::new(0, i * bitmap.size().y).as_vec2i();
            let position = self.config.bm.positions.block_queue + offset;
            self.buffer.draw(bitmap, position);
        }
    }

    fn score_changed(&mut self, score: u64, _points: &[Points]) {
        if self.state.animation_enabled {
            let digits = digits::<SCORE_VAL_MAX_L>(score);
            self.cache.score_digit_index = digits.len() - 1;
            for (i, digit) in digits {
                self.cache.score_digits[i].1 = digit;
            }
            self.start_score_digit_animation();
        } else {
            let position = self.config.bm.positions.score;
            let score_length = self.config.values.score_line_length;
            self.draw_number::<SCORE_VAL_MAX_L>(score, position, score_length);
        }
    }

    fn level_changed(&mut self, level: u64) {
        let position = self.config.bm.positions.level;
        let line_length = self.config.values.level_line_length;
        self.draw_number::<LEVEL_VAL_MAX_L>(level, position, line_length);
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

    fn lines_changed(&mut self, lines: u64, indices: ArrayVec<usize, BOARD_Y>) {
        if self.state.animation_enabled {
            let from = self.lines_bar_frame_index(self.cache.lines);
            let to = self.lines_bar_frame_index(lines);
            self.state.animations.lines_bar.start(from, to);
            if !indices.is_empty() {
                self.cache.line_indices = indices;
                let last_index = LINES_ANIM_MAX_FRAME_C - 1;
                self.state.animations.lines.start_new(0, last_index);
            }
        } else {
            self.draw_lines_bar(lines);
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
            && !self.state.animations.score.is_active();
        if digits_left {
            self.cache.score_digit_index -= 1;
            self.start_score_digit_animation();
        }
    }

    fn lines_anim_active(&self) -> bool {
        self.state.animations.lines.is_active()
    }
}

fn digits<const MAX_L: usize>(mut number: u64) -> ArrayVec<(usize, u8), MAX_L> {
    let digits = if number >= (DIGIT_C as u64).pow(MAX_L as u32) {
        [DIGIT_C as u8 - 1; MAX_L].into()
    } else {
        let mut digits = ArrayVec::new();
        for _ in 0..MAX_L {
            digits.push((number % DIGIT_C as u64) as u8);
            number /= DIGIT_C as u64;
            if number == 0 {
                break;
            }
        }
        digits
    };
    digits.into_iter().enumerate().collect()
}
