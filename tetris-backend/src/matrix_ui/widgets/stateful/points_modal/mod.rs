use core::time::Duration;

use tetris_core::arrayvec::ArrayVec;
use tetris_core::time::Timer;
use tetris_core::ui::bitmap::Bitmap;
use tetris_core::ui::bitmap::layout::{AlignmentAxis, Layout};

use crate::game::GameState;
use crate::matrix_ui::widgets::stateful::StatefulWidget;

pub struct PointsModalWidget<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> {
    create_modal: fn(&str) -> Bitmap<DISPLAY_X, DISPLAY_Y>,
    labels: ArrayVec<&'static str, MAX_POINTS_C>,
    timer: Timer,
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
    PointsModalWidget<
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
        create_modal: fn(&str) -> Bitmap<DISPLAY_X, DISPLAY_Y>,
        duration: Duration,
    ) -> Self {
        Self {
            create_modal,
            labels: ArrayVec::new(),
            timer: Timer::new(duration),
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
    for PointsModalWidget<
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
        if !state.points.is_empty() {
            self.labels = state
                .points
                .iter()
                .map(|points| points.label)
                .filter(|label| !label.is_empty())
                .rev()
                .collect();
            self.timer.reset();
        }

        for _ in 0..self.timer.tick_count(delta) {
            self.labels.pop();
        }

        if let Some(label) = self.labels.last() {
            let layout = Layout::align(AlignmentAxis::Center);
            let modal = (self.create_modal)(label);
            display.draw_bitmap(layout, &modal);
            return true;
        }
        false
    }
}
