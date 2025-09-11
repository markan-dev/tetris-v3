use core::time::Duration;

use tetris_core::ColorId;
use tetris_core::game::{GameState, GameStatus};

use crate::StatefulWidget;
use crate::ui::UiConfig;

#[derive(Debug, Clone)]
pub struct FallingBlockWidget;

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
>
    StatefulWidget<
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    > for FallingBlockWidget
{
    fn should_render(
        &self,
        state: &GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>,
    ) -> bool {
        state.cur_block_id.changed()
            || state.cur_block_pos.changed()
            || state.cur_block_rotation.changed()
            || state.board.changed()
            || state.status.changed()
                && state.status.get() == GameStatus::Active
    }

    fn render(
        &mut self,
        buf: &mut [[ColorId; DISPLAY_X]; DISPLAY_Y],
        state: &GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>,
        delta: Duration,
        config: &UiConfig,
    ) {
    }
}
