mod color_id;
mod display_buf;
mod glyph;
mod macros;

pub use color_id::*;
pub use display_buf::*;
pub use glyph::*;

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
