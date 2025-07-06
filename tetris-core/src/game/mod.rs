mod state;
mod stats;
mod status;

use core::time::Duration;

pub use state::*;
pub use stats::*;
pub use status::*;

pub trait Game {
    fn state(&self) -> &GameState2;
    fn move_by(&mut self, by: i16);
    fn rotate(&mut self, by: i16);
    fn hard_drop(&mut self, lock: bool);
    fn soft_drop(&mut self);
    fn hold(&mut self);
    fn play(&mut self);
    fn pause(&mut self);
    fn resume(&mut self);
    fn process(&mut self, delta: Duration);
}
