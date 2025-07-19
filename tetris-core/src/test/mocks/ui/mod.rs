use std::time::Duration;

use crate::game::GameState;
use crate::ui::Ui;

#[derive(Debug, Clone)]
pub struct UiMock;

impl UiMock {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
> Ui<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C> for UiMock
{
    fn render(
        &mut self,
        _state: &GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>,
        _delta: Duration,
    ) {
    }

    fn lines_anim_active(&self) -> bool {
        false
    }
}
