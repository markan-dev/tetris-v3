use core::time::Duration;

use tetris_core::block::{BlockId, FallingBlock};
use tetris_core::game::GameStatus;
use tetris_core::ui::{ColorId, Ui};
use tetris_core::{Points, Vec2I, Vec2U};

use crate::animation::Animation;
use crate::bitmap::{Bitmap, BlockCubeBitmap};
use crate::config::UiConfig;
use crate::constants::{
    UI_BLOCK_CUBE_SIZE,
    UI_BLOCK_QUEUE_LENGTH,
    UI_BOARD_HEIGHT,
    UI_BOARD_WIDTH,
    UI_LINES_BAR_LENGTH,
    UI_MATRIX_HEIGHT,
    UI_MATRIX_WIDTH,
};
use crate::matrix_display::MatrixDisplay;
use crate::options::UiOptions;
use crate::state::UiState;
use crate::{UiBuffer, UiCache};

pub struct MatrixUiImpl<'a, 'b, const BLOCK_COUNT: usize> {
    config: &'a UiConfig<BLOCK_COUNT>,
    matrix_display: &'b mut dyn MatrixDisplay<UI_MATRIX_WIDTH, UI_MATRIX_HEIGHT>,
    buffer: UiBuffer<UI_MATRIX_WIDTH, UI_MATRIX_HEIGHT>,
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
            buffer,
            cache: UiCache::default(),
            state: UiState::new(&config.animation, options),
        }
    }

    fn draw_top_layer(&self, buffer: &mut UiBuffer<64, 64>) {
        if let Some(block) = self.cache.falling_block.clone()
            && !self.lines_animation()
        {
            let bitmap = self.config.blocks.block(block.id, block.rotation);
            let scale = UI_BLOCK_CUBE_SIZE as i16;
            let position = self.config.positions.board
                + block.position.translated(bitmap.offset).scaled(scale);

            buffer.draw(&bitmap.filled, position);
            if let Some(offset) = block.ghost_y_offset {
                let offset = Vec2I::new(0, i16::from(offset)).scaled(scale);
                buffer.draw(&bitmap.outline, position + offset);
            }
        }
        if let Some(bitmap) = self.cache.modal {
            buffer.draw(bitmap, self.config.positions.modal);
        }
    }
}

impl<const BLOCK_COUNT: usize>
    Ui<UI_BOARD_WIDTH, UI_BOARD_HEIGHT, UI_BLOCK_QUEUE_LENGTH>
    for MatrixUiImpl<'_, '_, BLOCK_COUNT>
{
    fn hold_block_changed(&mut self, id: BlockId) {
        let bitmap = self.config.centered_blocks.block(id);
        self.buffer.draw(bitmap, self.config.positions.hold_block);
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
                self.buffer.draw(&bitmap, position);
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
            self.buffer.draw(bitmap, position);
        }
        self.state.changed = true;
    }

    fn score_changed(&mut self, _score: u64, _points: &[Points]) {
        self.state.changed = true;
    }

    fn level_changed(&mut self, _level: u64) {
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
        if self.state.animation_enabled {
            let max = self.config.animation.lines_bar.max;
            let segment_size = max / UI_LINES_BAR_LENGTH;
            let start = max
                - 1
                - (self.cache.lines % UI_LINES_BAR_LENGTH as u64) as usize
                    * segment_size;
            let end = max
                - (lines % UI_LINES_BAR_LENGTH as u64) as usize * segment_size;
            self.state.animation.lines_bar.start(start, end);
            if !indices.is_empty() {
                self.cache.animation_frames.lines = Bitmap::EMPTY;
                for i in indices {
                    self.cache.animation_frames.lines =
                        self.cache.animation_frames.lines.clone().insert(
                            &self.config.animation.lines_frame_segment,
                            Vec2U::new(0, i * UI_BLOCK_CUBE_SIZE).as_vec2i(),
                        );
                }
                self.state
                    .animation
                    .lines
                    .start(0, UI_BOARD_WIDTH * UI_BLOCK_CUBE_SIZE - 1);
            }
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
            let mut buffer = self.buffer.clone();
            self.draw_top_layer(&mut buffer);
            self.matrix_display.draw(&buffer.buf);
        }
        self.state.changed = false;
    }

    fn animation_frame(&mut self, delta: Duration) {
        for frame_pos in self.state.animation.lines.frame_positions(delta) {
            let offset = Vec2I::new(frame_pos as i16, 0);
            let position = self.config.positions.board + offset;
            let frame = &self.cache.animation_frames.lines;
            self.buffer.draw(frame, position);
            self.state.changed = true;
        }
        for frame_pos in self.state.animation.lines_bar.frame_positions(delta) {
            let offset = Vec2I::new(0, frame_pos as i16);
            let position = self.config.positions.lines_bar + offset;
            let frame = &self.config.animation.lines_bar_frame;
            self.buffer.draw(frame, position);
            self.state.changed = true;
        }
    }

    fn lines_animation(&self) -> bool {
        self.state.animation.lines.active()
    }
}
