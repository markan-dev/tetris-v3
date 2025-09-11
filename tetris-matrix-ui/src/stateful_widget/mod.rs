use core::time::Duration;

use tetris_core::ColorId;
use tetris_core::game::GameState;

use crate::ui::UiConfig;

pub trait StatefulWidget<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
>
{
    fn should_render(
        &self,
        state: &GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>,
    ) -> bool;

    fn render(
        &mut self,
        buf: &mut [[ColorId; DISPLAY_X]; DISPLAY_Y],
        state: &GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>,
        delta_time: Duration,
        config: &UiConfig,
    );
}
