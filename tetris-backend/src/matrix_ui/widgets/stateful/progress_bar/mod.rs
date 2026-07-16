use core::time::Duration;

use tetris_core::math::{Point, Size};
use tetris_core::time::Timer;
use tetris_core::ui::Rgba;
use tetris_core::ui::bitmap::Bitmap;
use tetris_core::ui::bitmap::layout::Layout;

use crate::game::GameState;
use crate::matrix_ui::widgets::stateful::StatefulWidget;

pub struct ProgressBarConfig {
    pub position: Point,
    pub duration: Duration,
    pub segment_count: usize,
    pub segment_size: Size,
    pub color: Rgba,
}

pub struct ProgressBarWidget<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> {
    get_value: fn(
        &GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>,
    ) -> u64,
    progress: usize,
    first_render: bool,
    timer: Timer,
    cfg: &'a ProgressBarConfig,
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
>
    ProgressBarWidget<
        'a,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    >
{
    pub fn new(
        get_value: fn(
            &GameState<
                BOARD_X,
                BOARD_Y,
                BLOCK_CUBE_C,
                BLOCK_QUEUE_L,
                MAX_POINTS_C,
            >,
        ) -> u64,
        cfg: &'a ProgressBarConfig,
    ) -> Self {
        Self {
            get_value,
            progress: 0,
            first_render: true,
            timer: Timer::new(cfg.duration),
            cfg,
        }
    }

    const fn value_progress(&self, value: u64) -> usize {
        value as usize % self.cfg.segment_count * self.cfg.segment_size.height
    }

    const fn max_progress(&self) -> usize {
        self.cfg.segment_count * self.cfg.segment_size.height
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
    for ProgressBarWidget<
        '_,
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
        if self.first_render {
            let value = (self.get_value)(state);
            self.progress = self.value_progress(value);
            self.first_render = false;
        }
        if self.timer.tick_count(delta) > 0 {
            let value = (self.get_value)(state);
            let state_progress = self.value_progress(value);
            if self.progress != state_progress {
                self.progress = (self.progress + 1) % self.max_progress();
            }
        }
        let offset = Point::y(-(self.progress as i32));
        let layout = Layout::fixed(self.cfg.position + offset);
        let size = Size::new(self.cfg.segment_size.width, self.progress + 1);
        display.draw_rect(layout, size, self.cfg.color);
        false
    }
}
