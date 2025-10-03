mod color_id;

use core::time::Duration;

pub use color_id::*;
use enumset::EnumSet;

use crate::app::game::GameEvent;
use crate::app::game::state::GameState;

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
        state_change_events: &EnumSet<GameEvent>,
        delta: Duration,
    );
    fn lines_anim_active(&self) -> bool;
}
