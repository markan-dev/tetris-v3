use core::time::Duration;

use crate::core::Timer;
use crate::core::math::{Point, Size};
use crate::matrix_ui::bitmap::Bitmap;
use crate::matrix_ui::bitmap::layout::Layout;
use crate::matrix_ui::color::Color;
use crate::matrix_ui::widget::stateful::StatefulWidget;

pub struct ProgressBarConfig {
    pub position: Point,
    pub duration: Duration,
    pub segment_count: usize,
    pub segment_size: Size,
    pub color: Color,
}

pub struct ProgressBarWidget<'a, S> {
    get_value: fn(&S) -> u64,
    progress: usize,
    max_progress: usize,
    timer: Timer,
    cfg: &'a ProgressBarConfig,
}

impl<'a, S> ProgressBarWidget<'a, S> {
    pub fn new(get_value: fn(&S) -> u64, cfg: &'a ProgressBarConfig) -> Self {
        Self {
            get_value,
            progress: 0,
            max_progress: cfg.segment_count * cfg.segment_size.height,
            timer: Timer::new(cfg.duration),
            cfg,
        }
    }

    const fn target_progress(&self, value: u64) -> usize {
        value as usize * self.cfg.segment_size.height % self.max_progress
    }
}

impl<S, const DISPLAY_X: usize, const DISPLAY_Y: usize>
    StatefulWidget<DISPLAY_X, DISPLAY_Y> for ProgressBarWidget<'_, S>
{
    type GameState = S;

    fn update(&mut self, state: &Self::GameState, delta: Duration) -> bool {
        let value = (self.get_value)(state);
        let target = self.target_progress(value);
        let tick_count = self.timer.tick_count(delta);

        let max_delta =
            (self.max_progress + target - self.progress) % self.max_progress;
        let delta = tick_count.min(max_delta);
        self.progress = (self.progress + delta) % self.max_progress;
        false
    }

    fn render(&self, display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>) {
        let offset = Point::new(0, -(self.progress as i32));
        let layout = Layout::at(self.cfg.position + offset);
        let size = Size::new(self.cfg.segment_size.width, self.progress + 1);
        display.draw_rect(layout, size, self.cfg.color);
    }
}
