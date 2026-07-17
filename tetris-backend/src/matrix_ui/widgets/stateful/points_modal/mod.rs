use core::time::Duration;

use tetris_core::arrayvec::ArrayVec;
use tetris_core::time::Timer;
use tetris_core::ui::bitmap::Bitmap;
use tetris_core::ui::bitmap::layout::{AlignmentAxis, Layout};

use crate::game::GameState;
use crate::matrix_ui::widgets::stateful::StatefulWidget;

pub struct PointsModalConfig<const IGNORED_LABELS_C: usize> {
    pub duration: Duration,
    pub ignored_labels: [&'static str; IGNORED_LABELS_C],
}

pub struct PointsModalWidget<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const IGNORED_LABELS_C: usize,
> {
    create_modal: fn(&str) -> Bitmap<DISPLAY_X, DISPLAY_Y>,
    labels: ArrayVec<&'static str, MAX_POINTS_C>,
    timer: Timer,
    cfg: &'a PointsModalConfig<IGNORED_LABELS_C>,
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
    const IGNORED_LABELS_C: usize,
>
    PointsModalWidget<
        'a,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
        IGNORED_LABELS_C,
    >
{
    pub fn new(
        create_modal: fn(&str) -> Bitmap<DISPLAY_X, DISPLAY_Y>,
        cfg: &'a PointsModalConfig<IGNORED_LABELS_C>,
    ) -> Self {
        Self {
            create_modal,
            labels: ArrayVec::new(),
            timer: Timer::new(cfg.duration),
            cfg,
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
    const IGNORED_LABELS_C: usize,
> StatefulWidget<DISPLAY_X, DISPLAY_Y>
    for PointsModalWidget<
        '_,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
        IGNORED_LABELS_C,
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
                .filter(|label| !self.cfg.ignored_labels.contains(label))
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
