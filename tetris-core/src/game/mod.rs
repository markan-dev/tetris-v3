mod state_event;
use core::time::Duration;

use enumset::EnumSet;
pub use state_event::*;

pub trait Game<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
>
{
    type State;
    #[must_use]
    fn state(&self) -> &Self::State;
    #[must_use]
    fn read_events(&mut self) -> EnumSet<GameEvent>;
    fn move_x(&mut self, by: i32);
    fn rotate(&mut self, by: i32);
    fn hard_drop(&mut self, lock: bool);
    fn soft_drop(&mut self);
    fn hold(&mut self);
    fn play(&mut self);
    fn pause(&mut self);
    fn resume(&mut self);
    fn process(&mut self, delta: Duration);
}
