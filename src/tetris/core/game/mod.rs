use crossterm::style::SetColors;
pub(crate) use r#impl::*;
pub(crate) use state::*;

use super::Vector2I;

mod r#impl;
mod state;

pub trait Game {
    fn get_state(&self) -> GameState;
    fn update(&mut self);
    fn tick(&mut self);
    fn move_by(&mut self, by: Vector2I);
    fn rotate(&mut self, left: bool);
    fn hard_drop(&mut self, lock: bool);
    fn hold(&mut self);
    fn play(&mut self);
    fn pause(&mut self);
    fn resume(&mut self);
}
