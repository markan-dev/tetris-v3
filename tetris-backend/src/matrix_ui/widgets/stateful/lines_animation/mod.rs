use core::time::Duration;

use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::{Block, BlockId};
use tetris_core::math::{Point, Size};
use tetris_core::time::Timer;
use tetris_core::ui::Rgba;
use tetris_core::ui::bitmap::Bitmap;
use tetris_core::ui::bitmap::layout::Layout;
use tetris_core::ui::block_bitmaps::{BlockBitmaps, FilledBlockBitmaps};

use crate::game::GameState;
use crate::matrix_ui::widgets::stateful::StatefulWidget;
use crate::matrix_ui::widgets::stateless::BoardConfig;

pub struct LinesAnimationConfig {
    pub duration: Duration,
    pub bg_color: Rgba,
}

pub struct LinesAnimationWidget<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const BMP_S: usize,
    const BMP_C: usize,
> {
    line_indices: ArrayVec<usize, BLOCK_CUBE_C>,
    board_cfg: &'a BoardConfig,
    bg_color: Rgba,
    mask_width: usize,
    timer: Timer,
    board_buf: [[Option<BlockId>; BOARD_X]; BOARD_Y],
    cache: Option<(Block, i32)>,
    block_bitmaps: &'a FilledBlockBitmaps<BMP_S, BMP_C>,
}

impl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const BMP_S: usize,
    const BMP_C: usize,
>
    LinesAnimationWidget<
        'a,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
        BMP_S,
        BMP_C,
    >
{
    #[must_use]
    pub fn new(
        cfg: &LinesAnimationConfig,
        board_cfg: &'a BoardConfig,
        block_bitmaps: &'a FilledBlockBitmaps<BMP_S, BMP_C>,
    ) -> Self {
        let frame_count = BOARD_X * board_cfg.cube_size;
        Self {
            line_indices: ArrayVec::new(),
            board_cfg,
            bg_color: cfg.bg_color,
            timer: Timer::new(cfg.duration / frame_count as u32),
            mask_width: 0,
            board_buf: [[None; _]; _],
            cache: None,
            block_bitmaps,
        }
    }
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const BMP_S: usize,
    const BMP_C: usize,
> StatefulWidget<DISPLAY_X, DISPLAY_Y>
    for LinesAnimationWidget<
        '_,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
        BMP_S,
        BMP_C,
    >
{
    type GameState =
        GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>;

    fn update(&mut self, state: &Self::GameState, delta: Duration) -> bool {
        if !state.line_indices.is_empty() {
            self.mask_width = 0;
            self.timer.reset();
            self.line_indices.clone_from(&state.line_indices);
        }
        let max_width = BOARD_X * self.board_cfg.cube_size;
        let tick_count = self.timer.tick_count(delta);
        self.mask_width = (self.mask_width + tick_count).min(max_width);

        if self.mask_width == max_width {
            self.line_indices.clear();
        }

        let animation_active = !self.line_indices.is_empty();
        if !animation_active {
            self.cache = Some((state.block.clone(), state.drop_distance));
            self.board_buf = state.board_buf;
        }
        animation_active
    }

    fn render(&self, display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>) {
        if !self.line_indices.is_empty() {
            let Some((block, drop_distance)) = self.cache.as_ref() else {
                return;
            };

            for (y, row) in self.board_buf.iter().enumerate() {
                for (x, cube_color) in row.iter().enumerate() {
                    let offset = Point::new(x as i32, y as i32);
                    let position = self.board_cfg.position
                        + offset.scaled(self.board_cfg.cube_size);

                    let layout = Layout::fixed(position);
                    let size = Size::from(self.board_cfg.cube_size);
                    let color =
                        cube_color.map_or(self.bg_color, |_| Rgba::WHITE);
                    display.draw_rect(layout, size, color);
                }
            }

            let (block_bmp, bmp_offset) =
                self.block_bitmaps.get(block.id, block.rotation);
            let ghost_offset = (block.position + Point::y(*drop_distance))
                .scaled(self.board_cfg.cube_size);
            let ghost_pos = self.board_cfg.position + bmp_offset + ghost_offset;

            display.draw_bitmap(Layout::fixed(ghost_pos), block_bmp);

            for line_y in &self.line_indices {
                let y_offset = (line_y * self.board_cfg.cube_size) as i32;
                let position = self.board_cfg.position + Point::y(y_offset);
                let layout = Layout::fixed(position);
                let mask_size =
                    Size::new(self.mask_width, self.board_cfg.cube_size);
                display.draw_rect(layout, mask_size, self.bg_color);
            }
        }
    }
}
