mod board;
mod event;
mod level_computer;
mod options;
mod scored_action;
mod tick_duration_computer;

use core::time::Duration;

pub use board::*;
use enumset::EnumSet;
pub use event::*;
pub use level_computer::*;
pub use options::*;
pub use scored_action::*;
pub use tick_duration_computer::*;

use crate::game::state::GameState;

pub mod block;
pub mod score_computer;
pub mod state;

pub trait Game<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
>
{
    #[must_use]
    fn state(
        &self,
    ) -> &GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, BLOCK_CUBE_C, MAX_POINTS_C>;
    #[must_use]
    fn read_events(&mut self) -> EnumSet<GameEvent>;
    fn move_x(&mut self, by: i16);
    fn rotate(&mut self, by: i16);
    fn hard_drop(&mut self, lock: bool);
    fn soft_drop(&mut self);
    fn hold(&mut self);
    fn play(&mut self);
    fn pause(&mut self);
    fn resume(&mut self);
    fn process(&mut self, delta: Duration);
}
