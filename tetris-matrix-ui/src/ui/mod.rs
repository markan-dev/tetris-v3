use core::time::Duration;

use tetris_core::block::{BlockId, FallingBlock};
use tetris_core::game::GameStatus;
use tetris_core::ui::{ColorId, Ui};
use tetris_core::{Points, Vec2I, Vec2U};

use crate::animation::{Animation, UiAnimationState};
use crate::bitmap::BlockCubeBitmap;
use crate::config::UiConfig;
use crate::constants::{
    UI_BLOCK_CUBE_SIZE,
    UI_BLOCK_QUEUE_LENGTH,
    UI_BOARD_HEIGHT,
    UI_BOARD_WIDTH,
    UI_MATRIX_HEIGHT,
    UI_MATRIX_WIDTH,
};
use crate::matrix_display::MatrixDisplay;
use crate::options::UiOptions;
use crate::{UiBuffer, UiCache};

pub struct MatrixUiImpl<'a, 'b, const BLOCK_COUNT: usize> {
    config: &'a UiConfig<BLOCK_COUNT>,
    matrix_display: &'b mut dyn MatrixDisplay<UI_MATRIX_WIDTH, UI_MATRIX_HEIGHT>,
    buffer: UiBuffer<UI_MATRIX_WIDTH, UI_MATRIX_HEIGHT>,
    animation_state: UiAnimationState<'a>,
    cache: UiCache<'a>,
    changed: bool,
}

impl<'a, 'b, const BLOCK_COUNT: usize> MatrixUiImpl<'a, 'b, BLOCK_COUNT> {
    #[must_use]
    pub fn new(
        config: &'a UiConfig<BLOCK_COUNT>,
        _options: &UiOptions,
        matrix_display: &'b mut dyn MatrixDisplay<UI_MATRIX_WIDTH, UI_MATRIX_HEIGHT>,
    ) -> Self {
        let mut buffer = UiBuffer::default();
        buffer.draw(&config.bg, Vec2I::ZERO);
        Self {
            config,
            matrix_display,
            buffer,
            animation_state: UiAnimationState::new(&config.animation),
            cache: UiCache::default(),
            changed: true,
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
        self.changed = true;
    }

    fn board_changed(
        &mut self,
        points: &[[Option<BlockId>; UI_BOARD_WIDTH]; UI_BOARD_HEIGHT],
    ) {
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
        self.changed = true;
    }

    fn falling_block_changed(&mut self, block: FallingBlock) {
        self.cache.falling_block = Some(block);
        self.changed = true;
    }

    fn blocks_queue_changed(
        &mut self,
        blocks: &[BlockId; UI_BLOCK_QUEUE_LENGTH],
    ) {
        for (i, &id) in blocks.iter().enumerate() {
            let bitmap = self.config.centered_blocks.block(id);
            let offset = Vec2U::new(0, i * bitmap.content.size.y).as_vec2i();
            let position = self.config.positions.block_queue + offset;
            self.buffer.draw(bitmap, position);
        }
        self.changed = true;
    }

    fn score_changed(&mut self, _score: u64, _points: &[Points]) {
        self.changed = true;
    }

    fn level_changed(&mut self, _level: u64) {
        self.changed = true;
    }

    fn status_changed(&mut self, status: GameStatus) {
        self.cache.modal = match status {
            GameStatus::Paused => Some(&self.config.modals.paused),
            GameStatus::Ended => Some(&self.config.modals.game_over),
            _ => None,
        };
        self.changed = true;
    }

    fn lines_changed(&mut self, _lines: u64, _indices: &[usize]) {
        self.changed = true;
    }

    fn process(&mut self, _delta: Duration) {
        if self.changed {
            let mut buffer = self.buffer.clone();
            if let Some(block) = self.cache.falling_block.clone() {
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
            self.matrix_display.draw(&buffer.buf);
        }
        self.changed = false;
    }

    fn animation_frame(&mut self, delta: Duration) {
        for frame_pos in self.animation_state.lines.frame_positions(delta) {
            let offset = Vec2I::new(frame_pos as i16, 0);
            let position = self.config.positions.board + offset;
            let frame = &self.cache.animation_frames.lines;
            self.buffer.draw(frame, position);
        }
        for frame_pos in self.animation_state.lines_bar.frame_positions(delta) {
            let offset = Vec2I::new(0, frame_pos as i16);
            let position = self.config.positions.lines_bar + offset;
            let frame = &self.cache.animation_frames.lines_bar;
            self.buffer.draw(frame, position);
        }
    }

    fn lines_animation(&self) -> bool {
        self.animation_state.lines.active()
    }
}
