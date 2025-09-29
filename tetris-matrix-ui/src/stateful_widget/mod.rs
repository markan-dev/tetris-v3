use core::time::Duration;

use tetris_core::app::game::state::{GameState, GameStateEvent};
use tetris_core::app::ui::ColorId;
use tetris_core::enumset::EnumSet;

use crate::ui::UiConfig;

pub trait StatefulWidget<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
>
{
    fn should_render(&self, state: &EnumSet<GameStateEvent>) -> bool;

    fn render(
        &mut self,
        config: &UiConfig,
        buf: &mut [[ColorId; DISPLAY_X]; DISPLAY_Y],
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
