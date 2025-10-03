use core::time::Duration;

use enumset::EnumSet;

use crate::app::game::GameEvent;
use crate::app::game::state::GameState;
use crate::app::ui::Ui;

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
    fn render(
        &mut self,
        _state: &GameState<
            BOARD_X,
            BOARD_Y,
            BLOCK_QUEUE_L,
            BLOCK_CUBE_C,
            MAX_POINTS_C,
        >,
        _state_change_events: &EnumSet<GameEvent>,
        _delta: Duration,
    ) {
    }

    fn lines_anim_active(&self) -> bool {
        false
    }
}
