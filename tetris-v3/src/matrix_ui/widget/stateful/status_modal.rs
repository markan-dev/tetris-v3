use core::time::Duration;

use crate::backend::game::GameStatus;
use crate::core::Timer;
use crate::core::math::Point;
use crate::matrix_ui::bitmap::Bitmap;
use crate::matrix_ui::bitmap::layout::Layout;
use crate::matrix_ui::widget::stateful::StatefulWidget;

pub struct StatusModalConfig {
    pub duration: Duration,
    pub max_offset: usize,
}

pub struct StatusModalWidget<S, const DISPLAY_X: usize, const DISPLAY_Y: usize>
{
    get_status: fn(&S) -> GameStatus,
    get_modal: fn(GameStatus) -> &'static Bitmap<DISPLAY_X, DISPLAY_Y>,
    timer: Timer,
    status: GameStatus,
    offset: usize,
    max_offset: usize,
}

impl<S, const DISPLAY_X: usize, const DISPLAY_Y: usize>
    StatusModalWidget<S, DISPLAY_X, DISPLAY_Y>
{
    pub fn new(
        get_status: fn(&S) -> GameStatus,
        get_modal: fn(GameStatus) -> &'static Bitmap<DISPLAY_X, DISPLAY_Y>,
        cfg: &StatusModalConfig,
    ) -> Self {
        Self {
            get_status,
            get_modal,
            timer: Timer::new(cfg.duration / cfg.max_offset as u32),
            status: GameStatus::Initialized,
            offset: 0,
            max_offset: cfg.max_offset,
        }
    }
}

impl<S, const DISPLAY_X: usize, const DISPLAY_Y: usize>
    StatefulWidget<DISPLAY_X, DISPLAY_Y>
    for StatusModalWidget<S, DISPLAY_X, DISPLAY_Y>
{
    type GameState = S;

    fn update(&mut self, state: &Self::GameState, delta: Duration) -> bool {
        let status = (self.get_status)(state);
        if status != self.status && status != GameStatus::Active {
            self.offset = self.max_offset;
            self.status = status;
        }

        let tick_count = self.timer.tick_count(delta);
        self.offset = if status == GameStatus::Active {
            (self.offset + tick_count).min(self.max_offset)
        } else {
            self.offset.saturating_sub(tick_count)
        };
        false
    }

    fn render(&self, display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>) {
        let modal = (self.get_modal)(self.status);
        let offset = Point::new(0, self.offset as i32);
        let position = modal.bounds().origin + offset;
        display.draw_bitmap(Layout::at(position), modal);
    }
}
