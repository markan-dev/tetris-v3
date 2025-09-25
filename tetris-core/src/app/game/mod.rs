mod level_computer;
mod options;
mod scored_action;
mod state;
mod state_event;
mod stats;
mod status;

use core::time::Duration;

use arrayvec::ArrayVec;
pub use level_computer::*;
pub use options::*;
pub use scored_action::*;
pub use state::*;
pub use state_event::*;
pub use stats::*;
pub use status::*;

pub mod block;
pub mod score_computer;

pub trait Game<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
>
{
    fn state(
        &self,
    ) -> &GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, BLOCK_CUBE_C, MAX_POINTS_C>;
    fn state_change_events(&mut self) -> ArrayVec<GameStateEvent, 15>;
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
