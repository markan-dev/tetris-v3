use core::time::Duration;

use crate::backend::game::{GameState, GameStatus};
use crate::math::Point;
use crate::matrix_ui::bitmap::Bitmap;
use crate::matrix_ui::bitmap::layout::Layout;
use crate::matrix_ui::widget::stateful::StatefulWidget;
use crate::time::Timer;

pub struct StatusModalConfig {
    pub duration: Duration,
    pub max_offset: usize,
}

pub struct StatusModalWidget<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> {
    get_modal: fn(GameStatus) -> &'static Bitmap<DISPLAY_X, DISPLAY_Y>,
    timer: Timer,
    status: GameStatus,
    offset: usize,
    max_offset: usize,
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
    StatusModalWidget<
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
        get_modal: fn(GameStatus) -> &'static Bitmap<DISPLAY_X, DISPLAY_Y>,
        cfg: &StatusModalConfig,
    ) -> Self {
        Self {
            get_modal,
            timer: Timer::new(cfg.duration / cfg.max_offset as u32),
            status: GameStatus::Initialized,
            offset: 0,
            max_offset: cfg.max_offset,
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
    for StatusModalWidget<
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

    fn update(&mut self, state: &Self::GameState, delta: Duration) -> bool {
        if state.status != self.status && state.status != GameStatus::Active {
            self.offset = self.max_offset;
            self.status = state.status;
        }
        let tick_count = self.timer.tick_count(delta);

        self.offset = if state.status == GameStatus::Active {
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
