mod block_colors;
mod rgba;
mod transparent;

pub use block_colors::*;
pub use rgba::*;
pub use transparent::*;

pub mod bitmap;
pub mod block_bitmaps;
pub mod font;

use core::time::Duration;

use enumset::EnumSet;

use crate::game::GameEvent;

pub trait Ui<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
>
{
    type GameState;
    fn render(
        &mut self,
        state: &Self::GameState,
        game_events: &EnumSet<GameEvent>,
        delta: Duration,
    );

    #[must_use]
    fn blocking_animation(&self) -> bool;
}
