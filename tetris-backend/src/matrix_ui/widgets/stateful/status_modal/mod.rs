use core::time::Duration;

use tetris_core::math::Point;
use tetris_core::time::Timer;
use tetris_core::ui::bitmap::Bitmap;
use tetris_core::ui::bitmap::layout::Layout;

use crate::game::{GameState, GameStatus};
use crate::matrix_ui::widgets::stateful::StatefulWidget;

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

    fn render(
        &mut self,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
        state: &Self::GameState,
        delta: Duration,
    ) -> bool {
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

        let modal = (self.get_modal)(self.status);
        let offset = Point::y(self.offset as i32);
        let position = modal.content().origin + offset;
        display.draw_bitmap(Layout::fixed(position), modal);
        false
    }
}
