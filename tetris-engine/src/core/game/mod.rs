pub mod components;
mod config;
mod r#impl;
pub mod options;
pub mod state;

use core::time::Duration;

pub use config::*;
pub use r#impl::*;
pub use options::*;

use crate::core::game::state::GameState;

pub trait Game {
    fn state(&self) -> &GameState;
    fn move_by(&mut self, by: i16);
    fn rotate(&mut self, by: i16);
    fn hard_drop(&mut self, lock: bool);
    fn soft_drop(&mut self);
    fn hold(&mut self);
    fn play(&mut self);
    fn pause(&mut self);
    fn resume(&mut self);
    fn process(&mut self, delta: Duration);
    fn lines_animation(&self) -> bool;
}
