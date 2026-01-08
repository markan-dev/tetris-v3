mod color_id;
mod display_buf;

pub use color_id::*;
pub use display_buf::*;

pub mod bitmap;
pub mod block_bitmaps;
pub mod font;

use core::time::Duration;

use enumset::EnumSet;

use crate::game::state::{GameEvent, GameState};

pub trait Ui<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
>
{
    fn render(
        &mut self,
        state: &GameState<
            BOARD_X,
            BOARD_Y,
            BLOCK_CUBE_C,
            BLOCK_QUEUE_L,
            MAX_POINTS_C,
        >,
        game_events: &EnumSet<GameEvent>,
        delta: Duration,
    );

    #[must_use]
    fn blocking_animation(&self) -> bool;
}
