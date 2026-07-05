use core::time::Duration;

use tetris_core::math::{Point, Size};
use tetris_core::ui::Rgba;
use tetris_core::ui::bitmap::Bitmap;
use tetris_core::ui::bitmap::layout::Layout;

use crate::game::GameState;
use crate::matrix_ui::Animation;
use crate::matrix_ui::widgets::stateful::StatefulWidget;

pub struct LinesAnimationWidget<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> {
    lines: u64,
    board_position: Point,
    cube_size: usize,
    bg_color: Rgba,
    animation: Animation,
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
>
    LinesAnimationWidget<
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    >
{
    #[must_use]
    pub fn new(
        board_position: Point,
        cube_size: usize,
        bg_color: Rgba,
        duration: Duration,
    ) -> Self {
        Self {
            lines: 0,
            board_position,
            cube_size,
            bg_color,
            animation: Animation::new(BOARD_X * cube_size, duration),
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
> StatefulWidget<DISPLAY_X, DISPLAY_Y>
    for LinesAnimationWidget<
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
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
            self.lines = state.lines;
        }
        if let Some(frame_index) = self.animation.frame_index(delta) {
            for line_y in &state.line_indices {
                let offset = Point::new(0, (line_y * self.cube_size) as i32);
                let layout = Layout::fixed(self.board_position + offset);
                let mask_size = Size::new(frame_index, self.cube_size);
                display.draw_rect(layout, mask_size, self.bg_color);
            }
            return true;
        }
        false
    }
}
