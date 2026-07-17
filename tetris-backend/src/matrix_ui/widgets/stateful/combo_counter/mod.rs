use core::cmp::Ordering;
use core::time::Duration;

use tetris_core::math::{Point, Size};
use tetris_core::time::Timer;
use tetris_core::ui::Rgba;
use tetris_core::ui::bitmap::Bitmap;
use tetris_core::ui::bitmap::layout::Layout;

use crate::game::GameState;
use crate::matrix_ui::widgets::stateful::StatefulWidget;

pub struct ComboCounterConfig {
    pub position: Point,
    pub duration: Duration,
    pub segment_count: usize,
    pub segment_size: Size,
    pub color: Rgba,
}

pub struct ComboCounterWidget<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> {
    combo_increased: fn(
        &GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>,
    ) -> bool,
    combo_reset: fn(
        &GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>,
    ) -> bool,
    combo_count: usize,
    progress: usize,
    timer: Timer,
    cfg: &'a ComboCounterConfig,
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
    ComboCounterWidget<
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
        combo_increased: fn(
            &GameState<
                BOARD_X,
                BOARD_Y,
                BLOCK_CUBE_C,
                BLOCK_QUEUE_L,
                MAX_POINTS_C,
            >,
        ) -> bool,
        combo_reset: fn(
            &GameState<
                BOARD_X,
                BOARD_Y,
                BLOCK_CUBE_C,
                BLOCK_QUEUE_L,
                MAX_POINTS_C,
            >,
        ) -> bool,
        cfg: &'a ComboCounterConfig,
    ) -> Self {
        Self {
            combo_increased,
            combo_reset,
            combo_count: 0,
            progress: 0,
            timer: Timer::new(cfg.duration),
            cfg,
        }
    }

    fn target_progress(&self) -> usize {
        let real_combo_count =
            self.combo_count + usize::from(self.combo_count > 0);
        (real_combo_count * self.cfg.segment_size.height)
            .min(self.max_progress())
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
    for ComboCounterWidget<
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
        if (self.combo_increased)(state) {
            self.combo_count += 1;
        }
        if (self.combo_reset)(state) {
            self.combo_count = 0;
        }

        let target_progress = self.target_progress();
        let tick_count = self.timer.tick_count(delta);
        self.progress = match self.progress.cmp(&target_progress) {
            Ordering::Less => (self.progress + tick_count).min(target_progress),
            Ordering::Equal => self.progress,
            Ordering::Greater => self.progress.saturating_sub(tick_count),
        };
        let offset = Point::y(-(self.progress as i32));
        let layout = Layout::fixed(self.cfg.position + offset);
        let size = Size::new(self.cfg.segment_size.width, self.progress + 1);
        display.draw_rect(layout, size, self.cfg.color);
        false
    }
}
