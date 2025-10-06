mod color_id;

use core::time::Duration;

pub use color_id::*;
use enumset::EnumSet;

use crate::game::GameEvent;
use crate::game::state::GameState;

pub trait Ui<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
>
{
    fn render(
        &mut self,
        state: &GameState<
            BOARD_X,
            BOARD_Y,
            BLOCK_QUEUE_L,
            BLOCK_CUBE_C,
            MAX_POINTS_C,
        >,
        game_events: &EnumSet<GameEvent>,
        delta: Duration,
    );

    #[must_use]
    fn blocking_animation(&self) -> bool;
}
