use core::time::Duration;

use crate::arrayvec::ArrayVec;
use crate::backend::game::GameState;
use crate::matrix_ui::bitmap::Bitmap;
use crate::matrix_ui::bitmap::layout::Layout;
use crate::matrix_ui::widget::stateful::StatefulWidget;
use crate::time::Timer;

pub struct PointsModalConfig<const IGNORED_LABELS_C: usize> {
    pub duration: Duration,
    pub ignored_labels: [&'static [u8]; IGNORED_LABELS_C],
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
    create_modal: fn(&[u8]) -> Bitmap<DISPLAY_X, DISPLAY_Y>,
    labels: ArrayVec<&'static [u8], MAX_POINTS_C>,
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
        create_modal: fn(&[u8]) -> Bitmap<DISPLAY_X, DISPLAY_Y>,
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

    fn update(&mut self, state: &Self::GameState, delta: Duration) -> bool {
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
        !self.labels.is_empty()
    }

    fn render(&self, display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>) {
        if let Some(label) = self.labels.last() {
            let layout = Layout::centered();
            let modal = (self.create_modal)(label);
            display.draw_bitmap(layout, &modal);
        }
    }
}
