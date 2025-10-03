use core::time::Duration;

use tetris_core::app::game::GameEvent;
use tetris_core::app::game::state::GameState;
use tetris_core::enumset::EnumSet;
use tetris_core::features::bitmap::DisplayBuf;

use crate::ui::config::UiConfig;

pub trait StatefulWidget<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
>
{
    fn should_render(&self, state: &EnumSet<GameEvent>) -> bool;

    fn render(
        &mut self,
        config: &UiConfig<BLOCK_C>,
        buf: &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
        state: &GameState<
            BOARD_X,
            BOARD_Y,
            BLOCK_QUEUE_L,
            BLOCK_CUBE_C,
            MAX_POINTS_C,
        >,
        delta_time: Duration,
    );
}
