use core::cmp::Ordering;
use core::time::Duration;

use crate::core::Timer;
use crate::core::math::{Point, Size};
use crate::matrix_ui::bitmap::Bitmap;
use crate::matrix_ui::bitmap::layout::Layout;
use crate::matrix_ui::color::Color;
use crate::matrix_ui::widget::stateful::StatefulWidget;

pub struct ComboCounterConfig {
    pub position: Point,
    pub duration: Duration,
    pub segment_count: usize,
    pub segment_size: Size,
    pub color: Color,
}

pub struct ComboCounterWidget<'a, S> {
    combo_increased: fn(&S) -> bool,
    combo_reset: fn(&S) -> bool,
    combo_count: usize,
    progress: usize,
    max_progress: usize,
    timer: Timer,
    cfg: &'a ComboCounterConfig,
}

impl<'a, S> ComboCounterWidget<'a, S> {
    pub fn new(
        combo_increased: fn(&S) -> bool,
        combo_reset: fn(&S) -> bool,
        cfg: &'a ComboCounterConfig,
    ) -> Self {
        Self {
            combo_increased,
            combo_reset,
            combo_count: 0,
            progress: 0,
            max_progress: cfg.segment_count * cfg.segment_size.height,
            timer: Timer::new(cfg.duration),
            cfg,
        }
    }

    const fn target_progress(&self) -> usize {
        let real_combo_count =
            self.combo_count + usize::from(self.combo_count > 0);
        (real_combo_count * self.cfg.segment_size.height).min(self.max_progress)
    }
}

impl<S, const DISPLAY_X: usize, const DISPLAY_Y: usize>
    StatefulWidget<DISPLAY_X, DISPLAY_Y> for ComboCounterWidget<'_, S>
{
    type GameState = S;

    fn update(&mut self, state: &Self::GameState, delta: Duration) -> bool {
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
        false
    }

    fn render(&self, display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>) {
        let offset = Point::new(0, -(self.progress as i32));
        let layout = Layout::at(self.cfg.position + offset);
        let size = Size::new(self.cfg.segment_size.width, self.progress + 1);
        display.draw_rect(layout, size, self.cfg.color);
    }
}
