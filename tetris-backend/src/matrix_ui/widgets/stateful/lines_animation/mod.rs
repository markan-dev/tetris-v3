use core::time::Duration;

use tetris_core::block::Block;
use tetris_core::math::{Point, Size};
use tetris_core::ui::Rgba;
use tetris_core::ui::bitmap::layout::Layout;
use tetris_core::ui::bitmap::{Bitmap, FillType};
use tetris_core::ui::block_bitmaps::{BlockBitmaps, FilledBlockBitmaps};

use crate::game::GameState;
use crate::matrix_ui::Animation;
use crate::matrix_ui::widgets::stateful::StatefulWidget;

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
    lines: u64,
    board_pos: Point,
    cube_size: usize,
    bg_color: Rgba,
    animation: Animation,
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
        board_pos: Point,
        cube_size: usize,
        bg_color: Rgba,
        duration: Duration,
        block_bitmaps: &'a FilledBlockBitmaps<BMP_S, BMP_C>,
    ) -> Self {
        Self {
            lines: 0,
            board_pos,
            cube_size,
            bg_color,
            animation: Animation::new(BOARD_X * cube_size, duration),
            cache: None,
            block_bitmaps,
        }
    }

    #[allow(clippy::missing_const_for_fn)]
    fn mask_block(&mut self, display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>) {
        if let Some((block, drop_distance)) = self.cache.take() {
            let bitmap_pos =
                self.board_pos + block.position.scaled(self.cube_size);
            let (block_bmp, offset) =
                self.block_bitmaps.get(block.id, block.rotation);
            let mut mask_bmp = block_bmp.to_owned();
            mask_bmp.fill(FillType::Foreground, self.bg_color);
            let position = bitmap_pos + offset;
            display.draw_bitmap(Layout::fixed(position), &mask_bmp);
            let ghost_offset =
                Point::new(0, drop_distance * self.cube_size as i32);
            let ghost_pos = position + ghost_offset;
            display.draw_bitmap(Layout::fixed(ghost_pos), block_bmp);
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

    fn render(
        &mut self,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
        state: &Self::GameState,
        delta: Duration,
    ) -> bool {
        if state.lines != self.lines {
            self.animation.restart();
            self.mask_block(display);
            self.lines = state.lines;
        }
        if let Some(frame_index) = self.animation.frame_index(delta) {
            for line_y in &state.line_indices {
                let offset = Point::new(0, (line_y * self.cube_size) as i32);
                let layout = Layout::fixed(self.board_pos + offset);
                let mask_size = Size::new(frame_index, self.cube_size);
                display.draw_rect(layout, mask_size, self.bg_color);
            }
            return true;
        }
        self.cache = Some((state.block.clone(), state.drop_distance));
        false
    }
}
