use core::time::Duration;

use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::Block;
use tetris_core::math::{Point, Size};
use tetris_core::time::Timer;
use tetris_core::ui::Rgba;
use tetris_core::ui::bitmap::layout::Layout;
use tetris_core::ui::bitmap::{Bitmap, FillType};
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
    mask_offset: usize,
    timer: Timer,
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
            mask_offset: 0,
            cache: None,
            block_bitmaps,
        }
    }

    const fn mask_block(&mut self, display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>) {
        let Some((block, drop_distance)) = self.cache.take() else {
            return;
        };
        let bitmap_pos = self.board_cfg.position
            + block.position.scaled(self.board_cfg.cube_size);
        let (block_bmp, offset) =
            self.block_bitmaps.get(block.id, block.rotation);
        let mut mask_bmp = block_bmp.to_owned();
        mask_bmp.fill(FillType::Foreground, self.bg_color);
        let position = bitmap_pos + offset;
        display.draw_bitmap(Layout::fixed(position), &mask_bmp);
        let ghost_y_offset = drop_distance * self.board_cfg.cube_size as i32;
        let ghost_pos = position + Point::y(ghost_y_offset);
        display.draw_bitmap(Layout::fixed(ghost_pos), block_bmp);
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

    fn render(
        &mut self,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
        state: &Self::GameState,
        delta: Duration,
    ) -> bool {
        if !state.line_indices.is_empty() {
            self.mask_block(display);
            self.mask_offset = 0;
            self.timer.reset();
            self.line_indices.clone_from(&state.line_indices);
        }
        let frame_count = BOARD_X * self.board_cfg.cube_size;
        let tick_count = self.timer.tick_count(delta);
        self.mask_offset = (self.mask_offset + tick_count).min(frame_count);

        self.cache = Some((state.block.clone(), state.drop_distance));

        if self.mask_offset == frame_count {
            return false;
        }

        for line_y in &self.line_indices {
            let offset = Point::new(
                self.mask_offset as i32,
                (line_y * self.board_cfg.cube_size) as i32,
            );
            let mask_pos = self.board_cfg.position + offset;
            let layout = Layout::fixed(mask_pos);
            let mask_size = Size::new(1, self.board_cfg.cube_size);
            display.draw_rect(layout, mask_size, self.bg_color);
        }
        true
    }
}
