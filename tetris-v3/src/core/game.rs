use core::time::Duration;

use crate::backend::game::GameStatus;

pub trait Game {
    type State;
    #[must_use]
    fn status(&self) -> GameStatus;
    fn state(&self) -> &Self::State;
    fn clear_state(&mut self);
    fn move_x(&mut self, by: i32);
    fn rotate(&mut self, by: i32);
    fn hard_drop(&mut self);
    fn soft_drop(&mut self);
    fn hold(&mut self);
    fn play(&mut self);
    fn pause(&mut self);
    fn resume(&mut self);
    fn process(&mut self, delta: Duration);
}
