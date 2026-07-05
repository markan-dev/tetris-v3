use core::time::Duration;

use tetris_core::ui::Ui;

use crate::game::GameState;

#[derive(Debug, Clone)]
pub struct UiMock;

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
> Ui<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, BLOCK_CUBE_C, MAX_POINTS_C> for UiMock
{
    type GameState =
        GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>;

    fn render(&mut self, _state: &Self::GameState, _delta: Duration) {}

    fn blocking_animation(&self) -> bool {
        false
    }
}
