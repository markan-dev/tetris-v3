pub(crate) use controller::*;
pub(crate) use r#impl::*;
pub(crate) use state::*;

use super::Vector2I;

mod controller;
mod r#impl;
mod state;

pub enum GameAction {
    Move(Vector2I),
    Rotate(bool),
    HardDrop(bool),
    Hold,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum StateAction {
    Play,
    Pause,
    Resume,
    Quit,
}

pub trait Game {
    fn get_state(&self) -> GameState;
    fn tick(&mut self);
    fn move_by(&mut self, by: Vector2I);
    fn rotate(&mut self, left: bool);
    fn hard_drop(&mut self, lock: bool);
    fn hold(&mut self);
    fn play(&mut self);
    fn pause(&mut self);
    fn resume(&mut self);
}
